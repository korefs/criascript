use cria_compiler::Session;
use std::path::PathBuf;

fn main() {
    tracing_subscriber::fmt::init();

    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: criac <source.cria>");
        std::process::exit(1);
    }

    let path = PathBuf::from(&args[1]);
    let source = std::fs::read_to_string(&path).unwrap_or_else(|e| {
        eprintln!("Error reading '{}': {e}", path.display());
        std::process::exit(1);
    });

    let mut session = Session::new(path.clone(), source);
    match session.compile() {
        Ok(output) => {
            tracing::info!("Compiled successfully: {} bytes", output.len());
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}
