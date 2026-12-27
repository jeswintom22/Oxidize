use super::*;

impl Scope<'_> {
    fn match_patterns(&mut self, pattern: &ast::Pattern, ty: Type) -> Check<Option<Vec<Expr>>> {
        match pattern {
            ast::Pattern::MatchAs(p) if p.name.is_none() && p.pattern.is_none() => Ok(None),
            ast::Pattern::MatchValue(p) => {
                let (value_type, value) = self.expr(&p.value, false)?;
                if value_type != ty || !matches!(value, Expr::Number(_) | Expr::Float(_) | Expr::Text(_)) {
                    return Err(self.error(pattern, "Use a literal of the same type as the match subject."));
                }
                Ok(Some(vec![value]))
            }
            ast::Pattern::MatchSingleton(p) => {
                let ast::Constant::Bool(b) = p.value else {
                    return Err(self.error(pattern, "Only boolean singleton patterns are supported."));
                };
                if ty != Type::Bool { return Err(self.error(pattern, "Match booleans against a boolean subject.")); }
                Ok(Some(vec![Expr::Bool(b)]))
            }
            ast::Pattern::MatchOr(p) => {
                let mut values = Vec::new();
                for part in &p.patterns {
                    let Some(items) = self.match_patterns(part, ty)? else {
                        return Err(self.error(part, "Place the wildcard in a separate final case."));
                    };
                    values.extend(items);
                }
                Ok(Some(values))
            }
            _ => Err(self.error(pattern, "Use literal, alternative or wildcard patterns. Binding and destructuring patterns need further analysis.")),
        }
    }
    pub(super) fn condition(&mut self, test: &Py) -> Check<Expr> {
        if let Py::BoolOp(b) = test {
            return Ok(Expr::Logic(
                b.values
                    .iter()
                    .map(|x| self.condition(x))
                    .collect::<Check<_>>()?,
                b.op == ast::BoolOp::And,
            ));
        }
        let (ty, e) = self.expr(test, false)?;
        match ty {
            Type::Bool => Ok(e),
            Type::Item => Err(self.error(
                test,
                "Compare the mixed list element explicitly or use a typed list.",
            )),
            _ => Ok(Expr::Truth(ty, Box::new(e))),
        }
    }
    pub(super) fn update(&mut self, stmt: &Stmt, id: &str, ty: Type, e: Expr) -> Check<()> {
        if self.aliases.contains_key(id) || self.aliases.values().any(|n| n == id) {
            let mut d=self.error(stmt,"Rebinding an aliased list could detach its other names. Update an element by index, or make an independent list with a full slice first.");
            d.kind = "ownership";
            d.code = "OX300";
            return Err(d);
        }
        if self.depth == 0
            && matches!(ty, Type::Text | Type::Int | Type::Float | Type::Bool)
            && (self.names.get(id) != Some(&ty) || ty == Type::Text)
        {
            self.names.insert(id.into(), ty);
            self.moved.remove(id);
            self.program
                .actions
                .push((stmt.range(), Action::Bind(id.into(), ty, e)));
            return Ok(());
        }
        if self.names.get(id) != Some(&ty)
            || !matches!(ty, Type::Int | Type::Float | Type::Bool)
            || self.frozen.contains(id)
        {
            return Err(self.error(
                stmt,
                "Reassignment requires an existing number or boolean with the same type.",
            ));
        }
        self.program.mutable.insert(id.into());
        self.program
            .actions
            .push((stmt.range(), Action::Set(id.into(), e)));
        Ok(())
    }
    fn block(&mut self, body: &[Stmt], is_loop: bool) -> Check<Block> {
        let names = self.names.clone();
        self.depth += 1;
        self.loops += usize::from(is_loop);
        let outer = std::mem::take(&mut self.program.actions);
        for s in body {
            self.statement(s)?
        }
        self.names = names;
        self.depth -= 1;
        self.loops -= usize::from(is_loop);
        Ok(std::mem::replace(&mut self.program.actions, outer))
    }
    pub(super) fn iterable(&mut self, e: &Py) -> Check<(Iter, Type)> {
        if let Py::Call(c) = e {
            if name(&c.func) == Some("range") && c.keywords.is_empty() {
                let (start, end) = match &c.args[..] {
                    [end] => (Expr::Number(0), self.integer(end, false)?),
                    [start, end] => (self.integer(start, false)?, self.integer(end, false)?),
                    [start, end, step] => {
                        if literal(step) == Some(0) {
                            return Err(self.error(
                                step,
                                "range() needs a nonzero step. Use -1 to count down.",
                            ));
                        }
                        self.program.stepped = true;
                        return Ok((
                            Iter::Step(
                                self.integer(start, false)?,
                                self.integer(end, false)?,
                                self.integer(step, false)?,
                            ),
                            Type::Int,
                        ));
                    }
                    _ => {
                        return Err(self.error(
                            e,
                            "Use range(stop), range(start, stop) or range(start, stop, step).",
                        ))
                    }
                };
                return Ok((Iter::Range(start, end), Type::Int));
            }
        }
        let (ty, v) = self.expr(e, false)?;
        match ty {
            Type::Mixed => Ok((Iter::Values(v), Type::Item)),
            Type::List => Ok((Iter::Values(v), Type::Int)),
            _ => Err(self.error(e, "Iterate over a list or range.")),
        }
    }
    pub(super) fn control(&mut self, stmt: &Stmt) -> Check<bool> {
        let (end, action) = match stmt {
            Stmt::Match(s) => {
                let (ty, subject) = self.expr(&s.subject, false)?;
                if !matches!(ty, Type::Int | Type::Float | Type::Bool | Type::Text) {
                    return Err(self.error(&*s.subject, "Match a scalar value here."));
                }
                let mut arms = Vec::new();
                for case in &s.cases {
                    let patterns = self.match_patterns(&case.pattern, ty)?;
                    let guard = case
                        .guard
                        .as_deref()
                        .map(|g| self.condition(g))
                        .transpose()?;
                    let body = self.block(&case.body, false)?;
                    arms.push(MatchArm {
                        range: case.pattern.range(),
                        patterns,
                        guard,
                        body,
                    });
                }
                (s.subject.end(), Action::Match(subject, arms))
            }
            Stmt::AugAssign(s) => {
                let id =
                    name(&s.target).ok_or_else(|| self.error(stmt, "Update a single variable."))?;
                let binary = ast::ExprBinOp {
                    range: s.range,
                    left: s.target.clone(),
                    op: s.op,
                    right: s.value.clone(),
                };
                let (ty, value) = self.binary(&binary, true)?;
                self.update(stmt, id, ty, value)?;
                return Ok(true);
            }
            Stmt::For(s) => {
                let id = name(&s.target)
                    .ok_or_else(|| self.error(stmt, "Use a single loop variable."))?;
                let (iter, ty) = self.iterable(&s.iter)?;
                let reuse = self.names.contains_key(id);
                if reuse {
                    if self.names[id] != ty || self.frozen.contains(id) || ty != Type::Int {
                        return Err(self.error(&*s.target,"Use a fresh loop variable or an existing integer for an integer sequence."));
                    }
                    self.program.mutable.insert(id.into());
                } else {
                    self.fresh(id, stmt)?;
                }
                let mut borrowed = self.frozen.clone();
                if let Iter::Values(Expr::Name(n)) = &iter {
                    self.frozen.insert(n.clone());
                }
                self.names.insert(id.into(), ty);
                self.frozen.insert(id.into());
                let body = self.block(&s.body, true)?;
                std::mem::swap(&mut self.frozen, &mut borrowed);
                // For a new name, keep it in scope only when the iterable proves a first value.
                let target = if reuse {
                    LoopTarget::Existing
                } else {
                    let first = match &iter {
                        Iter::Range(Expr::Number(a), Expr::Number(b)) if a < b => Some(*a),
                        Iter::Step(Expr::Number(a), Expr::Number(b), Expr::Number(step))
                            if (*step > 0 && a < b) || (*step < 0 && a > b) =>
                        {
                            Some(*a)
                        }
                        Iter::Values(Expr::List(xs)) => match xs.first() {
                            Some(Expr::Number(n)) => Some(*n),
                            _ => None,
                        },
                        _ => None,
                    };
                    match first {
                        Some(n) => LoopTarget::Initialized(n),
                        None => {
                            self.names.remove(id);
                            LoopTarget::Local
                        }
                    }
                };
                let otherwise = self.block(&s.orelse, false)?;
                (
                    s.iter.end(),
                    Action::For(id.into(), Box::new(iter), body, otherwise, target),
                )
            }
            Stmt::While(s) => (
                s.test.end(),
                Action::While(
                    self.condition(&s.test)?,
                    self.block(&s.body, true)?,
                    self.block(&s.orelse, false)?,
                ),
            ),
            Stmt::If(s) => (
                s.test.end(),
                Action::If(
                    self.condition(&s.test)?,
                    self.block(&s.body, false)?,
                    self.block(&s.orelse, false)?,
                ),
            ),
            Stmt::Break(_) if self.loops > 0 => (stmt.end(), Action::Break),
            Stmt::Continue(_) if self.loops > 0 => (stmt.end(), Action::Continue),
            _ => return Ok(false),
        };
        self.program
            .actions
            .push((TextRange::new(stmt.start(), end), action));
        Ok(true)
    }
}
