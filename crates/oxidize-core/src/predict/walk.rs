use super::*;

pub(super) enum Flow {
    Next,
    Break,
    Continue,
}

pub(super) fn walk(
    p: &Program,
    block: &Block,
    env: &mut Env,
    out: &mut String,
    budget: &mut usize,
) -> Option<Flow> {
    for (_, action) in block {
        *budget = budget.checked_sub(1)?;
        match action {
            Action::Bind(n, _, e) | Action::Set(n, e) => {
                let v = eval(e, p, env)?;
                if matches!(&v,Value::Text(s) if s.len()>65536) {
                    return None;
                }
                env.insert(n.clone(), v);
            }
            Action::Append(n, e) => {
                let item = eval(e, p, env)?.int()?;
                if let Value::List(xs) = env.get_mut(n)? {
                    xs.push(item);
                }
            }
            Action::Print(_, e) => {
                out.push_str(&eval(e, p, env)?.display());
                out.push('\n');
                if out.len() > 65536 {
                    return None;
                }
            }
            Action::If(c, a, b) => {
                let selected = if eval(c, p, env)?.truth()? { a } else { b };
                match walk(p, selected, env, out, budget)? {
                    Flow::Next => {}
                    other => return Some(other),
                }
            }
            Action::For(id, iter, body) => {
                let values: Box<dyn Iterator<Item = Value>> = match iter {
                    Iter::Range(start, end) => Box::new(
                        (eval(start, p, env)?.int()?..eval(end, p, env)?.int()?).map(Value::Int),
                    ),
                    Iter::Values(xs) => Box::new(eval(xs, p, env)?.sequence()?.into_iter()),
                };
                for value in values {
                    env.insert(id.clone(), value);
                    if matches!(walk(p, body, env, out, budget)?, Flow::Break) {
                        break;
                    }
                }
                env.remove(id);
            }
            Action::While(c, body) => {
                while eval(c, p, env)?.truth()? {
                    if matches!(walk(p, body, env, out, budget)?, Flow::Break) {
                        break;
                    }
                }
            }
            Action::Continue => return Some(Flow::Continue),
            Action::Break => return Some(Flow::Break),
        }
    }
    Some(Flow::Next)
}
