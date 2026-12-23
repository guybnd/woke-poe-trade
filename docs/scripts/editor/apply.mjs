// Puts the editor page's edits into the site's files, on top of what this
// checkout has now:   node docs/scripts/editor/apply.mjs <edits.json> [--dry]
// <edits.json> is the `edits` of the page's newest `sent` document. Prints every
// change, and says where the site changed a text after Guy did.
import fs from 'node:fs'
import { readSite, writeSite } from './files.mjs'
import { changesOf, contentOf, tooLong, withEdits } from './model.js'

const [file, dry] = process.argv.slice(2)
let edits = JSON.parse(fs.readFileSync(file, 'utf8'))
if (typeof edits === 'string') edits = JSON.parse(edits)
const live = contentOf(await readSite())
const { content, clashes } = withEdits(live, edits)
const changes = changesOf(live, content)
for (const c of changes) console.log(`${c.type} ${c.kind}.${c.id}${c.game && c.game !== 'both' ? ` (${c.game})` : ''}${c.from ? `\n  - ${c.from}` : ''}${c.to ? `\n  + ${c.to}` : ''}${c.with?.length ? `\n  with ${c.with.join(', ')}` : ''}`)
for (const c of clashes) console.log(`CLASH ${c}: the site changed this after the edit was made`)
for (const l of tooLong(content)) console.log(`TOO LONG ${l.id} (${l.game}) by ${l.by}`)
console.log(`${changes.length} changes`)
if (dry !== '--dry') {
  const kept = new Set(content.tree.flatMap(h => h.subs.flatMap(s => s.ids)))
  writeSite(content, Object.keys(live.f).filter(id => !kept.has(id)))
}
