// Builds public/data/poe2/trials.json: the Trial of Chaos modifiers (each
// tier's line) and the Trial of the Sekhemas afflictions (Minor or Major),
// from poe2db.tw. Ctrl+Space's trial guide (search/poe2/trials.ts) rates them.
// Inscribed Ultimatums carry no modifiers on the item: the trial offers them
// round by round, so the guide is where they're looked up.
//
//   node scripts/build-poe2-trials.mjs
//
// Pages are cached in .poe2-trials-cache/; delete it to read poe2db again.
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const RENDERER = join(dirname(fileURLToPath(import.meta.url)), '..')
const OUT = join(RENDERER, 'public/data/poe2/trials.json')
const CACHE = join(RENDERER, '.poe2-trials-cache')
const UA = { 'User-Agent': 'Mozilla/5.0 (woke-poe-trade trials)' }

async function page (slug) {
  const file = join(CACHE, `${slug}.html`)
  if (existsSync(file)) return readFileSync(file, 'utf8')
  const res = await fetch(`https://poe2db.tw/us/${slug}`, { headers: UA, signal: AbortSignal.timeout(120_000) })
  if (!res.ok) throw new Error(`${slug}: ${res.status}`)
  const html = await res.text()
  if (!html.length) throw new Error(`${slug}: empty page`)
  mkdirSync(CACHE, { recursive: true })
  writeFileSync(file, html)
  return html
}

const text = (html) => html
  .replace(/<br\s*\/?>/g, '\n')
  .replace(/<[^>]+>/g, '')
  .replace(/&amp;/g, '&').replace(/&#39;|&apos;/g, "'").replace(/&quot;/g, '"').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&nbsp;/g, ' ')
  .replace(/\r/g, '')
  // Numbers the game fills in: "Take {0} Physical Damage".
  .replace(/\{\d\}/g, '#')
  .replace(/[ \t]+/g, ' ')
  .replace(/\s*\n\s*/g, '\n')
  .replace(/ ([,.])/g, '$1')
  .trim()

// The cards of one tab (`id="<tab>"`), up to the next tab.
function cards (html, tab) {
  const start = html.indexOf(`id="${tab}"`)
  if (start < 0) throw new Error(`no ${tab} tab`)
  const end = html.indexOf('class="tab-pane', start + 20)
  const seg = html.slice(start, end < 0 ? undefined : end)
  return seg.split('<div class="col">').slice(1)
}

function chaosMods (html) {
  const out = []
  for (const c of cards(html, 'Modifiers')) {
    const name = /<a class="NormalItem"[^>]*>([^<]+)<\/a><\/div>/.exec(c)?.[1]
    const tier = Number(/Tier: <span[^>]*>(\d+)<\/span>/.exec(c)?.[1])
    const lines = [...c.matchAll(/<div class="explicitMod">([\s\S]*?)<\/div>/g)].map(m => text(m[1])).filter(Boolean)
    if (!name || !tier || !lines.length) continue
    // "Reduced Recovery II" is tier 2 of "Reduced Recovery".
    out.push({ name: text(name), family: text(name).replace(/ (?:I|II|III|IV|V|VI)$/, ''), tier, text: lines.join('\n') })
  }
  return out
}

function afflictions (html) {
  const out = []
  for (const c of cards(html, 'Affliction')) {
    const m = /<div class="flex-grow-1 ms-2">([^<]*)<div>(Minor|Major) Afflictions<\/div>/.exec(c)
    const lines = [...c.matchAll(/<div class="explicitMod">([\s\S]*?)<\/div>/g)].map(x => text(x[1])).filter(Boolean)
    if (!m || !lines.length) continue
    const name = text(m[1])
    // Left in the game files but not in the trial.
    if (!name || name === '[UNUSED]') continue
    out.push({ name, major: m[2] === 'Major', text: lines.join('\n') })
  }
  return out
}

const [chaos, sekhemas] = await Promise.all([page('The_Trial_of_Chaos'), page('Trial_of_the_Sekhemas')])
const data = {
  source: 'poe2db.tw/us/The_Trial_of_Chaos (Modifiers) and /Trial_of_the_Sekhemas (Affliction), read by scripts/build-poe2-trials.mjs',
  fetched: new Date().toISOString().slice(0, 10),
  chaos: chaosMods(chaos),
  afflictions: afflictions(sekhemas)
}
if (data.chaos.length < 50 || data.afflictions.length < 20) throw new Error(`too few rows: ${data.chaos.length} modifiers, ${data.afflictions.length} afflictions`)
writeFileSync(OUT, JSON.stringify(data, null, 1) + '\n')
console.log(`${OUT}: ${data.chaos.length} Trial of Chaos modifiers, ${data.afflictions.length} afflictions`)
