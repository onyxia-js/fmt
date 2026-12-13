# Releases

Prepare and publish releases manually. The main package and all eight native
packages share one npm and Rust version.

## Choose a version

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

## Release notes

Add `.changelog/<description>.md` for useful features or breaking changes, or
`.changelog/fixes/<description>.md` for bugs shipped in a stable release.
Internal changes and bugs fixed before release need no note. A note starts
with a level-three title, a blank line, and a short description. Include a
minimal usage or migration example when an API changes.

```md
### Format empty documents

Empty documents now format successfully instead of returning an error.
```

## Prepare and publish

1. Preview the pending notes, then bump the manifests and consume the notes.
   Substitute the version you intend to publish.

   ```sh
   pnpm release:preview 0.4.0
   node scripts/release.mjs bump 0.4.0
   node scripts/release.mjs prepare 0.4.0
   ```

2. Run the [development checks](README.md#development). Build the native addon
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
   prepared notes. Mark it as a prerelease when publishing to `next`.
