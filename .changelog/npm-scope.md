### Install fmt under the Onyxia npm scope

Update your dependency and imports from `@octane-xplat/fmt` to
`@onyxia-js/fmt`. The eight optional native packages also use
`@onyxia-js`. See the [usage guide](https://github.com/onyxia-js/fmt#readme).

```ts
import { createFormatter } from "@onyxia-js/fmt";

const formatter = await createFormatter({ cwd: process.cwd() });
```
