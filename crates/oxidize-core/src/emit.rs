use crate::model::*;
use rustpython_parser::text_size::TextRange;

struct Writer<'a> {
    source: &'a str,
    output: Translation,
    line: usize,
    indent: usize,
    loop_flag: Option<usize>,
}
impl Writer<'_> {
    fn raw(&mut self, s: &str) {
        if !s.is_empty() {
            self.output.rust.push_str(&"    ".repeat(self.indent));
        }
        self.output.rust.push_str(s);
        self.output.rust.push('\n');
        self.line += 1;
    }
    fn mapped(
        &mut self,
        range: TextRange,
        code: String,
        title: &str,
        explanation: String,
        event: &'static str,
    ) {
        let start = Position {
            line: self.line,
            column: self.indent * 4 + code.len() - code.trim_start().len() + 1,
        };
        for part in code.lines() {
            self.raw(part)
        }
        let end = Position {
            line: self.line - 1,
            column: 1 + self.indent * 4 + code.lines().last().unwrap().encode_utf16().count(),
        };
        self.output.mappings.push(Mapping {
            python: Span::of(self.source, range),
            rust: Span { start, end },
            title: title.into(),
            explanation,
            event,
        });
    }
}
fn truth(t: Type, x: &str) -> String {
    match t {
        Type::Int => format!("({x} != 0)"),
        Type::Float => format!("({x} != 0.0)"),
        _ => format!("!({x}).is_empty()"),
    }
}
fn chain(items: &[(Type, Expr)], ops: &[&str], p: &Program) -> String {
    let pair = |i: usize, x: String, y: String| {
        let op = ops[i];
        match (items[i].0,items[i+1].0){
            (Type::Int,Type::Float)=>format!("py_cmp({x}, {y}) {op} std::cmp::Ordering::Equal"),
            (Type::Float,Type::Int)=>format!("({{ let __ox_float = {x}; py_cmp({y}, __ox_float).reverse() }}) {op} std::cmp::Ordering::Equal"),
            _=>format!("{x} {op} {y}"),
        }
    };
    if ops.len() == 1 {
        return format!(
            "({})",
            pair(0, render(&items[0].1, p), render(&items[1].1, p))
        );
    }
    let mut out = format!("{{ let __ox_0 = &{}; ", render(&items[0].1, p));
    for i in 0..ops.len() {
        let j = i + 1;
        if i > 0 {
            out.push_str(" && { ")
        }
        out.push_str(&format!(
            "let __ox_{j} = &{}; {}",
            render(&items[j].1, p),
            pair(i, format!("*__ox_{i}"), format!("*__ox_{j}"))
        ));
    }
    out.push_str(&" }".repeat(ops.len()));
    out
}
fn render(e: &Expr, p: &Program) -> String {
    match e {
        Expr::Set(xs) => {
            let items = xs.iter().map(|x| render(x, p)).collect::<Vec<_>>().join(", ");
            format!("std::collections::BTreeSet::<i64>::from([{items}])")
        }
        Expr::SetFrom(x) => format!("({}).iter().copied().collect::<std::collections::BTreeSet<i64>>()", render(x, p)),
        Expr::SetOp(a, op, b) => {
            let method = match op { '&' => "intersection", '|' => "union", '^' => "symmetric_difference", _ => "difference" };
            format!("({}).{method}(&({})).copied().collect::<std::collections::BTreeSet<i64>>()", render(a, p), render(b, p))
        }
        Expr::Builtin(op, args) => {
            let values = args.iter().map(|x| render(x, p)).collect::<Vec<_>>();
            let first = &values[0];
            match op {
                Builtin::AbsInt => format!("({first}).abs()"),
                Builtin::AbsFloat => format!("({first} as f64).abs()"),
                Builtin::Min | Builtin::Max | Builtin::MinFloat | Builtin::MaxFloat => {
                    let method = if matches!(op, Builtin::Min | Builtin::MinFloat) { "min" } else { "max" };
                    let mut result = if matches!(op, Builtin::MinFloat | Builtin::MaxFloat) {
                        format!("({first} as f64)")
                    } else { first.clone() };
                    for value in &values[1..] {
                        result = format!("({result}).{method}({value})");
                    }
                    result
                }
                Builtin::MinList | Builtin::MaxList => format!(
                    "*({first}).iter().{}().expect(\"empty sequence\")",
                    if matches!(op, Builtin::MinList) { "min" } else { "max" }
                ),
                Builtin::Sorted => format!("{{ let mut __ox_values = ({first}).to_vec(); __ox_values.sort(); __ox_values }}"),
                Builtin::SortedSet => format!("({first}).iter().copied().collect::<Vec<_>>()"),
                Builtin::Reversed => format!("({first}).iter().rev().copied().collect::<Vec<_>>()"),
                Builtin::All => format!("({first}).iter().all(|&x| x != 0)"),
                Builtin::Any => format!("({first}).iter().any(|&x| x != 0)"),
            }
        }
        Expr::Input(prompt) => format!("&py_input({prompt:?})"),
        Expr::ParseInt(x) => format!(
            "({}).trim().parse::<i64>().expect(\"Enter an integer\")",
            render(x, p)
        ),
        Expr::Number(n) => format!("{n}i64"),
        Expr::Float(n) => format!("{n:?}"),
        Expr::Bool(b) => b.to_string(),
        Expr::ToFloat(x) => format!("({} as f64)", render(x, p)),
        Expr::Mixed(items) => format!(
            "vec![{}]",
            items
                .iter()
                .map(|(ty, val)| { wrap(*ty, val, p) })
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Expr::Slice(ty, x, bounds) => {
            let arg = |i: usize| {
                bounds[i]
                    .as_ref()
                    .map(|v| format!("Some({})", render(v, p)))
                    .unwrap_or_else(|| "None".into())
            };
            let step = bounds[2]
                .as_ref()
                .map(|v| render(v, p))
                .unwrap_or_else(|| "1".into());
            let mut base = render(x, p);
            if *ty == Type::Text {
                base = format!("({base}).chars().collect::<Vec<_>>()")
            }
            let call = format!("py_slice(&{base}, {}, {}, {step})", arg(0), arg(1));
            if *ty == Type::Text {
                format!("&{call}.into_iter().collect::<String>()")
            } else {
                call
            }
        }
        Expr::CharAt(s, i) => format!(
            "&py_index(&({}).chars().collect::<Vec<_>>(), {}).to_string()",
            render(s, p),
            render(i, p)
        ),
        Expr::Index(xs, i) => format!("py_index(&{}, {})", render(xs, p), render(i, p)),
        Expr::Contains(ty,x,y)=>{
            let needle=render(x,p);
            let haystack=render(y,p);
            let call=match ty {
                Type::List|Type::Set|Type::FrozenSet=>format!("({haystack}).contains(&__ox_needle)"),
                Type::Text=>format!("({haystack}).contains(__ox_needle as &str)"),
                _=>format!("({haystack}).contains_key(__ox_needle as &str)"),
            };
            format!("{{ let __ox_needle = {needle}; {call} }}")
        }
        Expr::Chain(items, ops) => chain(items, ops, p),
        Expr::AsInt(x) => format!("i64::from({})", render(x, p)),
        Expr::Truth(t, x) => truth(*t, &render(x, p)),
        Expr::Choice(t, xs, and) => {
            let mut values = xs.iter().rev();
            let mut result = render(values.next().unwrap(), p);
            for x in values {
                let test = truth(*t, "__ox_value");
                let op = if *and { "" } else { "!" };
                result=format!("{{ let __ox_value = {}; if {op}({test}) {{ {result} }} else {{ __ox_value }} }}",render(x,p));
            }
            result
        }
        Expr::Floor(a, b) => format!("py_floor({}, {})", render(a, p), render(b, p)),
        Expr::Pow(a, b) => format!(
            "({}).pow(u32::try_from({}).expect(\"nonnegative exponent\"))",
            render(a, p),
            render(b, p)
        ),
        Expr::Repeat(a, b, first) => {
            let (a, b) = (render(a, p), render(b, p));
            let names = if *first {
                "__ox_n, __ox_s"
            } else {
                "__ox_s, __ox_n"
            };
            format!("&{{ let ({names}) = ({a}, {b}); __ox_s.repeat(usize::try_from(__ox_n.max(0)).expect(\"repeat count\")) }}")
        }
        Expr::Concat(a, b) => format!(
            "[&({})[..], &({})[..]].concat()",
            render(a, p),
            render(b, p)
        ),
        Expr::Logic(parts, and) => format!(
            "({})",
            parts
                .iter()
                .map(|x| render(x, p))
                .collect::<Vec<_>>()
                .join(if *and { " && " } else { " || " })
        ),
        Expr::Not(x) => format!("!({})", render(x, p)),
        Expr::Select(c, a, b) => format!(
            "(if {} {{ {} }} else {{ {} }})",
            expression(c, p),
            render(a, p),
            render(b, p)
        ),
        Expr::Mod(a, b) => format!("py_mod({}, {})", render(a, p), render(b, p)),
        Expr::Format(parts, spaced) => {
            if parts.is_empty() {
                return "\"\"".into();
            }
            let mut fmt = Vec::new();
            let mut args = Vec::new();
            for (ty, x) in parts {
                fmt.push(
                    if matches!(ty, Type::List | Type::Mixed | Type::Dict | Type::Float) {
                        "{:?}"
                    } else {
                        "{}"
                    },
                );
                let arg = display(*ty, x, p);
                args.push(if *ty == Type::Bool {
                    format!("if {arg} {{ \"True\" }} else {{ \"False\" }}")
                } else {
                    arg
                });
            }
            format!(
                "&format!({:?}, {})",
                fmt.join(if *spaced { " " } else { "" }),
                args.join(", ")
            )
        }
        Expr::Name(s) => s.clone(),
        Expr::Text(s) => format!("{s:?}"),
        Expr::List(xs) if xs.is_empty() => "Vec::<i64>::new()".into(),
        Expr::List(xs) => format!(
            "vec![{}]",
            xs.iter()
                .map(|v| match v {
                    Expr::Number(n) => n.to_string(),
                    _ => render(v, p),
                })
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Expr::Sum(x) => format!("{}.iter().sum::<i64>()", render(x, p)),
        Expr::Len(x) => format!("({}.len() as i64)", render(x, p)),
        Expr::Math(a,'/',b) if !matches!(&**b,Expr::Float(_)) && !matches!(&**b,Expr::ToFloat(x) if matches!(**x,Expr::Number(_)))=>format!("({} / {{ let __ox_divisor = {}; assert!(__ox_divisor != 0.0, \"division by zero\"); __ox_divisor }})",render(a,p),render(b,p)),
        Expr::Math(a, op, b) => format!("({} {op} {})", render(a, p), render(b, p)),
        Expr::StrLen(x) => format!("({}).chars().count() as i64", render(x, p)),
        Expr::Map(entries) => {
            let pairs = entries
                .iter()
                .map(|(key, ty, value)| {
                    let x = render(value, p);
                    let x = if *ty == Type::Text {
                        format!("({x}) as &str")
                    } else {
                        x
                    };
                    format!("({key:?}, {x})")
                })
                .collect::<Vec<_>>();
            format!("std::collections::HashMap::from([{}])", pairs.join(", "))
        }
        Expr::MapRead(base, key) => format!("{}[{}]", render(base, p), render(key, p)),
        Expr::Dict(entries) => {
            let items = entries
                .iter()
                .map(|(k, t, x)| format!("({k:?}, {})", wrap(*t, x, p)))
                .collect::<Vec<_>>();
            format!("PyDict::new(vec![{}])", items.join(", "))
        }
        Expr::Lookup(base, key) => format!("{}.get({})", render(base, p), render(key, p)),
        Expr::Comprehension(id, iter, filter, item) => {
            let base = match iter.as_ref() {
                Iter::Range(start, end) => format!("({}..{})", render(start, p), render(end, p)),
                Iter::Step(a, b, c) => format!(
                    "py_range({}, {}, {})",
                    render(a, p),
                    render(b, p),
                    render(c, p)
                ),
                Iter::Values(xs) => format!("{}.iter().copied()", render(xs, p)),
            };
            let guard = filter
                .as_ref()
                .map(|c| format!(".filter(|&{id}| {})", expression(c, p)))
                .unwrap_or_default();
            format!(
                "{base}{guard}.map(|{id}| {}).collect::<Vec<i64>>()",
                expression(item, p)
            )
        }
        Expr::Invoke(_, name, args) => format!(
            "{name}({})",
            args.iter()
                .map(|a| expression(a, p))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Expr::OrderedCall(i, args) => {
            let f = &p.functions[*i];
            let mut statements = String::new();
            for (index, value) in args {
                statements.push_str(&format!("let __ox_arg_{index} = {}; ", render(value, p)));
            }
            let names = (0..args.len()).map(|i| format!("__ox_arg_{i}")).collect::<Vec<_>>().join(", ");
            let call = format!("{{ {statements}{}({names}) }}", f.name);
            if f.result == Type::Text { format!("&{call}") } else { call }
        }
        Expr::Call(i, args) => {
            let f = &p.functions[*i];
            let values = args
                .iter()
                .zip(&f.params)
                .map(|(arg, (_, ty))| {
                    let prefix = if *ty != Type::List {
                        ""
                    } else if f.append.is_some() {
                        "&mut "
                    } else {
                        "&"
                    };
                    format!("{prefix}{}", render(arg, p))
                })
                .collect::<Vec<_>>()
                .join(", ");
            let call = format!("{}({values})", f.name);
            if f.result == Type::Text {
                format!("&{call}")
            } else {
                call
            }
        }
    }
}
// Literal keys are fixed. Read them in first-insertion order, even after duplicate writes.
fn display(ty: Type, e: &Expr, p: &Program) -> String {
    let Type::Map(index) = ty else {
        return expression(e, p);
    };
    let (value, keys) = &p.maps[index];
    let mut parts = Vec::new();
    let mut fields = Vec::new();
    for key in keys {
        let item = format!("__ox_map[{key:?}]");
        fields.push(format!("{:?}", key.escape_debug().to_string()));
        fields.push(match value {
            Type::Bool => format!("if {item} {{ \"True\" }} else {{ \"False\" }}"),
            Type::Text => format!("{item}.escape_debug()"),
            _ => item,
        });
        parts.push(match value {
            Type::Float => "'{}': {:?}",
            Type::Text => "'{}': '{}'",
            _ => "'{}': {}",
        });
    }
    format!(
        "{{ let __ox_map = &{}; format!(\"{{{{{}}}}}\", {}) }}",
        render(e, p),
        parts.join(", "),
        fields.join(", ")
    )
}

fn wrap(ty: Type, x: &Expr, p: &Program) -> String {
    let tag = match ty {
        Type::Int => "Int",
        Type::Text => "Text",
        Type::Float => "Float",
        Type::Bool => "Bool",
        _ => unreachable!(),
    };
    format!("PyValue::{tag}({})", render(x, p))
}
fn rust_type(ty: Type) -> &'static str {
    match ty {
        Type::Int => "i64",
        Type::Float => "f64",
        Type::Bool => "bool",
        Type::Text => "&str",
        Type::List => "&[i64]",
        _ => unreachable!(),
    }
}
fn expression(e: &Expr, p: &Program) -> String {
    let code = render(e, p);
    if matches!(e,Expr::Chain(_,ops) if ops.len()==1)
        || matches!(
            e,
            Expr::Math(..) | Expr::Len(_) | Expr::Logic(..) | Expr::Select(..)
        )
    {
        code[1..code.len() - 1].to_string()
    } else {
        code
    }
}
pub fn generate(source: &str, p: &Program) -> Translation {
    let mut w = Writer {
        source,
        output: Translation::default(),
        line: 1,
        indent: 0,
        loop_flag: None,
    };
    for f in &p.functions {
        let params = f
            .params
            .iter()
            .map(|(n, t)| {
                format!(
                    "{}{n}: {}",
                    if f.locals.mutable.contains(n) {
                        "mut "
                    } else {
                        ""
                    },
                    if f.append.is_some() {
                        "&mut Vec<i64>"
                    } else {
                        rust_type(*t)
                    }
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        let result = if f.result == Type::Text {
            "String"
        } else {
            rust_type(f.result)
        };
        let (reason, event) = if f.append.is_some() {
            ("Appending may grow the vector. Rust gives the function temporary exclusive access.","mutable-borrowing")
        } else if f.params.iter().any(|(_, t)| *t == Type::List) {
            ("A slice holds a pointer and length. It lets the function read elements without taking ownership.","immutable-borrowing")
        } else {
            ("Rust makes parameter and return types explicit. Unannotated parameters default to i64.","teaching")
        };
        w.mapped(
            f.header,
            format!("fn {}({params}) -> {result} {{", f.name),
            "Function signature",
            reason.into(),
            event,
        );
        if let Some((r, n)) = f.append {
            w.mapped(
                r,
                format!("    {}.push({n});", f.params[0].0),
                "Grow a vector",
                "push adds one element through the exclusive reference.".into(),
                event,
            )
        }
        statements(&mut w, &f.locals, &f.locals.actions);
        if let Some((range, test, value)) = &f.guard {
            w.mapped(*range,format!("    if {} {{\n        return {};\n    }}",expression(test,&f.locals),expression(value,&f.locals)),"Returning early","return exits the function immediately. For recursion, this branch can stop the chain of calls.".into(),"teaching");
        }
        let mut body = expression(&f.body, &f.locals);
        if f.result == Type::Text {
            body = format!("({body}).to_string()");
        }
        if matches!(f.body, Expr::Sum(_)) {
            body = body.replace(".sum::<i64>()", ".sum()")
        }
        w.mapped(f.tail,format!("    {body}"),"Return a value",if matches!(f.body,Expr::Sum(_)){"iter() visits the elements by reference. sum() adds them. Without a semicolon, this last expression is the return value."}else{"Rust returns the final expression when it has no trailing semicolon."}.into(),"teaching");
        w.raw("}");
        w.raw("");
    }
    w.raw("fn main() {");
    statements(&mut w, p, &p.actions);
    w.raw("}");
    if p.reads_input {
        w.output.rust.push_str(include_str!("emit/input.txt"));
    }
    if p.mixed {
        w.output.rust.push_str(include_str!("emit/mixed.txt"));
    }
    if p.dict {
        w.output.rust.push_str(include_str!("emit/dict.txt"));
    }
    if p.store {
        w.output.rust.push_str(include_str!("emit/store.txt"));
    }
    if p.slice {
        w.output.rust.push_str(include_str!("emit/slice.txt"));
    }
    if p.index {
        w.output.rust.push_str(include_str!("emit/index.txt"));
    }
    if p.stepped {
        w.output.rust.push_str(include_str!("emit/range.txt"));
    }
    if p.floor {
        w.output.rust.push_str(include_str!("emit/floor.txt"));
    }
    if p.compare_numeric {
        w.output.rust.push_str(include_str!("emit/compare.txt"));
    }
    if p.modulo {
        w.output.rust.push_str(include_str!("emit/modulo.txt"));
    }
    w.output
}
fn can_break(block: &Block) -> bool {
    block.iter().any(|(_, action)| match action {
        Action::Break => true,
        Action::If(_, yes, no) => can_break(yes) || can_break(no),
        Action::Match(_, arms) => arms.iter().any(|arm| can_break(&arm.body)),
        Action::For(_, _, _, otherwise, _) | Action::While(_, _, otherwise) => can_break(otherwise),
        _ => false,
    })
}
fn loop_start(w: &Writer, body: &Block, otherwise: &Block) -> String {
    if otherwise.is_empty() || !can_break(body) {
        String::new()
    } else {
        format!("    let mut __ox_complete_{} = true;\n", w.indent)
    }
}
fn loop_body(w: &mut Writer, p: &Program, body: &Block, otherwise: &Block) {
    let outer = w.loop_flag;
    let guarded = !otherwise.is_empty() && can_break(body);
    w.loop_flag = guarded.then_some(w.indent);
    nested(w, p, body);
    w.loop_flag = outer;
    w.raw("    }");
    if !otherwise.is_empty() {
        if guarded {
            w.raw(&format!("    if __ox_complete_{} {{", w.indent));
        } else {
            w.raw("    {");
        }
        nested(w, p, otherwise);
        w.raw("    }");
    }
}
fn nested(w: &mut Writer, p: &Program, body: &Block) {
    w.indent += 1;
    statements(w, p, body);
    w.indent -= 1;
}
fn statements(w: &mut Writer, p: &Program, block: &Block) {
    let source = w.source;
    for (i, (range, action)) in block.iter().enumerate() {
        if w.indent == 0
            && i > 0
            && !matches!(
                block[i - 1].1,
                Action::If(..) | Action::For(..) | Action::While(..)
            )
            && Span::of(source, *range).start.line > Span::of(source, block[i - 1].0).end.line + 1
        {
            w.raw("")
        }
        match action {
            Action::Match(subject, arms) => {
                w.mapped(*range, format!("    {{ let __ox_match = {};",
                    expression(subject, p)), "Match a value",
                    "Evaluate the subject once, then test cases in order.".into(), "teaching");
                w.indent += 1;
                for (i, arm) in arms.iter().enumerate() {
                    let test = arm.patterns.as_ref().map(|values| values.iter()
                        .map(|v| format!("__ox_match == {}", render(v, p)))
                        .collect::<Vec<_>>().join(" || ")).unwrap_or_else(|| "true".into());
                    let test = if let Some(guard) = &arm.guard {
                        format!("({test}) && {}", expression(guard, p))
                    } else { test };
                    w.mapped(arm.range, format!("    {}if {test} {{", if i == 0 { "" } else { "else " }),
                        "Match a case", "The first matching case runs. A guard must also be true.".into(), "teaching");
                    nested(w, p, &arm.body);
                    w.raw("    }");
                }
                w.indent -= 1;
                w.raw("    }");
            }
            Action::Unpack(ids,values,declare)=>{
                let left=ids.iter().map(|n|if *declare&&p.mutable.contains(n){format!("mut {n}")}else{n.to_string()}).collect::<Vec<_>>().join(", ");
                let right=values.iter().map(|x|expression(x,p)).collect::<Vec<_>>().join(", ");
                let prefix=if *declare{"let "}else{""};
                w.mapped(*range,format!("    {prefix}({left}) = ({right});"),"Destructuring a tuple","Rust evaluates the right side before updating the names. Swapping two numbers needs no extra variable.".into(),"teaching")
            }
            Action::Set(id, x) => w.mapped(
                *range,
                format!("    {id} = {};", expression(x, p)),
                "Updating a value",
                format!("{id} is declared with let mut so later assignments can change it."),
                "teaching",
            ),
            Action::Break | Action::Continue => {
                let op = if matches!(action, Action::Break) {
                    if let Some(i)=w.loop_flag {w.raw(&format!("    __ox_complete_{i} = false;"));}
                    "break"
                } else {
                    "continue"
                };
                w.mapped(
                    *range,
                    format!("    {op};"),
                    "Loop control",
                    if op == "break" {
                        "Exit the innermost loop."
                    } else {
                        "Skip to the next iteration."
                    }
                    .into(),
                    "teaching",
                )
            }
            Action::For(id, iter, body,otherwise,target) => {
                let reuse=matches!(target,LoopTarget::Existing) || (matches!(target,LoopTarget::Initialized(_)) && (p.outside_loop.contains(id)||p.mutable.contains(id)));
                let init=match target {
                    LoopTarget::Initialized(n) if reuse=>format!("    let mut {id}: i64 = {n};\n"),
                    _=>String::new()
                };
                let (sequence,why)=match iter.as_ref(){
                    Iter::Step(a,b,c)=>(format!("py_range({}, {}, {})",render(a,p),render(b,p),render(c,p)),"The sign of the step selects the direction. The stop value stays outside the range."),
                    Iter::Range(start,end)=>(format!("{}..{}",render(start,p),render(end,p)),"A Rust range includes the start and stops before the end. Iterating up to the length gives indices, starting at zero."),
                    Iter::Values(xs)=>(format!("{}.iter().copied()",render(xs,p)),"Iterate over the elements without consuming the vector. Each scalar value is copied.")
                };
                w.mapped(
                    *range,
                    format!("{init}{}    for {} in {sequence} {{",loop_start(w,body,otherwise),if reuse{"__ox_item"}else{id}),
                    "Iterating in Rust",
                    why.into(),
                    "teaching",
                );
                if reuse {w.raw(&format!("        {id} = __ox_item;"));}
                loop_body(w,p,body,otherwise);
            }
            Action::While(c, body,otherwise) => {
                w.mapped(
                    *range,
                    format!("{}    while {} {{", loop_start(w,body,otherwise),expression(c, p)),
                    "Repeating a block",
                    "The condition is tested before every iteration.".into(),
                    "teaching",
                );
                loop_body(w,p,body,otherwise);
            }
            Action::If(c, yes, no) => {
                w.mapped(
                    *range,
                    format!("    if {} {{", expression(c, p)),
                    "Branching",
                    "Rust requires a boolean condition. Braces delimit each branch.".into(),
                    "teaching",
                );
                nested(w, p, yes);
                if !no.is_empty() {
                    w.raw("    } else {");
                    nested(w, p, no)
                }
                w.raw("    }");
            }
            Action::Bind(id, ty, e) => {
                let mutable = if p.mutable.contains(id) { "mut " } else { "" };
                let hint=match (ty,e) {
                    (Type::Int,Expr::Number(_))=>": i64",
                    (Type::Text,_)=>": &str",
                    (Type::Bool,_)=>": bool",
                    (Type::Float,_)=>": f64",
                    (Type::List,Expr::List(_)) if !p.actions.iter().any(|(_,a)|matches!(a,Action::Bind(_,_,Expr::Call(_,x)) if matches!(x.first(),Some(Expr::Name(n)) if n==id)))=>": Vec<i64>",
                    _=>""
                };
                let value = if let Expr::Number(n) = e {
                    n.to_string()
                } else {
                    expression(e, p)
                };
                let code = format!("    let {mutable}{id}{hint} = {value};");
                let (title,why,event)=match e{
                    Expr::Number(_)=>("A signed integer",format!("{id} uses i64, a signed 64-bit integer. Python integers can grow beyond this range."),"teaching"),
                    Expr::Bool(_)=>("A boolean",format!("Rust uses lowercase true and false. {id} has type bool."),"teaching"),
                    _ if *ty==Type::Float=>("Floating-point numbers",format!("Rust represents {id} as f64, a 64-bit floating-point number. Mixed arithmetic converts integers to f64 first."),"teaching"),
                    Expr::Slice(..)|Expr::CharAt(..)=>("Indexing and slicing","Python counts Unicode code points in text. Rust chars() visits those values. Negative bounds count from the end, and a negative step walks backwards.".into(),"teaching"),
                    Expr::Map(_)=>("A typed hash map","Each key is a string and every value has the same Rust type. Indexing reads the value directly. When printing the map, Oxidise uses the original key order.".into(),"teaching"),
                    Expr::Dict(_)=>("Dictionary keys","This ordered collection keeps string keys and typed values together.".into(),"teaching"),
                    Expr::Comprehension(..)=>("Building a vector","The iterator filters and transforms each element. collect builds a new vector.".into(),"memory-allocation"),
                    Expr::Mixed(_)=>("A list with several types","Rust vectors store one type. The PyValue enum wraps each string, number or boolean so they can share a vector.".into(),"memory-allocation"),
                    Expr::Format(..)=>("Formatting text","format! builds text by filling the placeholders from left to right.".into(),"teaching"),
                    Expr::List(_)=>("Owning a vector",format!("vec! creates a growable vector. {id} owns it and will release its buffer when it leaves scope."),"memory-allocation"),
                    Expr::Name(old) if *ty==Type::List=>("Moving ownership",format!("{id} becomes the owner of the same buffer. {old} can no longer be used in Rust. Oxidise redirects later Python reads and writes to {id}."),"ownership-transfer"),
                    Expr::Call(index,arg) if matches!(p.functions[*index].params.as_slice(),[(_,Type::List)])=>{
                        let f=&p.functions[*index];let owner=render(&arg[0],p);
                        if f.append.is_some(){("Mutable borrowing",format!("{} needs exclusive access to grow {owner}. The &mut borrow ends after the call, so the caller can use the updated vector.",f.name),"mutable-borrowing")}
                        else{("Borrowing a slice",format!("{} only reads the values, so it can borrow a slice with &{owner}. The caller keeps the vector and can print it afterwards.",f.name),"immutable-borrowing")}
                    }
                    _=>("Binding a value",format!("let gives the result a name. Rust infers the type of {id} from the expression."),"teaching")
                };
                w.mapped(*range, code, title, why, event)
            }
            Action::Print(ty, e) => {
                let (fmt, why) = if matches!(ty, Type::List | Type::Mixed | Type::Dict) {
                    ("{:?}","Debug formatting shows the whole vector. Printing borrows it, leaving its owner free to use it again.")
                } else if *ty == Type::Float {
                    (
                        "{:?}",
                        "Debug formatting keeps the decimal point for whole-valued floats.",
                    )
                } else {
                    ("{}","The {} placeholder displays the value. println! adds a newline just like print.")
                };
                let value = if *ty == Type::Bool {
                    format!("if {} {{ \"True\" }} else {{ \"False\" }}", expression(e, p))
                } else {
                    display(*ty,e, p)
                };
                w.mapped(
                    *range,
                    format!("    println!(\"{fmt}\", {value});"),
                    "Printing in Rust",
                    why.into(),
                    "teaching",
                )
            }
            Action::Store(id,value,index)=>w.mapped(*range,format!("    py_store({}, {}, &mut {id});",render(value,p),render(index,p)),"Updating an element",format!("Python evaluates the value before the index. Rust then borrows {id} exclusively to update the same buffer."),"mutable-borrowing"),
            Action::Append(id, e) => w.mapped(
                *range,
                format!("    {id}.push({});", render(e, p)),
                "Appending an item",
                format!("{id} needs let mut because push changes the vector."),
                "mutable-borrowing",
            ),
        }
    }
}
