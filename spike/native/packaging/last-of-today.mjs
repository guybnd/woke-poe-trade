// The last version of today's app: the one native's number has to be above, and the one a player
// goes back to who had none that can leave updates alone. One command changes it everywhere:
//   node packaging/last-of-today.mjs            which one is it?
//   node packaging/last-of-today.mjs 1.330.48   it is this one
// tests/before.rs fails when the descriptions don't agree.
import fs from 'node:fs'
import { fileURLToPath } from 'node:url'
const [to] = process.argv.slice(2)
if (to && !/^1\.[1-9]\d\d\.\d+$/.test(to)) { console.error(`${to} isn't a version of today's app`); process.exit(2) }
for (const f of ['real.json', 'today.json', 'move.json']) {
  const at = fileURLToPath(new URL(f, import.meta.url)), text = fs.readFileSync(at, 'utf8')
  if (to) fs.writeFileSync(at, text.replace(/("newest": ")[\d.]+/, `$1${to}`))
  console.info(`${f}: ${JSON.parse(fs.readFileSync(at, 'utf8')).over.newest}`)
}
