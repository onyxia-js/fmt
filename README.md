# @onyxia-js/fmt

An in-process formatter for JavaScript, TypeScript, and TSRX that combines
Oxfmt with selected safe Oxlint fixes and statement spacing. It also formats
the other file types supported by Oxfmt.

Requires Node.js 20.19+ or 22.12+. If you used `@octane-xplat/fmt`, update
your dependency and imports to `@onyxia-js/fmt`.

```ts
import { createFormatter } from "@onyxia-js/fmt";

const formatter = await createFormatter({ cwd: process.cwd() });
const result = await formatter.formatText({
  path: "src/example.ts",
  source: "const answer=42;",
});

if (result.ok) {
  console.log(result.code);
} else {
  console.error(result.diagnostics);
}
```

`formatText` uses the path to select syntax and configuration. It leaves file
reads and writes to the caller.

[Development and releases](CONTRIBUTING.md)
