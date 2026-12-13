# Contributing

## Development

Build the host binary and run the Node tests, including the packed-package
test in a clean consumer.

```sh
pnpm install --frozen-lockfile
pnpm build
pnpm typecheck
pnpm test
pnpm test:release
pnpm test:packed
```

Run the Rust workspace checks separately.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Releasing

Prepare and publish releases manually. The main package and all eight native
packages share one npm and Rust version.

### Choose a version

The next version comes from commits touching `src/`, `crates/`, `npm/`, root
package/Cargo manifests and lockfiles, or `rust-toolchain.toml` since the latest
reachable stable `vX.Y.Z` tag. The largest applicable bump wins:

| Commit | Effect |
| --- | --- |
| `feat:` | Minor |
| `fix:`, `perf:`, `refactor:`, `revert:` | Patch |
| `!` or `BREAKING CHANGE:` / `BREAKING-CHANGE:` footer | Minor below 1.0; major afterward |
| Other types, non-conventional messages, or any `(ci)` scope | No automatic bump |

Inspect the inferred version without editing files:

```sh
pnpm release:version
```

Use an explicit version when you need to override inference.

```sh
pnpm release:version 0.4.0
```

### Prepare and publish

1. Bump the manifests using the version you intend to publish.

   ```sh
   node scripts/release.mjs bump 0.4.0
   ```

2. Run the [development checks](#development). Build the native addon
   for each target listed in the platform manifests under `npm/`. Use a host
   or cross-compilation toolchain for each target. For example, on macOS arm64:

   ```sh
   pnpm exec napi build --release -p octane-fmt-node --target aarch64-apple-darwin
   cp crates/node/octane-fmt.node npm/darwin-arm64/octane-fmt.darwin-arm64.node
   ```

   Stage each binary at the path specified by that platform manifest's
   `main` field. The packed smoke test covers the current host.

3. Commit the prepared release and tag that revision. From that revision, use
   an npm account with publish access to the `@onyxia-js` scope. Publish
   each of the eight platform packages before the main package. These
   commands illustrate the order for a stable release:

   ```sh
   npm publish ./npm/darwin-arm64 --access public --tag latest
   # Repeat for the seven remaining platform directories before continuing.
   npm publish . --access public --tag latest
   ```

   Use `--tag next` for every package in a prerelease. When retrying a partial
   release, check the exact versions on npm and publish only the missing ones.

4. Push the release commit and tag, then create a GitHub Release with the
   user-facing changes and any migration steps. Mark it as a prerelease when
   publishing to `next`.

## Native builds

The engine is a Node-API (napi-rs) addon over the pinned `tsrx-org/oxc`
revision `5487f8f11625dbfa8f62e7f17ab22cfe44d18600`. Published platform
packages are named `@onyxia-js/fmt-<platform>` for macOS arm64/x64, Linux
arm64/x64 (glibc and musl), and Windows arm64/x64. Consumers need no Rust
toolchain and no postinstall download.

## What it does per JS/TS/TSRX file

1. Collects *safe* fixes for the rules in the registry below, applies a
   deterministic non-overlapping subset, and recomputes until the lint phase
   settles (bounded at 10 passes).
2. Formats through canonical Oxfmt — for `.tsrx`, via the upstream scan →
   project → format → lift pipeline with its drift-settling passes. Authored
   controls, comments, and embedded CSS payloads are preserved byte-exact;
   embedded `<style>` content is kept raw, not formatted.
3. Reparse and apply the spacing rule: a blank line after each multiline
   statement and before a TSRX code block's implicit render expression, with
   the `;(`/`;[` ASI-guard and attached-comment handling of the original JS
   pass.
4. Repeats 1–3 until the output is stable. On oscillation or bound
   exhaustion the call returns a `convergence` diagnostic and produces no
   output — the original source is never partially written.

The engine therefore guarantees `format(format(source)) === format(source)`,
or it fails.

## Updating Oxfmt

When updating Oxfmt, regenerate the inventory in [`src/support.json`](src/support.json)
from the pinned engine's `apps/oxfmt/src/core/support.rs` and update the coverage
tests. The inventory includes language aliases, special filenames, and
example or backup suffixes. Generated lockfiles are excluded.

## Performance

Measured 2026-10-16 on macOS arm64 (Apple Silicon), Node 26, rustc 1.98.1:
`xplat fmt --check packages/ui` in the octane-xplat repository — 945
JS/TS/TSRX sources, all three pipeline phases per file — runs in ~1.0s wall
cold and warm (work is CPU-bound in process; there is no cache between runs
yet). Lint-parse + format + spacing run without any child process — the Node
suite asserts a stable child-process count across a batch.
