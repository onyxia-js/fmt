#!/usr/bin/env node

const { spawn } = require('node:child_process')
const { dirname, join } = require('node:path')
const { optionalDependencies } = require('../package.json')

const { platform, arch } = process
const libc = platform === 'linux'
  ? (process.report.getReport().header.glibcVersionRuntime ? '-gnu' : '-musl')
  : ''
const name = `@onyxia-js/fmt-${platform}-${arch}${libc}`

function cli() {
  if (!Object.hasOwn(optionalDependencies, name)) {
    console.error(`onyxia-fmt: unsupported platform ${platform}-${arch}${libc}`)
    process.exitCode = 1
    return
  }

  let directory
  try {
    directory = dirname(require.resolve(`${name}/package.json`))
  } catch (error) {
    if (error.code !== 'MODULE_NOT_FOUND') throw error
    console.error(`onyxia-fmt: missing ${name}. Reinstall @onyxia-js/fmt with optional dependencies enabled.`)
    process.exitCode = 1
    return
  }

  const binary = join(directory, platform === 'win32' ? 'onyxia-fmt.exe' : 'onyxia-fmt')
  const child = spawn(binary, process.argv.slice(2), { stdio: 'inherit' })
  const signalHandlers = new Map()
  for (const signal of ['SIGINT', 'SIGTERM']) {
    const forward = () => child.kill(signal)
    signalHandlers.set(signal, forward)
    process.on(signal, forward)
  }

  child.once('error', (error) => {
    console.error(`onyxia-fmt: ${error.message}`)
    process.exitCode = 1
  })

  child.once('close', (code, signal) => {
    for (const [name, listener] of signalHandlers) {
      process.off(name, listener)
    }
    if (signal) {
      process.kill(process.pid, signal)
    } else if (code !== null) {
      process.exitCode = code
    }
  })
}

cli()
