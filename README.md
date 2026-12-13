# onyxia-fmt

A Rust formatter for JavaScript, TypeScript, JSX, TSX, and TSRX with Oxfmt,
selected safe Oxlint fixes, and statement spacing.

Install the CLI from a checkout using the [pinned Rust toolchain](rust-toolchain.toml).

```sh
cargo install --path crates/core --locked
```

Run it from the project directory. The path selects syntax and per-file
configuration. The CLI reads UTF-8 from stdin and writes the result to stdout.

```sh
printf 'const answer=42;\n' | onyxia-fmt --stdin-filepath src/example.ts
```

Ignored paths return the original input. On a formatting error, the CLI exits
with status 1, writes diagnostics to stderr, and writes nothing to stdout.
Invalid arguments exit with status 2.

[Development and Rust library usage](CONTRIBUTING.md)
