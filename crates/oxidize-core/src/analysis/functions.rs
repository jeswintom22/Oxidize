use super::*;
fn prints(block: &Block) -> bool {
    block.iter().any(|(_, a)| match a {
        Action::Print(..) => true,
        Action::If(_, yes, no) => prints(yes) || prints(no),
        Action::For(_, _, body) | Action::While(_, body) => prints(body),
        _ => false,
    })
}
impl Scope<'_> {
    pub(super) fn function(&mut self, f: &ast::StmtFunctionDef) -> Check<()> {
        let args = &f.args;
        let id = f.name.as_str();
        self.fresh(id, f)?;
        if !args.posonlyargs.is_empty()
            || !args.kwonlyargs.is_empty()
            || args.kwarg.is_some()
            || args.vararg.is_some()
            || args.args.iter().any(|a| a.default.is_some())
            || !f.decorator_list.is_empty()
            || !f.type_params.is_empty()
        {
            return Err(self.error(
                f,
                "Use ordinary positional parameters without defaults or decorators.",
            ));
        }
        let mut local = Scope {
            source: self.source,
            program: Program::default(),
            names: HashMap::new(),
            moved: HashSet::new(),
            depth: 1,
            loops: 0,
            frozen: HashSet::new(),
        };
        let mut params = Vec::new();
        for arg in &args.args {
            let p = &arg.def;
            let param = p.arg.as_str();
            local.fresh(param, p)?;
            let ty = match p.annotation.as_deref() {
                Some(a) => annotation(a)
                    .ok_or_else(|| self.error(p, "Use int, float, str, bool or list[int]."))?,
                None => Type::Int,
            };
            local.names.insert(param.into(), ty);
            if ty == Type::List {
                local.frozen.insert(param.into());
            }
            params.push((param.to_string(), ty));
        }
        let mut mutation = None;
        for (i, s) in f.body.iter().enumerate() {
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
                if i + 1 != f.body.len() {
                    return Err(
                        self.error(&f.body[i + 1], "Statements after return are unsupported.")
                    );
                }
                let value = r
                    .value
                    .as_deref()
                    .ok_or_else(|| self.error(s, "Return a value."))?;
                let (result, body) = local.expr(value, false)?;
                if !matches!(result, Type::Int | Type::Bool | Type::Float | Type::Text)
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
                self.program.index |= local.program.index;
                self.program.mixed |= local.program.mixed;
                self.program.dict |= local.program.dict;
                self.program.modulo |= local.program.modulo;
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
                    result,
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
        let mut args = c
            .args
            .iter()
            .map(|x| self.expr(x, false))
            .collect::<Check<Vec<_>>>()?;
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
                ("len", Type::List | Type::Mixed | Type::Dict) => Expr::Len(Box::new(x)),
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
        let index = self
            .program
            .functions
            .iter()
            .position(|f| f.name == id)
            .ok_or_else(|| self.error(c, "Unknown function. Define it before the call."))?;
        let f = &self.program.functions[index];
        if !f
            .params
            .iter()
            .map(|(_, t)| t)
            .eq(args.iter().map(|(t, _)| t))
        {
            return Err(self.error(c,"Arguments must match the function signature. Unannotated parameters default to int."));
        }
        if f.append.is_some() {
            if !calls {
                return Err(self.error(c, "Assign the result of this mutable call first."));
            }
            if let Expr::Name(n) = &args[0].1 {
                if self.frozen.contains(n) {
                    return Err(self.error(c, "Cannot mutate a list during iteration."));
                }
                self.program.mutable.insert(n.clone());
            }
        }
        Ok((
            f.result,
            Expr::Call(index, args.into_iter().map(|(_, x)| x).collect()),
        ))
    }
}
