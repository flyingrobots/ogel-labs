// SPDX-License-Identifier: Apache-2.0
import { execFileSync } from 'node:child_process'
import { cpSync, copyFileSync, existsSync, globSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { resolve } from 'node:path'

const output = process.argv[2]
const compiler = process.env.AMBYTE || (existsSync('target/am-build/debug/ambyte')
  ? resolve('target/am-build/debug/ambyte') : 'ambyte')
const cargo = process.env.CARGO_HOME || resolve(homedir(), '.cargo')
const echo = process.env.ECHO_SOURCE || globSync(cargo + '/git/checkouts/echo-*/845b531')[0]
if (!echo) throw Error('Set ECHO_SOURCE to the pinned Echo checkout')
const read = file => readFileSync(file, 'utf8')
const fixture = echo + '/crates/warp-core/tests/fixtures/edict-attachment-digest/source'
const law = read(fixture + '/edict.lawpack.json')
const application = JSON.parse(read('blocks/application.json'))

// Three distinct atom observations each require two slots (node + attachment).
// Update the pinned canonical CBOR max_reads field. This is a count only.
function conditionalLaw() {
  const prefix = Buffer.from('max_reads').toString('hex')
  if (!law.includes(prefix + '04')) throw Error('Unexpected Echo footprint law')
  return law.replace(prefix + '04', prefix + '06')
    .replace('"maxInputBytes": 512', '"maxInputBytes": 1024')
}

function build(name, source, legacy = false) {
  const cwd = mkdtempSync(output + '/compile-')
  const compile = kind => {
    const input = JSON.stringify({ schema: 'edict.compiler.settings/v1',
      type: 'compilerSettings', operation: 'build', [kind]: kind + '.json' })
    execFileSync(compiler, [], { cwd, input, stdio: ['pipe', 'inherit', 'inherit'] })
  }
  cpSync(echo + '/schemas/edict-provider/package/v1', cwd + '/provider', { recursive: true })
  // Allow a bounded concatenation before the host enforces its 64-byte limit.
  const bounds = name === 'D' ? conditionalLaw() : law
  writeFileSync(cwd + '/lawpack.json', legacy ? law :
    bounds.replaceAll('atomBytes:Bytes<max=64>', 'atomBytes:Bytes<max=128>'))
  writeFileSync(cwd + '/Block.ambyte', source)
  writeFileSync(cwd + '/application.json', JSON.stringify({ ...application,
    coordinate: legacy ? 'consumer.buffers.program@1' : application.coordinate }))
  compile('lawpack')
  compile('application')
  copyFileSync(cwd + '/application-output/executable-operation-package.cbor', output + '/' + name + '.cbor')
}

for (const name of ['D', 'A', 'B', 'C']) build(name, read('blocks/' + name + '.ambyte'))
build('alternate', read('blocks/C.ambyte').replace('input.heading', 'input.paragraph'))
build('bump', read('fixtures/BumpBuffer.edict'), true)
