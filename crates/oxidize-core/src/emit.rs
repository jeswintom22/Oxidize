use crate::model::*;
use rustpython_parser::text_size::TextRange;

struct Writer<'a> {
    source: &'a str,
    output: Translation,
    line: usize,
    indent: usize,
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
fn render(e: &Expr, p: &Program) -> String {
    match e {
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
        Expr::Index(xs, i) => format!("py_index(&{}, {})", render(xs, p), render(i, p)),
        Expr::Compare(a, op, b) => format!("({} {op} {})", render(a, p), render(b, p)),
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
                let arg = expression(x, p);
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
        Expr::Math(a, op, b) => format!("({} {op} {})", render(a, p), render(b, p)),
        Expr::StrLen(x) => format!("({}).chars().count() as i64", render(x, p)),
        Expr::Dict(entries) => {
            let items = entries
                .iter()
                .map(|(k, t, x)| format!("({k:?}, {})", wrap(*t, x, p)))
                .collect::<Vec<_>>();
            format!("PyDict(vec![{}])", items.join(", "))
        }
        Expr::Lookup(base, key) => format!("{}.get({})", render(base, p), render(key, p)),
        Expr::Comprehension(id, iter, filter, item) => {
            let base = match iter.as_ref() {
                Iter::Range(start, end) => format!("({}..{})", render(start, p), render(end, p)),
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
    if matches!(
        e,
        Expr::Math(..) | Expr::Len(_) | Expr::Compare(..) | Expr::Logic(..) | Expr::Select(..)
    ) {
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
        let mut body = expression(&f.body, p);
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
    if p.index {
        w.output.rust.push_str(include_str!("emit/index.txt"));
    }
    if p.modulo {
        w.output.rust.push_str(include_str!("emit/modulo.txt"));
    }
    w.output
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
            Action::Set(id, x) => w.mapped(
                *range,
                format!("    {id} = {};", expression(x, p)),
                "Updating a value",
                format!("{id} is declared with let mut so later assignments can change it."),
                "teaching",
            ),
            Action::Break | Action::Continue => {
                let op = if matches!(action, Action::Break) {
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
            Action::For(id, iter, body) => {
                let (sequence,why)=match iter{
                    Iter::Range(start,end)=>(format!("{}..{}",render(start,p),render(end,p)),"A Rust range includes the start and stops before the end. Iterating up to the length gives indices, starting at zero."),
                    Iter::Values(xs)=>(format!("{}.iter().copied()",render(xs,p)),"Iterate over the elements without consuming the vector. Each scalar value is copied.")
                };
                w.mapped(
                    *range,
                    format!("    for {id} in {sequence} {{"),
                    "Iterating in Rust",
                    why.into(),
                    "teaching",
                );
                nested(w, p, body);
                w.raw("    }");
            }
            Action::While(c, body) => {
                w.mapped(
                    *range,
                    format!("    while {} {{", expression(c, p)),
                    "Repeating a block",
                    "The condition is tested before every iteration.".into(),
                    "teaching",
                );
                nested(w, p, body);
                w.raw("    }");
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
                    Expr::Dict(_)=>("Dictionary keys","This ordered collection keeps string keys and typed values together.".into(),"teaching"),
                    Expr::Comprehension(..)=>("Building a vector","The iterator filters and transforms each element. collect builds a new vector.".into(),"memory-allocation"),
                    Expr::Mixed(_)=>("A list with several types","Rust vectors store one type. The PyValue enum wraps each string, number or boolean so they can share a vector.".into(),"memory-allocation"),
                    Expr::Format(..)=>("Formatting text","format! builds text by filling the placeholders from left to right.".into(),"teaching"),
                    Expr::List(_)=>("Owning a vector",format!("vec! creates a growable vector. {id} owns it and will release its buffer when it leaves scope."),"memory-allocation"),
                    Expr::Name(old) if *ty==Type::List=>("Moving ownership",format!("{id} becomes the owner of the same buffer. {old} can no longer be used in Rust."),"ownership-transfer"),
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
                    format!("if {} {{ \"True\" }} else {{ \"False\" }}", render(e, p))
                } else {
                    render(e, p)
                };
                w.mapped(
                    *range,
                    format!("    println!(\"{fmt}\", {value});"),
                    "Printing in Rust",
                    why.into(),
                    "teaching",
                )
            }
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
