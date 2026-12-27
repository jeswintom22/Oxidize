use super::*;
fn prints(block: &Block) -> bool {
    block.iter().any(|(_, a)| match a {
        Action::Print(..) => true,
        Action::If(_, yes, no) => prints(yes) || prints(no),
        Action::For(_, _, body, otherwise, _) | Action::While(_, body, otherwise) => {
            prints(body) || prints(otherwise)
        }
        _ => false,
    })
}
impl Scope<'_> {
    pub(super) fn function(&mut self, f: &ast::StmtFunctionDef) -> Check<()> {
        let args = &f.args;
        let id = f.name.as_str();
        self.fresh(id, f)?;
        if args.kwarg.is_some()
            || args.vararg.is_some()
            || !f.decorator_list.is_empty()
            || !f.type_params.is_empty()
        {
            return Err(self.error(
                f,
                "Variadic parameters and decorators need additional runtime behavior. Use explicit parameters here.",
            ));
        }
        let mut local = Scope {
            source: self.source,
            program: Program::default(),
            names: HashMap::new(),
            signatures: self
                .program
                .functions
                .iter()
                .enumerate()
                .filter(|(_, f)| {
                    f.result != Type::Text && f.params.iter().all(|(_, ty)| *ty != Type::List)
                })
                .map(|(i, f)| {
                    (
                        f.name.clone(),
                        (i, f.params.iter().map(|p| p.1).collect(), f.result),
                    )
                })
                .collect(),
            aliases: HashMap::new(),
            moved: HashSet::new(),
            depth: 1,
            loops: 0,
            frozen: HashSet::new(),
        };
        let mut params = Vec::new();
        let mut parameters = Vec::new();
        for (arg, positional_only, keyword_only) in args
            .posonlyargs
            .iter()
            .map(|a| (a, true, false))
            .chain(args.args.iter().map(|a| (a, false, false)))
            .chain(args.kwonlyargs.iter().map(|a| (a, false, true)))
        {
            let p = &arg.def;
            let param = p.arg.as_str();
            local.fresh(param, p)?;
            let ty = match p.annotation.as_deref() {
                Some(a) => annotation(a)
                    .ok_or_else(|| self.error(p, "Use int, float, str, bool or list[int]."))?,
                None => match arg.default.as_deref() {
                    Some(v) if decimal(v).is_some() => Type::Float,
                    Some(Py::Constant(c)) if matches!(c.value, ast::Constant::Bool(_)) => {
                        Type::Bool
                    }
                    Some(Py::Constant(c)) if matches!(c.value, ast::Constant::Str(_)) => Type::Text,
                    _ => Type::Int,
                },
            };
            local.names.insert(param.into(), ty);
            let default = arg.default.as_deref().map(|value| {
                let d = if let Some(n) = literal(value) {
                    DefaultValue::Int(n)
                } else if let Some(n) = decimal(value) {
                    DefaultValue::Float(n)
                } else if let Py::Constant(c) = value {
                    match &c.value {
                        ast::Constant::Bool(b) => DefaultValue::Bool(*b),
                        ast::Constant::Str(s) => DefaultValue::Text(s.clone()),
                        _ => return Err(self.error(value, "Use an immutable scalar literal as the default.")),
                    }
                } else {
                    return Err(self.error(value, "Defaults must be immutable scalar literals. Python evaluates defaults once at definition time."));
                };
                if d.expression().0 != ty {
                    return Err(self.error(value, "The default must match the parameter type."));
                }
                Ok(d)
            }).transpose()?;
            parameters.push(Parameter {
                positional_only,
                keyword_only,
                default,
            });
            if ty == Type::List {
                local.frozen.insert(param.into());
            }
            params.push((param.to_string(), ty));
        }
        let mut mutation = None;
        let mut guard = None;
        let mut inferred = f.returns.as_deref().and_then(annotation);
        let mut body_stmts: Vec<&Stmt> = f.body.iter().collect();
        if let Some(Stmt::If(branch)) = f.body.last() {
            if let [r @ Stmt::Return(_)] = branch.orelse.as_slice() {
                body_stmts.push(r);
            }
        }
        let can_recurse = params.iter().all(|(_, ty)| *ty != Type::List);
        let signature = |ty| {
            (
                self.program.functions.len(),
                params.iter().map(|p| p.1).collect::<Vec<_>>(),
                ty,
            )
        };
        if can_recurse {
            if let Some(t @ (Type::Int | Type::Bool | Type::Float)) = inferred {
                local.signatures.insert(id.into(), signature(t));
            }
        }
        for (i, &s) in body_stmts.iter().enumerate() {
            if let Stmt::If(branch) = s {
                if i + 2 == body_stmts.len() && (branch.orelse.is_empty() || i + 1 == f.body.len())
                {
                    if let [Stmt::Return(r)] = branch.body.as_slice() {
                        let test = local.condition(&branch.test)?;
                        let value = r
                            .value
                            .as_deref()
                            .ok_or_else(|| self.error(r, "Return a value in both branches."))?;
                        let (ty, result) = local.expr(value, false)?;
                        if inferred.is_some_and(|t| t != ty)
                            || !matches!(ty, Type::Int | Type::Bool | Type::Float)
                        {
                            return Err(self.error(
                                r,
                                "Use matching numeric or boolean values in both return branches.",
                            ));
                        }
                        inferred = Some(ty);
                        if can_recurse {
                            local.signatures.insert(id.into(), signature(ty));
                        }
                        guard = Some((TextRange::new(branch.start(), r.end()), test, result));
                        continue;
                    }
                }
            }
            if i == 0 && f.body.len() == 2 && params.len() == 1 && params[0].1 == Type::List {
                if let Some((target, arg)) = append(s) {
                    if target == params[0].0 {
                        mutation = Some((
                            s.range(),
                            literal(arg)
                                .ok_or_else(|| self.error(arg, "Append a literal integer here."))?,
                        ));
                        continue;
                    }
                }
            }
            if let Stmt::Return(r) = s {
                if i + 1 != body_stmts.len() {
                    return Err(
                        self.error(&f.body[i + 1], "Statements after return are unsupported.")
                    );
                }
                let value = r
                    .value
                    .as_deref()
                    .ok_or_else(|| self.error(s, "Return a value."))?;
                let (result, body) = local.expr(value, false)?;
                if inferred.is_some_and(|t| t != result)
                    || !matches!(result, Type::Int | Type::Bool | Type::Float | Type::Text)
                    || f.returns
                        .as_deref()
                        .is_some_and(|a| annotation(a) != Some(result))
                {
                    return Err(self.error(
                        value,
                        "Return an int, float, bool or string matching the annotation.",
                    ));
                }
                self.program.reads_input |= local.program.reads_input;
                self.program.store |= local.program.store;
                self.program.slice |= local.program.slice;
                self.program.index |= local.program.index;
                self.program.mixed |= local.program.mixed;
                self.program.dict |= local.program.dict;
                self.program.modulo |= local.program.modulo;
                self.program.stepped |= local.program.stepped;
                self.program.floor |= local.program.floor;
                self.program.compare_numeric |= local.program.compare_numeric;
                let start = usize::from(f.start());
                let head = &self.source[start..usize::from(f.body[0].start())];
                let end = head
                    .find("):")
                    .map(|j| j + 2)
                    .or_else(|| {
                        head.find(')')
                            .and_then(|j| head[j..].find(':').map(|k| j + k + 1))
                    })
                    .unwrap_or(head.trim_end().len());
                if prints(&local.program.actions) {
                    return Err(self.error(f, "Print the function result at the call site."));
                }
                self.program.functions.push(Function {
                    locals: local.program,
                    name: id.into(),
                    params,
                    parameters,
                    result,
                    guard,
                    append: mutation,
                    body,
                    header: TextRange::at(f.start(), (end as u32).into()),
                    tail: r.range(),
                });
                return Ok(());
            }
            local.statement(s)?;
        }
        Err(self.error(f, "Expected a return value."))
    }

    pub(super) fn call(&mut self, c: &ast::ExprCall, calls: bool) -> Check<(Type, Expr)> {
        let id = name(&c.func).unwrap_or("");
        if c.args.iter().any(|a| matches!(a, Py::Starred(_))) {
            return Err(self.error(
                c,
                "Starred arguments need a statically known argument list.",
            ));
        }
        if id == "list" && c.keywords.is_empty() {
            if let [Py::Call(inner)] = c.args.as_slice() {
                if name(&inner.func) == Some("reversed") && inner.keywords.is_empty() {
                    if let [value] = inner.args.as_slice() {
                        let (ty, x) = self.expr(value, false)?;
                        if ty == Type::List {
                            return Ok((Type::List, Expr::Builtin(Builtin::Reversed, vec![x])));
                        }
                    }
                }
            }
        }
        if matches!(id, "set" | "frozenset") && c.keywords.is_empty() {
            let ty = if id == "set" {
                Type::Set
            } else {
                Type::FrozenSet
            };
            return match c.args.as_slice() {
                [] => Ok((ty, Expr::Set(Vec::new()))),
                [value] => {
                    let (source, x) = self.expr(value, false)?;
                    if !matches!(source, Type::List | Type::Set | Type::FrozenSet) {
                        return Err(self.error(value, "Build a set from an integer list or set."));
                    }
                    Ok((ty, Expr::SetFrom(Box::new(x))))
                }
                _ => Err(self.error(c, "Set constructors take at most one iterable.")),
            };
        }
        if !c.keywords.is_empty() && !self.program.functions.iter().any(|f| f.name == id) {
            return Err(self.error(
                c,
                "Keyword arguments are supported for previously defined functions.",
            ));
        }
        let mut args = c
            .args
            .iter()
            .map(|x| self.expr(x, false))
            .collect::<Check<Vec<_>>>()?;
        if c.keywords.is_empty() {
            let types = args.iter().map(|(t, _)| *t).collect::<Vec<_>>();
            let builtin = match (id, types.as_slice()) {
                ("abs", [Type::Int]) => Some((Type::Int, Builtin::AbsInt)),
                ("abs", [Type::Float]) => Some((Type::Float, Builtin::AbsFloat)),
                ("min", [Type::List]) => Some((Type::Int, Builtin::MinList)),
                ("max", [Type::List]) => Some((Type::Int, Builtin::MaxList)),
                ("min", ts)
                    if ts.len() >= 2
                        && ts.iter().all(|t| *t == ts[0])
                        && matches!(ts[0], Type::Int | Type::Float) =>
                {
                    Some((
                        ts[0],
                        if ts[0] == Type::Float {
                            Builtin::MinFloat
                        } else {
                            Builtin::Min
                        },
                    ))
                }
                ("max", ts)
                    if ts.len() >= 2
                        && ts.iter().all(|t| *t == ts[0])
                        && matches!(ts[0], Type::Int | Type::Float) =>
                {
                    Some((
                        ts[0],
                        if ts[0] == Type::Float {
                            Builtin::MaxFloat
                        } else {
                            Builtin::Max
                        },
                    ))
                }
                ("sorted", [Type::List]) => Some((Type::List, Builtin::Sorted)),
                ("sorted", [Type::Set | Type::FrozenSet]) => Some((Type::List, Builtin::SortedSet)),
                ("all", [Type::List]) => Some((Type::Bool, Builtin::All)),
                ("any", [Type::List]) => Some((Type::Bool, Builtin::Any)),
                _ => None,
            };
            if let Some((ty, op)) = builtin {
                return Ok((
                    ty,
                    Expr::Builtin(op, args.into_iter().map(|(_, x)| x).collect()),
                ));
            }
        }
        if id == "input" {
            let prompt = match args.as_slice() {
                [] => String::new(),
                [(_, Expr::Text(text))] => text.clone(),
                _ => return Err(self.error(c, "Use input() or a literal text prompt.")),
            };
            self.program.reads_input = true;
            return Ok((Type::Text, Expr::Input(prompt)));
        }
        if id == "int" && args.len() == 1 && args[0].0 == Type::Text {
            return Ok((Type::Int, Expr::ParseInt(Box::new(args.remove(0).1))));
        }
        if args.len() == 1 && matches!(id, "len" | "sum") {
            let (ty, x) = args.remove(0);
            let e = match (id, ty) {
                ("len", Type::Text) => Expr::StrLen(Box::new(x)),
                (
                    "len",
                    Type::List
                    | Type::Set
                    | Type::FrozenSet
                    | Type::Mixed
                    | Type::Dict
                    | Type::Map(_),
                ) => Expr::Len(Box::new(x)),
                ("sum", Type::List) => Expr::Sum(Box::new(x)),
                _ => {
                    return Err(self.error(
                        c,
                        "Use len for a string or collection and sum for integers.",
                    ))
                }
            };
            return Ok((Type::Int, e));
        }
        if self.names.contains_key(id) {
            return Err(self.error(
                c,
                "This name is bound to a value. Choose a separate function name.",
            ));
        }
        if let Some((index, types, result)) = self.signatures.get(id) {
            if !types.iter().copied().eq(args.iter().map(|a| a.0)) {
                return Err(self.error(
                    c,
                    "Match the argument count and types declared in the function signature.",
                ));
            }
            return Ok((
                *result,
                Expr::Invoke(
                    *index,
                    id.to_owned(),
                    args.into_iter().map(|a| a.1).collect(),
                ),
            ));
        }
        let index = self
            .program
            .functions
            .iter()
            .position(|f| f.name == id)
            .ok_or_else(|| self.error(c, "Unknown function. Define it before the call."))?;
        let keywords = c
            .keywords
            .iter()
            .map(|kw| {
                let key = kw
                    .arg
                    .as_ref()
                    .ok_or_else(|| self.error(kw, "Dictionary expansion is not supported."))?;
                Ok((kw, key, self.expr(&kw.value, false)?))
            })
            .collect::<Check<Vec<_>>>()?;
        let f = &self.program.functions[index];
        let mut ordered = Vec::new();
        let mut seen = vec![false; f.params.len()];
        for (i, (ty, value)) in args.into_iter().enumerate() {
            if i >= f.params.len() || f.parameters[i].keyword_only {
                return Err(self.error(c, "Too many positional arguments."));
            }
            if f.params[i].1 != ty {
                return Err(self.error(c, "Argument type does not match the parameter."));
            }
            seen[i] = true;
            ordered.push((i, value));
        }
        for (kw, key, (ty, value)) in keywords {
            let i = f
                .params
                .iter()
                .position(|(n, _)| n == key.as_str())
                .ok_or_else(|| self.error(kw, "Unknown keyword argument."))?;
            if f.parameters[i].positional_only || seen[i] {
                return Err(self.error(
                    kw,
                    "This parameter is positional-only or was supplied twice.",
                ));
            }
            if ty != f.params[i].1 {
                return Err(self.error(kw, "Keyword argument type does not match the parameter."));
            }
            seen[i] = true;
            ordered.push((i, value));
        }
        for (i, present) in seen.iter().enumerate() {
            if !present {
                let (ty, value) = f.parameters[i]
                    .default
                    .as_ref()
                    .ok_or_else(|| self.error(c, "A required argument is missing."))?
                    .expression();
                if ty != f.params[i].1 {
                    return Err(self.error(c, "Default argument type mismatch."));
                }
                ordered.push((i, value));
            }
        }
        let reordered = ordered.iter().enumerate().any(|(i, (j, _))| i != *j);
        if reordered
            && f.params
                .iter()
                .any(|(_, t)| !matches!(t, Type::Int | Type::Float | Type::Bool))
        {
            return Err(self.error(
                c,
                "Reordered keywords currently require numeric or boolean parameters.",
            ));
        }
        if f.append.is_some() {
            if !calls {
                return Err(self.error(c, "Assign the result of this mutable call first."));
            }
            if let Some((_, Expr::Name(n))) = ordered.iter().find(|(i, _)| *i == 0) {
                if self.frozen.contains(n) {
                    return Err(self.error(c, "Cannot mutate a list during iteration."));
                }
                self.program.mutable.insert(n.clone());
            }
        }
        Ok((
            f.result,
            if reordered {
                Expr::OrderedCall(index, ordered)
            } else {
                Expr::Call(index, ordered.into_iter().map(|(_, x)| x).collect())
            },
        ))
    }
}
