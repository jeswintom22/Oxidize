//! Bounded constant evaluation of the checked IR, never execution of Python or Rust.
use crate::model::*;
use std::collections::BTreeSet;
use std::collections::HashMap;

#[derive(Clone, PartialOrd, PartialEq)]
enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    List(Vec<i64>),
    Set(BTreeSet<i64>),
    Mixed(Vec<Value>),
    Dict(Vec<(String, Value)>),
    Text(String),
}
impl Value {
    fn truth(self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(b),
            Self::Int(n) => Some(n != 0),
            Self::Float(n) => Some(n != 0.),
            Self::Text(x) => Some(!x.is_empty()),
            Self::List(x) => Some(!x.is_empty()),
            Self::Set(x) => Some(!x.is_empty()),
            Self::Mixed(x) => Some(!x.is_empty()),
            Self::Dict(x) => Some(!x.is_empty()),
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
            Self::Set(xs) => format!("{xs:?}"),
            Self::Text(s) => s.clone(),
        }
    }
}
include!("emit/slice.txt");
struct Env {
    vars: HashMap<String, Value>,
    depth: usize,
    fuel: usize,
}
impl Env {
    fn new() -> Self {
        Self {
            vars: HashMap::new(),
            depth: 0,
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
        Expr::Set(xs) => Value::Set(
            xs.iter()
                .map(|x| eval(x, p, env)?.int())
                .collect::<Option<_>>()?,
        ),
        Expr::SetFrom(x) => match eval(x, p, env)? {
            Value::List(xs) => Value::Set(xs.into_iter().collect()),
            Value::Set(xs) => Value::Set(xs),
            _ => return None,
        },
        Expr::SetOp(a, op, b) => {
            let (Value::Set(a), Value::Set(b)) = (eval(a, p, env)?, eval(b, p, env)?) else {
                return None;
            };
            Value::Set(match op {
                '&' => a.intersection(&b).copied().collect(),
                '|' => a.union(&b).copied().collect(),
                '^' => a.symmetric_difference(&b).copied().collect(),
                _ => a.difference(&b).copied().collect(),
            })
        }
        Expr::Builtin(op, args) => {
            let values = args
                .iter()
                .map(|x| eval(x, p, env))
                .collect::<Option<Vec<_>>>()?;
            match op {
                Builtin::SortedSet => match &values[0] {
                    Value::Set(xs) => Value::List(xs.iter().copied().collect()),
                    _ => return None,
                },
                Builtin::AbsInt => Value::Int(values[0].clone().int()?.checked_abs()?),
                Builtin::AbsFloat => match values[0] {
                    Value::Float(n) => Value::Float(n.abs()),
                    _ => return None,
                },
                Builtin::Min | Builtin::Max | Builtin::MinFloat | Builtin::MaxFloat => {
                    let mut best = values[0].clone();
                    for v in &values[1..] {
                        let replace = if matches!(op, Builtin::Min | Builtin::MinFloat) {
                            v < &best
                        } else {
                            v > &best
                        };
                        if replace {
                            best = v.clone();
                        }
                    }
                    best
                }
                _ => {
                    let mut xs = values.into_iter().next()?.items()?;
                    match op {
                        Builtin::MinList => Value::Int(*xs.iter().min()?),
                        Builtin::MaxList => Value::Int(*xs.iter().max()?),
                        Builtin::All => Value::Bool(xs.iter().all(|x| *x != 0)),
                        Builtin::Any => Value::Bool(xs.iter().any(|x| *x != 0)),
                        Builtin::Sorted => {
                            xs.sort();
                            Value::List(xs)
                        }
                        Builtin::Reversed => {
                            xs.reverse();
                            Value::List(xs)
                        }
                        _ => return None,
                    }
                }
            }
        }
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
        Expr::CharAt(s, i) => {
            let Value::Text(text) = eval(s, p, env)? else {
                return None;
            };
            let i = eval(i, p, env)?.int()?;
            let pos = if i < 0 {
                text.chars().count() as i64 + i
            } else {
                i
            };
            Value::Text(text.chars().nth(pos.try_into().ok()?)?.to_string())
        }
        Expr::Slice(_, base, bounds) => {
            let value = eval(base, p, env)?;
            let mut b = [None; 3];
            for (i, x) in bounds.iter().enumerate() {
                if let Some(e) = x {
                    b[i] = Some(eval(e, p, env)?.int()?)
                }
            }
            let step = b[2].unwrap_or(1);
            if step == 0 {
                return None;
            }
            match value {
                Value::List(xs) => Value::List(py_slice(&xs, b[0], b[1], step)),
                Value::Text(s) => Value::Text(
                    py_slice(&s.chars().collect::<Vec<_>>(), b[0], b[1], step)
                        .into_iter()
                        .collect(),
                ),
                Value::Mixed(xs) => Value::Mixed(
                    py_slice(&xs.iter().collect::<Vec<_>>(), b[0], b[1], step)
                        .into_iter()
                        .cloned()
                        .collect(),
                ),
                _ => return None,
            }
        }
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
        Expr::Contains(_, a, b) => {
            let needle = eval(a, p, env)?;
            let haystack = eval(b, p, env)?;
            Value::Bool(match (needle, haystack) {
                (Value::Int(n), Value::List(xs)) => xs.contains(&n),
                (Value::Int(n), Value::Set(xs)) => xs.contains(&n),
                (Value::Text(s), Value::Text(text)) => text.contains(&s),
                (Value::Text(s), Value::Dict(entries)) => entries.iter().any(|(k, _)| *k == s),
                _ => return None,
            })
        }
        Expr::Chain(items, ops) => {
            let mut left = eval(&items[0].1, p, env)?;
            for (op, (_, e)) in ops.iter().zip(&items[1..]) {
                let right = eval(e, p, env)?;
                let cmp = |n: i64, x: f64| {
                    (n as i128).cmp(&(x as i128)).then_with(|| {
                        0.0_f64
                            .partial_cmp(&x.fract())
                            .unwrap_or(std::cmp::Ordering::Equal)
                    })
                };
                let order = match (&left, &right) {
                    (Value::Float(x), Value::Int(n)) => cmp(*n, *x).reverse(),
                    (Value::Int(n), Value::Float(x)) => cmp(*n, *x),
                    _ => left.partial_cmp(&right)?,
                };
                if !match *op {
                    "==" => order.is_eq(),
                    "!=" => !order.is_eq(),
                    "<" => order.is_lt(),
                    "<=" => order.is_le(),
                    ">" => order.is_gt(),
                    _ => order.is_ge(),
                } {
                    return Some(Value::Bool(false));
                }
                left = right;
            }
            Value::Bool(true)
        }
        Expr::AsInt(x) => Value::Int(eval(x, p, env)?.truth()? as i64),
        Expr::Truth(_, x) => Value::Bool(eval(x, p, env)?.truth()?),
        Expr::Choice(_, xs, and) => {
            for (i, x) in xs.iter().enumerate() {
                let v = eval(x, p, env)?;
                if i + 1 == xs.len() || v.clone().truth()? != *and {
                    return Some(v);
                }
            }
            return None;
        }
        Expr::Floor(a, b) => {
            let x = eval(a, p, env)?.int()?;
            let y = eval(b, p, env)?.int()?;
            let q = x.checked_div(y)?;
            let r = x % y;
            Value::Int(q - i64::from(r != 0 && (r < 0) != (y < 0)))
        }
        Expr::Pow(a, b) => Value::Int(
            eval(a, p, env)?
                .int()?
                .checked_pow(eval(b, p, env)?.int()?.try_into().ok()?)?,
        ),
        Expr::Repeat(a, b, first) => {
            let (a, b) = (eval(a, p, env)?, eval(b, p, env)?);
            let (s, n) = if *first { (b, a) } else { (a, b) };
            let Value::Text(s) = s else { return None };
            let count = usize::try_from(n.int()?.max(0)).ok()?;
            if s.len().checked_mul(count)? > 65536 {
                return None;
            }
            Value::Text(s.repeat(count))
        }
        Expr::Concat(a, b) => {
            let mut xs = eval(a, p, env)?.items()?;
            let ys = eval(b, p, env)?.items()?;
            if xs.len() + ys.len() > 4096 {
                return None;
            }
            xs.extend(ys);
            Value::List(xs)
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
            Value::Set(xs) => xs.len(),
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
                '&' => Some(a & b),
                '|' => Some(a | b),
                '^' => Some(a ^ b),
                _ => a.checked_mul(b),
            }?)
        }
        Expr::StrLen(x) => {
            let Value::Text(s) = eval(x, p, env)? else {
                return None;
            };
            Value::Int(s.chars().count() as i64)
        }
        Expr::Map(entries) | Expr::Dict(entries) => {
            let mut result = Vec::new();
            for (k, _, e) in entries {
                let value = eval(e, p, env)?;
                if let Some((_, old)) = result.iter_mut().find(|(key, _)| key == k) {
                    *old = value;
                } else {
                    result.push((k.clone(), value));
                }
            }
            Value::Dict(result)
        }
        Expr::MapRead(base, key) | Expr::Lookup(base, key) => {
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
        Expr::OrderedCall(i, args) => {
            let mut values = vec![None; args.len()];
            for (index, arg) in args {
                values[*index] = Some(eval(arg, p, env)?);
            }
            let values = values.into_iter().collect::<Option<Vec<_>>>()?;
            run_function(*i, values, p, env)?
        }
        Expr::Invoke(i, _, args) | Expr::Call(i, args) => {
            if env.depth >= 32 {
                return None;
            }
            let f = &p.functions[*i];
            let mut values = Vec::new();
            for (_, arg) in f.params.iter().zip(args) {
                let mut v = eval(arg, p, env)?;
                if let Some((_, n)) = f.append {
                    if let Value::List(xs) = &mut v {
                        xs.push(n)
                    }
                    if let Expr::Name(name) = arg {
                        env.insert(name.clone(), v.clone());
                    }
                }
                values.push(v);
            }
            run_function(*i, values, p, env)?
        }
    })
}
fn run_function(i: usize, values: Vec<Value>, p: &Program, env: &mut Env) -> Option<Value> {
    if env.depth >= 32 {
        return None;
    }
    let f = &p.functions[i];
    let mut locals = Env::new();
    for ((param, _), value) in f.params.iter().zip(values) {
        locals.insert(param.clone(), value);
    }
    locals.depth = env.depth + 1;
    locals.fuel = env.fuel;
    if !f.locals.actions.is_empty() {
        walk(
            p,
            &f.locals.actions,
            &mut locals,
            &mut String::new(),
            &mut 4096,
        )?;
    }
    let mut tail = &f.body;
    if let Some((_, test, early)) = &f.guard {
        if eval(test, p, &mut locals)?.truth()? {
            tail = early;
        }
    }
    let result = eval(tail, p, &mut locals)?;
    env.fuel = locals.fuel;
    Some(result)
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
        Iter::Step(start, end, step) => {
            let mut n = eval(start, p, env)?.int()?;
            let stop = eval(end, p, env)?.int()?;
            let step = eval(step, p, env)?.int()?;
            if step == 0 {
                return None;
            }
            let mut result = Vec::new();
            while if step > 0 { n < stop } else { n > stop } {
                if result.len() >= 4096 {
                    return None;
                }
                result.push(Value::Int(n));
                let Some(next) = n.checked_add(step) else {
                    break;
                };
                n = next;
            }
            Some(result)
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
    if p.functions
        .iter()
        .any(|f| !f.locals.actions.is_empty() || f.guard.is_some())
        || p.actions.iter().any(|(_, a)| {
            matches!(
                a,
                Action::Unpack(..)
                    | Action::Store(..)
                    | Action::For(..)
                    | Action::While(..)
                    | Action::If(..)
                    | Action::Match(..)
            )
        })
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
            Action::Unpack(..)
            | Action::Store(..)
            | Action::If(..)
            | Action::Match(..)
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
