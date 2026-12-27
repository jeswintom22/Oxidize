use crate::model::*;
use rustpython_parser::{
    ast::{self, Expr as Py, Ranged, Stmt},
    text_size::TextRange,
};
use std::collections::{HashMap, HashSet};

mod operators;
use operators::numeric;
mod control;
mod expressions;
mod functions;
type Check<T> = Result<T, Diagnostic>;
struct Scope<'a> {
    source: &'a str,
    program: Program,
    names: HashMap<String, Type>,
    signatures: HashMap<String, (usize, Vec<Type>, Type)>,
    aliases: HashMap<String, String>,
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
        signatures: HashMap::new(),
        aliases: HashMap::new(),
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
    fn owner(&self, id: &str) -> String {
        self.aliases.get(id).cloned().unwrap_or_else(|| id.into())
    }
    fn error(&self, node: &impl Ranged, message: &str) -> Diagnostic {
        Diagnostic {
            severity: Severity::Error,
            code: "OX100",
            hint: None,
            kind: "unsupported",
            message: message.into(),
            span: Span::of(self.source, node.range()),
        }
    }
    fn fresh(&self, id: &str, node: &impl Ranged) -> Check<()> {
        let reserved="as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref return self Self static struct super trait true type unsafe use where while async await dyn abstract become box do final macro override priv typeof unsized virtual yield try _ main i64 sum len print int list input py_input range PyValue py_index py_mod";
        if reserved.split_whitespace().any(|n| n == id)
            || id.starts_with("__ox")
            || id.starts_with("py_")
            || matches!(
                id,
                "PyDict"
                    | "HashMap"
                    | "Vec"
                    | "String"
                    | "Some"
                    | "None"
                    | "Ok"
                    | "Err"
                    | "std"
                    | "abs"
                    | "min"
                    | "max"
                    | "sorted"
                    | "reversed"
                    | "all"
                    | "any"
                    | "set"
                    | "frozenset"
            )
            || self.signatures.contains_key(id)
            || self.names.contains_key(id)
            || self.program.functions.iter().any(|f| f.name == id)
        {
            return Err(self.error(node,&format!("Choose a fresh name for '{id}'. The name is already bound or reserved by Rust or the generated helpers.")));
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
            Stmt::Import(s) => return Err(self.error(stmt,&format!("Oxidise cannot resolve Python modules such as '{}'. Translate the module separately or use a matching Rust standard library API.",s.names[0].name)).classified("OX110")),
            Stmt::ImportFrom(s) => return Err(self.error(stmt,&format!("Oxidise cannot import '{}' from '{}'. Define a local function with the same behavior first.",s.names[0].name,s.module.as_ref().map(|n|n.as_str()).unwrap_or("a relative module"))).classified("OX110")),
            Stmt::ClassDef(c)=>return Err(self.error(stmt,&format!("Oxidise cannot infer a Rust struct for class '{}'. Start with a function and typed parameters, then group the fields in a Rust struct.",c.name)).classified("OX111")),
            Stmt::Try(_)=>return Err(self.error(stmt,"Oxidise does not translate exceptions yet. In Rust, return Result and match on Ok and Err to handle failures.").classified("OX112")),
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
                if let (Py::Tuple(dest),Py::Tuple(src))=(&s.targets[0],s.value.as_ref()){
                    if dest.elts.len()!=src.elts.len()||dest.elts.len()<2{
                        return Err(self.error(stmt,"Match the number of tuple targets and values. Use at least two distinct names."))
                    }
                    let mut names=Vec::new();
                    let mut values=Vec::new();
                    let mut types=Vec::new();
                    let declare=name(&dest.elts[0]).is_some_and(|id|!self.names.contains_key(id));
                    for (target,value) in dest.elts.iter().zip(&src.elts) {
                        let id=name(target).ok_or_else(||self.error(target,"Unpack into simple names."))?;
                        let (ty,x)=self.expr(value,false)?;
                        if !matches!(ty,Type::Int|Type::Bool|Type::Float) || names.iter().any(|n|n==id) || self.frozen.contains(id){
                            return Err(self.error(target,"Use distinct numeric or boolean names for tuple assignment."));
                        }
                        if declare {self.fresh(id,target)?}
                        else if self.names.get(id)!=Some(&ty){return Err(self.error(target,"Use all new names or matching existing variables for tuple assignment."))}
                        else {self.program.mutable.insert(id.into());}
                        names.push(id.to_string());values.push(x);types.push(ty);
                    }
                    self.names.extend(names.iter().cloned().zip(types));
                    self.program.actions.push((stmt.range(),Action::Unpack(names,values,declare)));
                    return Ok(())
                }
                if let Py::Subscript(target)=&s.targets[0] {
                    let id=name(&target.value).ok_or_else(||self.error(target,"Assign through a named integer list."))?;
                    let owner=self.owner(id);
                    if self.names.get(&owner)!=Some(&Type::List)||self.frozen.contains(&owner){
                        return Err(self.error(target,"Only owned integer lists can be updated by index. Finish iterating or borrowing before writing."));
                    }
                    let value=self.integer(&s.value,false)?;
                    let index=self.integer(&target.slice,false)?;
                    self.program.mutable.insert(owner.clone());
                    self.program.store=true;
                    self.program.actions.push((stmt.range(),Action::Store(owner,value,index)));
                    return Ok(());
                }
                let id = name(&s.targets[0])
                    .ok_or_else(|| self.error(stmt, "Assign to a single variable."))?;
                let (ty, e) = self.expr(&s.value, true)?;
                if self.names.contains_key(id) {
                    return self.update(stmt, id, ty, e);
                }
                self.fresh(id, stmt)?;
                if let (Type::List | Type::Set | Type::FrozenSet | Type::Mixed | Type::Dict | Type::Map(_), Expr::Name(old)) = (ty, &e) {
                    if self.depth > 0 {
                        return Err(self.error(
                            stmt,
                            "A conditional move could invalidate the original owner.",
                        ));
                    }
                    if matches!(ty,Type::List|Type::Set|Type::FrozenSet) {
                        // Every Python name now resolves to the new Rust owner.
                        for owner in self.aliases.values_mut(){
                            if owner==old{*owner=id.into();}
                        }
                        self.aliases.insert(old.clone(),id.into());
                    }else{self.moved.insert(old.clone());}
                }
                self.names.insert(id.into(), ty);
                Action::Bind(id.into(), ty, e)
            }
            _ if append(stmt).is_some() => {
                let (id, arg) = append(stmt).unwrap();
                let owner=self.owner(id);
                let id=owner.as_str();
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
                            if matches!(ty,Type::Set|Type::FrozenSet) {
                                return Err(self.error(&c.args[0],"Set display order differs across runtimes. Print sorted(set) instead."));
                            }
                            Action::Print(ty, value)
                        } else {
                            let values = c
                                .args
                                .iter()
                                .map(|x| self.expr(x, false))
                                .collect::<Check<Vec<_>>>()?;
                            if values.iter().any(|(t,_)|matches!(t,Type::Set|Type::FrozenSet)) {
                                return Err(self.error(stmt,"Print sorted(set) to use a stable order."));
                            }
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
