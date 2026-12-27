//! A deliberately small, checked Python subset. No user code is executed.
mod analysis;
mod emit;
mod hints;
mod model;
mod predict;

pub use model::{Diagnostic, Hint, Mapping, Memory, Position, Span, Translation};
use rustpython_parser::{ast, Parse};

pub fn translate(source: &str) -> Translation {
    match convert(source) {
        Ok(output) => output,
        Err(error) => Translation {
            diagnostics: vec![error],
            ..Translation::default()
        },
    }
}

fn convert(source: &str) -> Result<Translation, Diagnostic> {
    if source.len() > 32768 || source.lines().count() > 1000 {
        return Err(Diagnostic::at(
            source,
            0,
            "limit",
            "Use a smaller example (up to 32 KiB and 1,000 lines).",
        ));
    }
    // Keep very deep expressions off the worker's small Wasm stack.
    let mut depth = 0usize;
    let mut count = 0;
    for (i, c) in source.char_indices() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            '\n' if depth == 0 => count = 0,
            '+' | '-' | '*' | '/' | '.' | '%' | '&' | '|' | '^' | '~' => count += 1,
            _ => {}
        }
        if depth > 60 || count > 100 {
            return Err(Diagnostic::at(
                source,
                i,
                "limit",
                "Split this expression into smaller steps.",
            ));
        }
    }
    let suite = ast::Suite::parse(source, "main.py").map_err(|e| {
        hints::syntax(
            source,
            usize::from(e.offset),
            &format!("Python syntax error: {}", e.error),
        )
    })?;
    let program = analysis::analyze(source, &suite)?;
    let mut output = emit::generate(source, &program);
    predict::annotate(&program, &mut output);
    Ok(output)
}
