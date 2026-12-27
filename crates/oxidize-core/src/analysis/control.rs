use super::*;

impl Scope<'_> {
    pub(super) fn condition(&mut self, test: &Py) -> Check<Expr> {
        let (ty, e) = self.expr(test, false)?;
        if ty != Type::Bool {
            return Err(self.error(test, "Use a boolean condition or an explicit comparison."));
        }
        Ok(e)
    }
    pub(super) fn update(&mut self, stmt: &Stmt, id: &str, ty: Type, e: Expr) -> Check<()> {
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
                    _ => return Err(self.error(e, "Use range(stop) or range(start, stop).")),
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
            Stmt::AugAssign(s) => {
                let id =
                    name(&s.target).ok_or_else(|| self.error(stmt, "Update a single variable."))?;
                let op = match s.op {
                    ast::Operator::Add => '+',
                    ast::Operator::Sub => '-',
                    ast::Operator::Mult => '*',
                    _ => return Err(self.error(stmt, "Use +=, -= or *=.")),
                };
                let (ty, e) = self.expr(&s.value, true)?;
                if !matches!(ty, Type::Int | Type::Float) {
                    return Err(self.error(stmt, "Update a number."));
                }
                self.update(
                    stmt,
                    id,
                    ty,
                    Expr::Math(Box::new(Expr::Name(id.into())), op, Box::new(e)),
                )?;
                return Ok(true);
            }
            Stmt::For(s) if s.orelse.is_empty() => {
                let id = name(&s.target)
                    .ok_or_else(|| self.error(stmt, "Use a single loop variable."))?;
                self.fresh(id, stmt)?;
                let (iter, ty) = self.iterable(&s.iter)?;
                let mut borrowed = self.frozen.clone();
                if let Iter::Values(Expr::Name(n)) = &iter {
                    self.frozen.insert(n.clone());
                }
                self.names.insert(id.into(), ty);
                self.frozen.insert(id.into());
                let body = self.block(&s.body, true)?;
                std::mem::swap(&mut self.frozen, &mut borrowed);
                self.names.remove(id);
                (s.iter.end(), Action::For(id.into(), iter, body))
            }
            Stmt::While(s) if s.orelse.is_empty() => (
                s.test.end(),
                Action::While(self.condition(&s.test)?, self.block(&s.body, true)?),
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
