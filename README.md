# onyxia-fmt

A Rust formatter for JavaScript, TypeScript, JSX, TSX, and TSRX with Oxfmt,
selected safe Oxlint fixes, and statement spacing.

Install the CLI as a development dependency. The npm package ships a
prebuilt Rust executable and exposes the `onyxia-fmt` command.

```sh
npm install --save-dev @onyxia-js/fmt
npx onyxia-fmt --check
```

With the [pinned Rust toolchain](rust-toolchain.toml), you can also install
from a checkout with `cargo install --path crates/core --locked`.

Run from the project directory. With no paths, the CLI formats the current
directory in place. It also accepts files, directories, and quoted globs.

```sh
onyxia-fmt
onyxia-fmt --check src
onyxia-fmt --list-different 'src/**/*.ts'
onyxia-fmt --write src/example.ts
```

For child-process use, pipe UTF-8 source to stdin. The path selects syntax
and configuration, and stdout contains only the formatted source.

```sh
printf 'const answer=42;\n' | onyxia-fmt --stdin-filepath src/example.ts
```

Use `--config path/to/.oxfmtrc.json` to override the discovered formatter
config. Check and list modes exit with status 1 when formatting differs.
Formatting failures exit with status 2 and report diagnostics on stderr.

[Development and Rust library usage](CONTRIBUTING.md)
