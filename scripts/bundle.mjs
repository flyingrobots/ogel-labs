// SPDX-License-Identifier: Apache-2.0
import { execFileSync } from 'node:child_process'
import { createHash } from 'node:crypto'
import { globSync, readFileSync, writeFileSync } from 'node:fs'
import { gzipSync } from 'node:zlib'

// Avoid embedding checkout and user paths in Rust panic locations.
const root = execFileSync('rustc', ['--print', 'sysroot'], {encoding: 'utf8'}).trim()
const paths = [process.env.HOME, process.env.CARGO_HOME, root, process.cwd()].filter(Boolean)
process.env.CARGO_ENCODED_RUSTFLAGS = paths.map(path => '--remap-path-prefix=' + path + '=/source').join('\x1f')
process.env.CARGO_PROFILE_RELEASE_STRIP = 'symbols'
const messages = execFileSync('cargo', [
  'test', '--locked', '--lib', '--release', '--target', 'wasm32-wasip1',
  '--no-run', '--message-format=json-render-diagnostics'
], { stdio: ['ignore', 'pipe', 'inherit'], encoding: 'utf8', maxBuffer: 32 * 1024 * 1024 })
const binary = messages.trim().split('\n').map(line => JSON.parse(line))
  .find(event => event.target?.name === 'ogel_labs' && event.executable)?.executable
if (!binary) throw Error('Missing WASI test binary')
const output = 'portable/labs.wasm.gz'
writeFileSync(output, gzipSync(readFileSync(binary), { level: 9 }))
const inputs = ['Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', 'build.rs',
  'fixtures/BumpBuffer.edict', 'scripts/lab.mjs', 'scripts/bundle.mjs',
  ...globSync(['blocks/*', 'src/**/*.rs', 'tests/{conditional,composition,proposal}.rs']), output]
const hashes = Object.fromEntries(inputs.sort().map(path =>
  [path, createHash('sha256').update(readFileSync(path)).digest('hex')]))
writeFileSync('portable/sha256.json', JSON.stringify(hashes, null, 2) + '\n')
