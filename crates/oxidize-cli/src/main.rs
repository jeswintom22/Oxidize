use std::{env, fs, path::PathBuf, process::ExitCode};

const USAGE: &str = "Usage: oxidize main.py [--output main.rs] [--explain] [--json]";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
fn run() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let (mut file, mut output, mut explain, mut json) = (None, None, false, false);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                println!("{USAGE}");
                return Ok(());
            }
            "--output" | "-o" => output = Some(PathBuf::from(args.next().ok_or(USAGE)?)),
            "--explain" => explain = true,
            "--json" => json = true,
            s if !s.starts_with('-') && file.is_none() => file = Some(PathBuf::from(s)),
            _ => return Err(USAGE.into()),
        }
    }
    let file = file.ok_or(USAGE)?;
    let text = fs::read_to_string(&file).map_err(|e| e.to_string())?;
    let result = oxidize_core::translate(&text);
    if json {
        println!("{}", serde_json::to_string_pretty(&result).unwrap())
    }
    if let Some(d) = result.diagnostics.first() {
        return Err(format!(
            "{}:{}:{}: [{}] {}",
            file.display(),
            d.span.start.line,
            d.span.start.column,
            d.code,
            d.message
        ));
    }
    if let Some(dest) = output {
        if dest.exists() && file.canonicalize().ok() == dest.canonicalize().ok() {
            return Err("Choose a different output path.".into());
        }
        fs::write(dest, &result.rust).map_err(|e| e.to_string())?;
    } else if !json {
        print!("{}", result.rust)
    }
    if explain {
        for m in result.mappings {
            eprintln!(
                "Python {} → Rust {} | {}: {}",
                m.python.start.line, m.rust.start.line, m.title, m.explanation
            )
        }
    }
    Ok(())
}
