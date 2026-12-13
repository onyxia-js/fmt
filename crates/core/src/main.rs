mod selection;

use std::{
    env, fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

use bpaf::{Parser, construct, long, positional, short};
use octane_fmt_core::{Engine, EngineConfig, EngineError};

#[derive(Clone)]
enum Mode {
    Write,
    Check,
    ListDifferent,
    Stdin(PathBuf),
}

struct Command {
    mode: Mode,
    config: Option<PathBuf>,
    ignore_paths: Vec<PathBuf>,
    with_node_modules: bool,
    allow_empty: bool,
    paths: Vec<PathBuf>,
}

fn command() -> Command {
    let write = long("write")
        .help("Format files in place (default)")
        .req_flag(Mode::Write);
    let check = long("check")
        .help("Check formatting without writing")
        .req_flag(Mode::Check);
    let list = long("list-different")
        .help("Print paths that would change")
        .req_flag(Mode::ListDifferent);
    let stdin = long("stdin-filepath")
        .help("Format stdin using this path")
        .argument::<PathBuf>("PATH")
        .map(Mode::Stdin);
    let mode = construct!([write, check, list, stdin]).fallback(Mode::Write);
    let config = short('c')
        .long("config")
        .help("Path to a JSON or JSONC formatter config")
        .argument("PATH")
        .optional();
    let ignore_paths = long("ignore-path")
        .help("Path to an ignore file (repeatable)")
        .argument("PATH")
        .many();
    let with_node_modules = long("with-node-modules")
        .help("Include node_modules")
        .switch();
    let allow_empty = long("no-error-on-unmatched-pattern")
        .help("Succeed when no files match")
        .switch();
    let paths = positional("PATH")
        .help("Files, directories, or quoted globs (defaults to .)")
        .many();
    construct!(Command {
        mode,
        config,
        ignore_paths,
        with_node_modules,
        allow_empty,
        paths
    })
    .guard(
        |args| !matches!(args.mode, Mode::Stdin(_)) || args.paths.is_empty(),
        "--stdin-filepath cannot be combined with positional paths",
    )
    .to_options()
    .version(env!("CARGO_PKG_VERSION"))
    .run()
}

fn main() -> ExitCode {
    match run(command()) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

fn run(command: Command) -> Result<u8, Box<dyn std::error::Error>> {
    let cwd = env::current_dir()?;
    let engine = match Engine::new(&EngineConfig {
        cwd: cwd.clone(),
        format_config_path: command.config,
        ..EngineConfig::default()
    }) {
        Ok(engine) => engine,
        Err(error) => {
            eprintln!("{error}");
            return Ok(1);
        }
    };
    let ignores = selection::read_ignores(&cwd, &command.ignore_paths)?;
    if let Mode::Stdin(path) = command.mode {
        return format_stdin(&engine, &cwd.join(path), &ignores);
    }

    let paths = selection::files(&cwd, &command.paths, ignores, command.with_node_modules)?;
    let mut count = 0;
    let mut changed = 0;
    let mut failed = false;
    if matches!(command.mode, Mode::Check) {
        println!("Checking formatting...\n");
    }
    for path in paths {
        if engine.should_ignore(&path) {
            continue;
        }
        count += 1;
        match format_file(&engine, &path, &command.mode) {
            Ok(true) => {
                changed += 1;
                println!("{}", path.strip_prefix(&cwd).unwrap_or(&path).display());
            }
            Ok(false) => {}
            Err(error) => {
                eprintln!("{}: {error}", path.display());
                failed = true;
            }
        }
    }
    if failed {
        return Ok(2);
    }
    if count == 0 {
        eprintln!("No files found matching the given paths.");
        return Ok(if command.allow_empty { 0 } else { 2 });
    }
    if matches!(command.mode, Mode::Check) {
        if changed == 0 {
            println!("All matched files use the correct format.");
        } else {
            println!("\nFormat issues found in {changed} files. Run without `--check` to fix.");
        }
    }
    Ok(u8::from(changed != 0))
}

fn format_file(
    engine: &Engine,
    path: &Path,
    mode: &Mode,
) -> Result<bool, Box<dyn std::error::Error>> {
    let source = fs::read_to_string(path)?;
    let outcome = engine
        .format_text(path, &source)
        .map_err(EngineError::File)?;
    if outcome.changed && matches!(mode, Mode::Write) {
        fs::write(path, outcome.code)?;
        return Ok(false);
    }
    Ok(outcome.changed)
}

fn format_stdin(
    engine: &Engine,
    path: &Path,
    ignores: &[ignore::gitignore::Gitignore],
) -> Result<u8, Box<dyn std::error::Error>> {
    let mut source = String::new();
    io::stdin().read_to_string(&mut source)?;
    let code = if engine.should_ignore(path) || selection::is_ignored(ignores, path, false) {
        source
    } else if selection::supports(path) {
        engine
            .format_text(path, &source)
            .map_err(EngineError::File)?
            .code
    } else {
        eprintln!("Unsupported file type for --stdin-filepath");
        return Ok(1);
    };
    let mut stdout = io::stdout().lock();
    stdout.write_all(code.as_bytes())?;
    stdout.flush()?;
    Ok(0)
}
