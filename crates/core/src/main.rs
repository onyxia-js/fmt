use std::{
    env,
    ffi::OsStr,
    io::{self, Read, Write},
    path::Path,
    process::ExitCode,
};

use octane_fmt_core::{Engine, EngineConfig, EngineError};

const USAGE: &str = "Usage: onyxia-fmt --stdin-filepath <path>\n\
    Read UTF-8 source from stdin and write formatted source to stdout.";

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    match arguments.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => println!("{USAGE}"),
        [flag] if flag == "--version" || flag == "-V" => {
            println!("onyxia-fmt {}", env!("CARGO_PKG_VERSION"));
        }
        [flag, path] if flag == "--stdin-filepath" && !path.is_empty() => {
            if let Err(error) = format_stdin(path) {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}

fn format_stdin(path: &OsStr) -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new(path);
    let engine = Engine::new(&EngineConfig {
        cwd: env::current_dir()?,
        ..EngineConfig::default()
    })?;

    let mut source = String::new();
    io::stdin().read_to_string(&mut source)?;
    let code = if engine.should_ignore(path) {
        source
    } else {
        engine
            .format_text(path, &source)
            .map_err(EngineError::File)?
            .code
    };
    let mut stdout = io::stdout().lock();
    stdout.write_all(code.as_bytes())?;
    stdout.flush()?;
    Ok(())
}
