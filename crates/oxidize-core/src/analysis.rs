use crate::model::*;
use rustpython_parser::{
    ast::{self, Expr as Py, Ranged, Stmt},
    text_size::TextRange,
};
use std::collections::{HashMap, HashSet};

mod control;
mod expressions;
mod functions;
type Check<T> = Result<T, Diagnostic>;
struct Scope<'a> {
    source: &'a str,
    program: Program,
    names: HashMap<String, Type>,
    moved: HashSet<String>,
    depth: usize,
    loops: usize,
    frozen: HashSet<String>,
}

pub fn analyze(source: &str, suite: &[Stmt]) -> Check<Program> {
    let mut scope = Scope {
        source,
        program: Program::default(),
        names: HashMap::new(),
        moved: HashSet::new(),
        depth: 0,
        loops: 0,
        frozen: HashSet::new(),
    };
    for stmt in suite {
        scope.statement(stmt)?;
    }
    Ok(scope.program)
}

fn name(e: &Py) -> Option<&str> {
    match e {
        Py::Name(x) => Some(x.id.as_str()),
        _ => None,
    }
}
fn annotation(e: &Py) -> Option<Type> {
    match e {
        Py::Subscript(s) if name(&s.value) == Some("list") && name(&s.slice) == Some("int") => {
            Some(Type::List)
        }
        _ if name(e) == Some("float") => Some(Type::Float),
        _ if name(e) == Some("bool") => Some(Type::Bool),
        _ if name(e) == Some("str") => Some(Type::Text),
        _ if name(e) == Some("int") => Some(Type::Int),
        _ => None,
    }
}
fn literal(e: &Py) -> Option<i64> {
    match e {
        Py::Constant(c) => match &c.value {
            ast::Constant::Int(n) => n.to_string().parse().ok(),
            _ => None,
        },
        Py::UnaryOp(u) if u.op == ast::UnaryOp::USub => literal(&u.operand)?.checked_neg(),
        _ => None,
    }
}
fn decimal(e: &Py) -> Option<f64> {
    match e {
        Py::Constant(c) => match c.value {
            ast::Constant::Float(n) if n.is_finite() => Some(n),
            _ => None,
        },
        Py::UnaryOp(u) if u.op == ast::UnaryOp::USub => Some(-decimal(&u.operand)?),
        Py::UnaryOp(u) if u.op == ast::UnaryOp::UAdd => decimal(&u.operand),
        _ => None,
    }
}
fn append(stmt: &Stmt) -> Option<(&str, &Py)> {
    let Stmt::Expr(s) = stmt else { return None };
    let Py::Call(c) = s.value.as_ref() else {
        return None;
    };
    let Py::Attribute(a) = c.func.as_ref() else {
        return None;
    };
    if a.attr.as_str() == "append" && c.args.len() == 1 && c.keywords.is_empty() {
        Some((name(&a.value)?, &c.args[0]))
    } else {
        None
    }
}
impl Scope<'_> {
    fn error(&self, node: &impl Ranged, message: &str) -> Diagnostic {
        Diagnostic {
            hint: None,
            kind: "unsupported",
            message: message.into(),
            span: Span::of(self.source, node.range()),
        }
    }
    fn fresh(&self, id: &str, node: &impl Ranged) -> Check<()> {
        let reserved="as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final macro override priv typeof unsized virtual yield try _ main i64 sum len print int list input py_input range PyValue py_index py_mod";
        if reserved.split_whitespace().any(|n| n == id)
            || self.names.contains_key(id)
            || self.program.functions.iter().any(|f| f.name == id)
        {
            return Err(self.error(node,&format!("Choose a fresh name for '{id}'. Reserved names and reassignment are unsupported.")));
        }
        Ok(())
    }
    fn statement(&mut self, stmt: &Stmt) -> Check<()> {
        if self.control(stmt)? {
            return Ok(());
        }
        if let Stmt::FunctionDef(f) = stmt {
            if self.depth > 0 {
                return Err(self.error(f, "Nested function definitions are unsupported."));
            }
            return self.function(f);
        }
        let action = match stmt {
            Stmt::AnnAssign(s) => {
                let id =
                    name(&s.target).ok_or_else(|| self.error(stmt, "Annotate a single name."))?;
                self.fresh(id, stmt)?;
                let value = s
                    .value
                    .as_deref()
                    .ok_or_else(|| self.error(stmt, "Initialize the annotated variable."))?;
                let (ty, x) = self.expr(value, true)?;
                if annotation(&s.annotation) != Some(ty) {
                    return Err(self.error(stmt, "The annotation must match the assigned type."));
                }
                if ty == Type::List && matches!(x, Expr::Name(_)) {
                    return Err(self.error(stmt, "Use an unannotated assignment to move a list."));
                }
                self.names.insert(id.into(), ty);
                Action::Bind(id.into(), ty, x)
            }
            Stmt::Assign(s) if s.targets.len() == 1 => {
                let id = name(&s.targets[0])
                    .ok_or_else(|| self.error(stmt, "Assign to a single variable."))?;
                let (ty, e) = self.expr(&s.value, true)?;
                if self.names.contains_key(id) {
                    return self.update(stmt, id, ty, e);
                }
                self.fresh(id, stmt)?;
                if let (Type::List | Type::Mixed | Type::Dict, Expr::Name(old)) = (ty, &e) {
                    if self.depth > 0 {
                        return Err(self.error(
                            stmt,
                            "A conditional move could invalidate the original owner.",
                        ));
                    }
                    self.moved.insert(old.clone());
                }
                self.names.insert(id.into(), ty);
                Action::Bind(id.into(), ty, e)
            }
            _ if append(stmt).is_some() => {
                let (id, arg) = append(stmt).unwrap();
                if self.names.get(id) != Some(&Type::List)
                    || self.moved.contains(id)
                    || self.frozen.contains(id)
                {
                    return Err(self.error(stmt, "append needs a list that is still owned here."));
                }
                let item = self.integer(arg, false)?;
                self.program.mutable.insert(id.into());
                Action::Append(id.into(), item)
            }
            Stmt::Expr(e) => {
                if let Py::Call(c) = e.value.as_ref() {
                    if name(&c.func) == Some("print") && c.keywords.is_empty() {
                        if c.args.len() == 1 {
                            let (ty, value) = self.expr(&c.args[0], true)?;
                            Action::Print(ty, value)
                        } else {
                            let values = c
                                .args
                                .iter()
                                .map(|x| self.expr(x, false))
                                .collect::<Check<_>>()?;
                            Action::Print(Type::Text, Expr::Format(values, true))
                        }
                    } else {
                        return Err(self.error(
                            stmt,
                            "Use print(value), list.append(value), or assign the call result.",
                        ));
                    }
                } else {
                    return Err(self.error(
                        stmt,
                        "Unsupported expression statement. Generators and yield are not supported.",
                    ));
                }
            }
            _ => {
                return Err(self.error(
                    stmt,
                    "Unsupported statement. Try a function, assignment, append or print.",
                ))
            }
        };
        self.program.actions.push((stmt.range(), action));
        Ok(())
    }
}
