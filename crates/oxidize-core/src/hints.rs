//! Only suggest a single insertion when the repaired document parses.
use crate::{Diagnostic, Hint, Position, Span};
use rustpython_parser::{ast, lexer, Mode, Parse, Tok};

pub fn syntax(source: &str, offset: usize, message: &str) -> Diagnostic {
    let fallback = Diagnostic::at(source, offset, "syntax", message);
    let mut first = None;
    let mut last: Option<rustpython_parser::text_size::TextRange> = None;
    let mut expected = Vec::new();
    for token in lexer::lex(source, Mode::Module) {
        let Ok((tok, range)) = token else { break };
        match tok {
            Tok::Indent | Tok::Dedent => continue,
            Tok::Newline | Tok::EndOfFile => {
                if let (Some(kind), Some(tail)) = (first.take(), last.take()) {
                    let pos: usize = usize::from(tail.end());
                    if pos.abs_diff(offset) < 1024 && !source[..pos].ends_with(':') {
                        let what = match kind {
                            Tok::For | Tok::While => Some(("Your loop needs a colon", "loop")),
                            Tok::If | Tok::Elif | Tok::Else => {
                                Some(("This condition needs a colon", "conditional"))
                            }
                            Tok::Def => Some(("Your function needs a colon", "function")),
                            _ => None,
                        };
                        if let Some((title, block)) = what {
                            let word = &source[usize::from(tail.start())..pos];
                            let reason=format!("Add a colon after {word} to tell Python where the {block} body begins.");
                            if let Some(d) =
                                insert(source, tail, pos, ":", "Missing colon", title, reason)
                            {
                                return d;
                            }
                        }
                    }
                }
                continue;
            }
            Tok::Lpar => expected.push((")", range)),
            Tok::Lsqb => expected.push(("]", range)),
            Tok::Lbrace => expected.push(("}", range)),
            Tok::Rpar | Tok::Rsqb | Tok::Rbrace => {
                expected.pop();
            }
            _ => {}
        }
        if first.is_none() {
            first = Some(tok)
        }
        last = Some(range);
    }
    if let ([(close, open)], Some(tail)) = (expected.as_slice(), last) {
        let position = usize::from(tail.end());
        let (label, title) = match *close {
            ")" => ("Missing )", "Close the parenthesis"),
            "]" => ("Missing ]", "Close the square bracket"),
            _ => ("Missing }", "Close the brace"),
        };
        let why = format!(
            "Add {close} at the end of the expression to match the opening symbol on line {}.",
            Position::at(source, open.start().into()).line
        );
        if let Some(d) = insert(source, *open, position, close, label, title, why) {
            return d;
        }
    }
    fallback
}
fn insert(
    source: &str,
    token: rustpython_parser::text_size::TextRange,
    index: usize,
    text: &str,
    label: &'static str,
    title: &'static str,
    message: String,
) -> Option<Diagnostic> {
    let mut candidate = source.to_string();
    candidate.insert_str(index, text);
    ast::Suite::parse(&candidate, "main.py").ok()?;
    Some(Diagnostic {
        severity: crate::model::Severity::Error,
        code: "OX001",
        kind: "syntax",
        span: Span::of(source, token),
        message,
        hint: Some(Box::new(Hint {
            label,
            title,
            insert: text.into(),
            at: Position::at(source, index),
        })),
    })
}
