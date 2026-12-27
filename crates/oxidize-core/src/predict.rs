//! Bounded constant evaluation of the checked IR, never execution of Python or Rust.
use crate::model::*;
use std::collections::HashMap;

#[derive(Clone, PartialOrd, PartialEq)]
enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    List(Vec<i64>),
    Mixed(Vec<Value>),
    Dict(Vec<(String, Value)>),
    Text(String),
}
impl Value {
    fn truth(self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(b),
            _ => None,
        }
    }
    fn sequence(self) -> Option<Vec<Value>> {
        match self {
            Self::Mixed(xs) => Some(xs),
            Self::List(xs) => Some(xs.into_iter().map(Self::Int).collect()),
            _ => None,
        }
    }
    fn int(self) -> Option<i64> {
        if let Self::Int(n) = self {
            Some(n)
        } else {
            None
        }
    }
    fn items(self) -> Option<Vec<i64>> {
        if let Self::List(xs) = self {
            Some(xs)
        } else {
            None
        }
    }
    fn repr(&self) -> String {
        if let Self::Text(s) = self {
            format!("'{}'", s.escape_debug())
        } else {
            self.display()
        }
    }
    fn display(&self) -> String {
        match self {
            Self::Int(n) => n.to_string(),
            Self::Float(n) => format!("{n:?}"),
            Self::Bool(b) => if *b { "True" } else { "False" }.to_string(),
            Self::Dict(items) => format!(
                "{{{}}}",
                items
                    .iter()
                    .map(|(key, x)| format!("'{}': {}", key.escape_debug(), x.repr()))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::Mixed(xs) => format!(
                "[{}]",
                xs.iter()
                    .map(|x| match x {
                        Value::Text(s) => format!("'{}'", s.escape_debug()),
                        _ => x.display(),
                    })
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Self::List(xs) => format!("{xs:?}"),
            Self::Text(s) => s.clone(),
        }
    }
}
struct Env {
    vars: HashMap<String, Value>,
    fuel: usize,
}
impl Env {
    fn new() -> Self {
        Self {
            vars: HashMap::new(),
            fuel: 50_000,
        }
    }
    fn get(&self, n: &str) -> Option<&Value> {
        self.vars.get(n)
    }
    fn get_mut(&mut self, n: &str) -> Option<&mut Value> {
        self.vars.get_mut(n)
    }
    fn insert(&mut self, n: String, v: Value) {
        self.vars.insert(n, v);
    }
    fn remove(&mut self, n: &str) {
        self.vars.remove(n);
    }
}
fn eval(e: &Expr, p: &Program, env: &mut Env) -> Option<Value> {
    env.fuel = env.fuel.checked_sub(1)?;
    Some(match e {
        Expr::Input(_) => return None,
        Expr::ParseInt(x) => {
            let Value::Text(s) = eval(x, p, env)? else {
                return None;
            };
            Value::Int(s.trim().parse().ok()?)
        }
        Expr::Number(n) => Value::Int(*n),
        Expr::Float(n) => Value::Float(*n),
        Expr::Bool(b) => Value::Bool(*b),
        Expr::ToFloat(x) => Value::Float(eval(x, p, env)?.int()? as f64),
        Expr::Text(s) => Value::Text(s.clone()),
        Expr::List(xs) => Value::List(
            xs.iter()
                .map(|x| eval(x, p, env)?.int())
                .collect::<Option<_>>()?,
        ),
        Expr::Mixed(xs) => Value::Mixed(
            xs.iter()
                .map(|(_, x)| eval(x, p, env))
                .collect::<Option<_>>()?,
        ),
        Expr::Index(xs, index) => {
            let items = eval(xs, p, env)?.sequence()?;
            let i = eval(index, p, env)?.int()?;
            items
                .get(if i < 0 {
                    (items.len() as i64 + i) as usize
                } else {
                    i as usize
                })?
                .clone()
        }
        Expr::Compare(a, op, b) => {
            let x = eval(a, p, env)?;
            let y = eval(b, p, env)?;
            Value::Bool(match *op {
                "==" => x == y,
                "!=" => x != y,
                "<" => x < y,
                "<=" => x <= y,
                ">" => x > y,
                _ => x >= y,
            })
        }
        Expr::Mod(a, b) => {
            let x = eval(a, p, env)?.int()?;
            let y = eval(b, p, env)?.int()?;
            if y == 0 {
                return None;
            }
            let r = x.wrapping_rem(y);
            Value::Int(if r != 0 && (r < 0) != (y < 0) {
                r + y
            } else {
                r
            })
        }
        Expr::Logic(parts, and) => {
            for part in parts {
                if eval(part, p, env)?.truth()? != *and {
                    return Some(Value::Bool(!and));
                }
            }
            Value::Bool(*and)
        }
        Expr::Not(x) => Value::Bool(!eval(x, p, env)?.truth()?),
        Expr::Select(c, a, b) => eval(if eval(c, p, env)?.truth()? { a } else { b }, p, env)?,
        Expr::Format(parts, spaces) => {
            let mut s = String::new();
            for (i, (_, x)) in parts.iter().enumerate() {
                if i > 0 && *spaces {
                    s.push(' ')
                }
                s.push_str(&eval(x, p, env)?.display());
                if s.len() > 65536 {
                    return None;
                }
            }
            Value::Text(s)
        }
        Expr::Name(n) => env.get(n)?.clone(),
        Expr::Sum(x) => Value::Int(
            eval(x, p, env)?
                .items()?
                .into_iter()
                .try_fold(0i64, i64::checked_add)?,
        ),
        Expr::Len(x) => Value::Int(match eval(x, p, env)? {
            Value::Dict(entries) => entries.len(),
            xs => xs.sequence()?.len(),
        } as i64),
        Expr::Math(a, op, b) => {
            let a = eval(a, p, env)?;
            let b = eval(b, p, env)?;
            if let (Value::Float(x), Value::Float(y)) = (&a, &b) {
                let n = match op {
                    '+' => x + y,
                    '-' => x - y,
                    '*' => x * y,
                    _ => x / y,
                };
                return n.is_finite().then_some(Value::Float(n));
            }
            let a = a.int()?;
            let b = b.int()?;
            Value::Int(match op {
                '+' => a.checked_add(b),
                '-' => a.checked_sub(b),
                _ => a.checked_mul(b),
            }?)
        }
        Expr::StrLen(x) => {
            let Value::Text(s) = eval(x, p, env)? else {
                return None;
            };
            Value::Int(s.chars().count() as i64)
        }
        Expr::Dict(entries) => {
            let mut result = Vec::new();
            for (k, _, e) in entries {
                result.push((k.clone(), eval(e, p, env)?));
            }
            Value::Dict(result)
        }
        Expr::Lookup(base, key) => {
            let Value::Dict(values) = eval(base, p, env)? else {
                return None;
            };
            let Value::Text(key) = eval(key, p, env)? else {
                return None;
            };
            values.into_iter().find(|(k, _)| *k == key)?.1
        }
        Expr::Comprehension(id, iter, filter, x) => {
            let values = sequence(iter, p, env)?;
            let mut items = Vec::new();
            for v in values {
                env.insert(id.clone(), v);
                if let Some(test) = filter {
                    if !eval(test, p, env)?.truth()? {
                        continue;
                    }
                }
                items.push(eval(x, p, env)?.int()?);
            }
            env.remove(id);
            Value::List(items)
        }
        Expr::Call(i, args) => {
            let f = &p.functions[*i];
            let mut locals = Env::new();
            for ((param, _), arg) in f.params.iter().zip(args) {
                let mut v = eval(arg, p, env)?;
                if let Some((_, n)) = f.append {
                    if let Value::List(xs) = &mut v {
                        xs.push(n)
                    }
                    if let Expr::Name(name) = arg {
                        env.insert(name.clone(), v.clone());
                    }
                }
                locals.insert(param.clone(), v);
            }
            locals.fuel = env.fuel;
            if !f.locals.actions.is_empty() {
                walk(
                    &f.locals,
                    &f.locals.actions,
                    &mut locals,
                    &mut String::new(),
                    &mut 4096,
                )?;
            }
            let result = eval(&f.body, p, &mut locals)?;
            env.fuel = locals.fuel;
            result
        }
    })
}
fn sequence(iter: &Iter, p: &Program, env: &mut Env) -> Option<Vec<Value>> {
    match iter {
        Iter::Range(a, b) => {
            let a = eval(a, p, env)?.int()?;
            let b = eval(b, p, env)?.int()?;
            if b.saturating_sub(a) > 4096 {
                return None;
            }
            Some((a..b).map(Value::Int).collect())
        }
        Iter::Values(xs) => eval(xs, p, env)?.sequence(),
    }
}
fn elements(xs: &[i64]) -> Vec<String> {
    xs.iter().map(ToString::to_string).collect()
}

pub fn annotate(p: &Program, out: &mut Translation) {
    out.prediction = predict(p, &mut out.memory)
}
fn predict(p: &Program, events: &mut Vec<Memory>) -> Option<String> {
    let mut env = Env::new();
    if p.functions.iter().any(|f| !f.locals.actions.is_empty())
        || p.actions
            .iter()
            .any(|(_, a)| matches!(a, Action::For(..) | Action::While(..) | Action::If(..)))
    {
        let mut out = String::new();
        walk(p, &p.actions, &mut env, &mut out, &mut 4096)?;
        return Some(out);
    }
    let mut owners = HashMap::new();
    let offset = p
        .functions
        .iter()
        .map(|f| 2 + usize::from(f.append.is_some()))
        .sum::<usize>();
    let mut text = String::new();
    for (i, (_, action)) in p.actions.iter().enumerate() {
        let index = offset + i;
        match action {
            Action::If(..)
            | Action::While(..)
            | Action::For(..)
            | Action::Continue
            | Action::Break => return None,
            Action::Set(n, e) => {
                let v = eval(e, p, &mut env)?;
                env.insert(n.clone(), v);
            }
            Action::Bind(id, ty, e) => {
                let before = match e {
                    Expr::Call(_, arg) => {
                        if let [Expr::Name(n)] = arg.as_slice() {
                            Some((n, env.get(n)?.clone()))
                        } else {
                            None
                        }
                    }
                    Expr::Name(n) if *ty == Type::List => Some((n, env.get(n)?.clone())),
                    _ => None,
                };
                let v = eval(e, p, &mut env)?;
                if let Some((owner, Value::List(xs))) = before {
                    let (kind, function, parameter, inside) = match e {
                        Expr::Call(i, _) => {
                            let f = &p.functions[*i];
                            let start = p.functions[..*i]
                                .iter()
                                .map(|g| 2 + usize::from(g.append.is_some()))
                                .sum::<usize>();
                            (
                                if f.append.is_some() {
                                    "mutable"
                                } else {
                                    "shared"
                                },
                                f.name.clone(),
                                f.params[0].0.clone(),
                                start + 1,
                            )
                        }
                        _ => ("move", String::new(), id.clone(), index),
                    };
                    if events.len() < 32 && xs.len() <= 256 {
                        events.push(Memory {
                            kind,
                            owner: owner.clone(),
                            parameter,
                            function,
                            result: id.clone(),
                            before: elements(&xs),
                            after: elements(&env.get(owner)?.clone().items()?),
                            value: v.display(),
                            steps: [*owners.get(owner)?, inside, index],
                        })
                    }
                    if kind == "move" {
                        env.remove(owner);
                    }
                }
                if *ty == Type::List {
                    owners.insert(id.clone(), index);
                }
                env.insert(id.clone(), v);
            }
            Action::Append(n, e) => {
                let item = eval(e, p, &mut env)?.int()?;
                if let Value::List(xs) = env.get_mut(n)? {
                    xs.push(item);
                }
                owners.insert(n.clone(), index);
            }
            Action::Print(_, e) => {
                text.push_str(&eval(e, p, &mut env)?.display());
                text.push('\n');
                if text.len() > 65536 {
                    return None;
                }
            }
        }
    }
    Some(text)
}
mod walk;
use walk::walk;
