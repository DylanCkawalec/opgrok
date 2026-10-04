// Reference side of the canonical-JSON cross-check. Run through xcheck/run.sh.
// argv[2] = transpiled hash module (from the read-only room-kernel/src/hash.ts copy),
// argv[3] = the original hash.ts (only hashed, to pin which reference was used).
import fs from 'node:fs'
import path from 'node:path'
import { pathToFileURL, fileURLToPath } from 'node:url'

const here = path.dirname(fileURLToPath(import.meta.url))
const [mod, tsSrc] = process.argv.slice(2)
const { canonical, sha256 } = await import(pathToFileURL(mod).href)
const { cases } = JSON.parse(fs.readFileSync(path.join(here, '..', 'tests', 'fixtures', 'canonical', 'cases.json'), 'utf8'))
const runtime = typeof Bun !== 'undefined' ? `bun ${Bun.version}` : `node ${process.version}`
const results = cases.map(c => { const s = canonical(JSON.parse(c.json)); return { id: c.id, canonical: s, sha256: sha256(s) } })
process.stdout.write(JSON.stringify({ reference: 'room-kernel/src/hash.ts', reference_sha256: sha256(fs.readFileSync(tsSrc)), runtime, results }, null, 1) + '\n')
