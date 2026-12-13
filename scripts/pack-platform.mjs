import { spawnSync } from 'node:child_process'
import { chmodSync, copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = fileURLToPath(new URL('../', import.meta.url))
const main = JSON.parse(readFileSync(join(root, 'package.json'), 'utf8'))
const [platform, binary, output = join(root, 'target/npm')] = process.argv.slice(2)
const name = `${main.name}-${platform}`

if (!platform || !binary || !Object.hasOwn(main.optionalDependencies, name)) {
  console.error('Usage: npm run pack:platform -- <platform> <binary> [output-directory]')
  console.error(`Platforms: ${Object.keys(main.optionalDependencies).map((name) => name.slice(main.name.length + 1)).join(', ')}`)
  process.exit(1)
}

const npm = process.env.npm_execpath
if (!npm || main.optionalDependencies[name] !== main.version) {
  console.error('Run through npm with matching versions in package.json.')
  process.exit(1)
}

const [os, cpu, libc] = platform.split('-')
const filename = os === 'win32' ? 'onyxia-fmt.exe' : 'onyxia-fmt'
const destination = resolve(output)
const staging = mkdtempSync(join(tmpdir(), 'onyxia-fmt-package-'))

try {
  mkdirSync(destination, { recursive: true })
  copyFileSync(binary, join(staging, filename))
  chmodSync(join(staging, filename), 0o755)
  copyFileSync(join(root, 'LICENSE'), join(staging, 'LICENSE'))
  writeFileSync(join(staging, 'package.json'), JSON.stringify({
    name,
    version: main.version,
    license: main.license,
    repository: main.repository,
    os: [os],
    cpu: [cpu],
    ...(libc ? { libc: [libc === 'gnu' ? 'glibc' : 'musl'] } : {}),
    exports: { './package.json': './package.json' },
    files: [filename],
    publishConfig: main.publishConfig,
  }, null, 2) + '\n')

  const result = spawnSync(process.execPath, [
    npm, 'pack', '--ignore-scripts', '--pack-destination', destination,
  ], { cwd: staging, stdio: 'inherit' })
  if (result.error) throw result.error
  process.exitCode = result.status ?? 1
} finally {
  rmSync(staging, { recursive: true, force: true })
}
