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

Keep the Cargo workspace version, `Cargo.lock`, npm package version, and
all optional dependency versions in sync. Run the Rust checks above and
build the CLI in release mode for each target below.

| Platform package suffix | Rust target |
| --- | --- |
| `darwin-arm64` | `aarch64-apple-darwin` |
| `darwin-x64` | `x86_64-apple-darwin` |
| `linux-arm64-gnu` | `aarch64-unknown-linux-gnu` |
| `linux-arm64-musl` | `aarch64-unknown-linux-musl` |
| `linux-x64-gnu` | `x86_64-unknown-linux-gnu` |
| `linux-x64-musl` | `x86_64-unknown-linux-musl` |
| `win32-arm64` | `aarch64-pc-windows-msvc` |
| `win32-x64` | `x86_64-pc-windows-msvc` |

Pack each executable using its platform suffix. For example, on macOS arm64:

```sh
cargo build --release --locked --bin onyxia-fmt --target aarch64-apple-darwin
npm run pack:platform -- darwin-arm64 target/aarch64-apple-darwin/release/onyxia-fmt
npm pack --pack-destination target/npm
```

The main package contains the CLI launcher. npm selects the native package
using its OS, CPU, and libc metadata. Neither package runs installation
scripts. The npm package exposes a command only. Rust applications can
continue using the crate directly.

Smoke-test the main and matching platform tarballs in a clean directory with
`npm install`, then run `npx onyxia-fmt --version` and a stdin formatting
example. Publish all eight platform tarballs before the main package so
fresh installs can resolve the executable. Commit and tag the tested
revision.

## Update the formatter dependencies

Keep all `tsrx-org/oxc` dependencies on the same revision and align the pinned
`oxc-project/oxc` dependencies with that revision's adapter. A second OXC
revision yields incompatible Rust allocator and AST types.
