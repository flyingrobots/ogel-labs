// SPDX-License-Identifier: Apache-2.0
// Resolve both source trees before Cargo starts the lab's build script.
import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync } from 'node:fs'
import { resolve } from 'node:path'

const run = (cmd, ...args) => execFileSync(cmd, args, { stdio: 'inherit' })
const read = (cmd, ...args) => execFileSync(cmd, args, {
  encoding: 'utf8', maxBuffer: 32 * 1024 * 1024, stdio: ['ignore', 'pipe', 'inherit']
}).trim()

function verify(path, sha) {
  if (read('git', '-C', path, 'rev-parse', 'HEAD') !== sha ||
      read('git', '--no-optional-locks', '-C', path, 'status', '--porcelain', '--', '.', ':(exclude).cargo-ok')) {
    throw Error('Expected a clean checkout of ' + sha + ' at ' + path)
  }
}

function setup() {
  // Cargo fetches the exact Echo commit in Cargo.toml and checks Cargo.lock.
  // Use its checkout for the provider and lawpack as well as the Rust crates.
  const metadata = JSON.parse(read('cargo', 'metadata', '--locked', '--format-version', '1'))
  const warp = metadata.packages.find(pkg => pkg.name === 'warp-core')
  const sha = warp.source.match(/[?]rev=([0-9a-f]{40})#\1$/)?.[1]
  if (!sha) throw Error('Expected warp-core pinned to a full Git revision')
  const echo = read('git', '-C', resolve(warp.manifest_path, '..'), 'rev-parse', '--show-toplevel')
  verify(echo, sha)

  const revision = '92f6adf2393557013c6e327a12119276f00d3e6a'
  const source = resolve('target', 'sources', 'ambyte-' + revision)
  if (!existsSync(source + '/.git')) {
    mkdirSync(source, { recursive: true })
    run('git', 'init', '--quiet', source)
  }
  if (!read('git', '-C', source, 'rev-list', '--all', '--max-count=1')) {
    run('git', '-C', source, 'fetch', '--depth=1', 'https://github.com/ambyte-lang/ambyte.git', revision)
    run('git', '-C', source, 'checkout', '--quiet', '--detach', revision)
  }
  verify(source, revision)
  const build = resolve('target', 'am-build')
  run('cargo', 'build', '--locked', '--manifest-path', source + '/Cargo.toml',
    '-p', 'ambyte-cli', '--bin', 'ambyte', '--target-dir', build)
  process.env.ECHO_SOURCE = echo
  process.env.AMBYTE = build + '/debug/ambyte'
  console.log('Echo ' + sha + ' at ' + echo)
  console.log('Ambyte ' + revision + ' at ' + source)
}

setup()
const action = process.argv[2]
if (action === 'test') run('cargo', 'test', '--locked', '--workspace', '--all-features')
else if (action === 'compose' || action === 'review') run('cargo', 'run', '--locked', '--example', action)
else if (action === 'bundle') await import('./bundle.mjs')
