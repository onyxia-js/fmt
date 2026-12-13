# Contributing

The `octane-fmt-core` Rust crate contains the formatter library and the
`onyxia-fmt` CLI. Build and test both with the repository's pinned toolchain.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked --bin onyxia-fmt
```

## Use the Rust library

Create an `Engine` once per project and reuse it across files. The path
selects syntax and configuration. Call `should_ignore` if you want to skip
ignored files. The engine never reads or writes source files.

```rust
use std::path::Path;
use octane_fmt_core::{Engine, EngineConfig, EngineError};

fn format(source: &str) -> Result<String, Box<dyn std::error::Error>> {
    let engine = Engine::new(&EngineConfig {
        cwd: std::env::current_dir()?,
        ..EngineConfig::default()
    })?;
    let path = Path::new("src/example.ts");
    if engine.should_ignore(path) {
        return Ok(source.to_owned());
    }
    Ok(engine.format_text(path, source).map_err(EngineError::File)?.code)
}
```

The engine discovers `.oxlintrc.json(c)` and `.oxfmtrc.json(c)` from the
working directory. Rust callers can supply explicit config paths and
`format_options` in `EngineConfig`. The engine layers built-in defaults,
project configuration, and caller overrides in that order.

## Release

Update the workspace version in `Cargo.toml` and refresh `Cargo.lock`, then
run the checks above. Build `onyxia-fmt` on each target you intend to distribute.
Commit and tag the tested revision and attach the binaries to its GitHub
Release. Consumers can also install from a Git tag with Cargo.

## Update the formatter dependencies

Keep all `tsrx-org/oxc` dependencies on the same revision and align the pinned
`oxc-project/oxc` dependencies with that revision's adapter. A second OXC
revision yields incompatible Rust allocator and AST types.
