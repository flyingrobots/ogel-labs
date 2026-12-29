// SPDX-License-Identifier: Apache-2.0
// No package installation, subprocesses, network requests or WASI preopens.
import { readFileSync } from 'node:fs'
import { createHash } from 'node:crypto'
import { gunzipSync } from 'node:zlib'
import { WASI } from 'node:wasi'

const read = path => readFileSync(new URL(path, import.meta.url))
const files = JSON.parse(read('portable/sha256.json'))
for (const [path, expected] of Object.entries(files)) {
  const actual = createHash('sha256').update(read(path)).digest('hex')
  if (actual !== expected) throw Error('Bundle mismatch for ' + path + '. Use a matching archive or rebuild with make bundle.')
}
const wasi = new WASI({
  version: 'preview1',
  args: ['ogel-labs', '--test-threads=1', '--nocapture', ...process.argv.slice(2)],
  returnOnExit: true
})
const bytes = gunzipSync(read('portable/labs.wasm.gz'))
const { instance } = await WebAssembly.instantiate(bytes, wasi.getImportObject())
process.exitCode = wasi.start(instance)
