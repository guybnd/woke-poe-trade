// Shared by pasted-poe1.golden.ts and pasted-poe2.golden.ts: what today's app
// makes of item text pasted from outside the game. The inputs are the parser
// goldens' items as copied, as a site writes them, and Path of Building's own.
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { pastedItemText } from '@/web/woke/search/pasted-item'

const lines = (file: string) => gunzipSync(fs.readFileSync(path.join(__dirname, file))).toString().trim().split('\n').map(l => JSON.parse(l))

/** The plain copy: no headings and roll ranges, each mod's kind after its line. */
function plain (text: string): string {
  let kind = ''
  return text.split(/\r?\n/).filter(l => !l.startsWith('Item Class:')).flatMap(line => {
    if (line.trim() === '--------') kind = ''
    const heading = /^\{ (.*) \}$/.exec(line.trim())?.[1]
    if (heading) { kind = heading.includes('Implicit') ? ' (implicit)' : heading.includes('Crafted') ? ' (crafted)' : heading.startsWith('Fractured') ? ' (fractured)' : ''; return [] }
    if (!kind || !line.trim() || line.endsWith(kind)) return [line.replace(/(\d)\([^)]*\)/g, '$1')]
    return [line.replace(/(\d)\([^)]*\)/g, '$1') + kind]
  }).join('\n')
}

export function writePasted (game: 'poe1' | 'poe2') {
  const copied = lines(`parser-${game}.ndjson.gz`).slice(1).map(c => c.text as string)
  const pob = lines('pob/captured.ndjson.gz').filter(([kind]) => kind === 'item').map(([, text]) => text as string)
  const all = [...new Set([
    ...copied, ...copied.map(plain),
    ...copied.slice(0, 200).map(t => '\r\n  ' + plain(t).replace(/^Rarity: (.*)$/m, (_, r: string) => `Rarity: ${r.toUpperCase()}`).split('\n').join('\r\n \u00a0') + '\r\n'),
    ...pob
  ])]
  // The same text again is written as 0.
  const out = all.map(text => { const made = pastedItemText(text); return JSON.stringify([text, made === text ? 0 : made]) })
  fs.writeFileSync(path.join(__dirname, `pasted-${game}.ndjson.gz`), gzipSync(out.join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${out.length} texts, ${out.filter(l => l.endsWith(',null]')).length} no item`)
}
