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
            Action::Unpack(ids, values, _) => {
                let evaluated = values
                    .iter()
                    .map(|v| eval(v, p, env))
                    .collect::<Option<Vec<_>>>()?;
                for (id, v) in ids.iter().zip(evaluated) {
                    env.insert(id.clone(), v)
                }
            }
            Action::Store(n, value, index) => {
                let x = eval(value, p, env)?.int()?;
                let i = eval(index, p, env)?.int()?;
                let Value::List(xs) = env.get_mut(n)? else {
                    return None;
                };
                let i = if i < 0 { xs.len() as i64 + i } else { i };
                *xs.get_mut(usize::try_from(i).ok()?)? = x;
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
            Action::Match(subject, arms) => {
                let value = eval(subject, p, env)?;
                for arm in arms {
                    let matched = if let Some(patterns) = &arm.patterns {
                        let mut found = false;
                        for pattern in patterns {
                            if eval(pattern, p, env)? == value {
                                found = true;
                                break;
                            }
                        }
                        found
                    } else {
                        true
                    };
                    if matched
                        && arm
                            .guard
                            .as_ref()
                            .map(|g| eval(g, p, env)?.truth())
                            .unwrap_or(Some(true))?
                    {
                        match walk(p, &arm.body, env, out, budget)? {
                            Flow::Next => (),
                            other => return Some(other),
                        }
                        break;
                    }
                }
            }
            Action::For(id, iter, body, otherwise, reuse) => {
                let mut complete = true;
                for value in sequence(iter, p, env)? {
                    env.insert(id.clone(), value);
                    if matches!(walk(p, body, env, out, budget)?, Flow::Break) {
                        complete = false;
                        break;
                    }
                }
                if matches!(reuse, LoopTarget::Local) {
                    env.remove(id);
                }
                if complete {
                    match walk(p, otherwise, env, out, budget)? {
                        Flow::Next => (),
                        other => return Some(other),
                    }
                }
            }
            Action::While(c, body, otherwise) => {
                let mut complete = true;
                while eval(c, p, env)?.truth()? {
                    if matches!(walk(p, body, env, out, budget)?, Flow::Break) {
                        complete = false;
                        break;
                    }
                }
                if complete {
                    match walk(p, otherwise, env, out, budget)? {
                        Flow::Next => (),
                        other => return Some(other),
                    }
                }
            }
            Action::Continue => return Some(Flow::Continue),
            Action::Break => return Some(Flow::Break),
        }
    }
    Some(Flow::Next)
}
