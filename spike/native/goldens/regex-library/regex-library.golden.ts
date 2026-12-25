// Random strings and lists through today's Regex library: what goes into the
// game's box and what is said of it, sorts and filter, PoE 2's own list the first
// time, what tools save and rename, and names for what poe.re built. And the
// strings a new list starts with, which crates/regex-library ships.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import * as W from '@/web/woke/regex-library/widget'
import type { RegexEntry, RegexLibraryWidget, RegexList } from '@/web/woke/regex-library/widget'
import { gameList } from '@/web/woke/regex-library/game-list'
import { POE2_STARTERS, addPoe2Starters, dropOldPoe2Starters } from '@/web/woke/regex-library/poe2/starters'
import * as Site from '@/web/woke/regex-library/poe-re-widget'
import { parseTags } from '@/web/woke/shared/library'

let seed = 43
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const some = (n: number) => Math.floor(rnd() * n)
const one = <T>(list: readonly T[]): T => list[some(list.length)]
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))

const PARTS = ['"', '!', ' ', '  ', 'life', 'Élan', '|', '\\+', '\t', '\u00a0', '“', '😀', 'a b', '"x y"', '" x"', '\n']
const TEXTS = ['', ' ', 'life', '"!eflec"', '"!eflec|t regen"', '!life', '"a" "b"', ' "pad" ', '"', '""', '"!"', 'a  b', '"a  b"', '"a" b"', '"x "', 'tab\tbed', '\ufefflife', 'x'.repeat(199), 'x'.repeat(200), `"${'y'.repeat(247)}"`, `"${'y'.repeat(248)}"`, 'z'.repeat(251), '😀'.repeat(125), '😀'.repeat(126)]
const typed = () => rnd() < 0.5 ? one(TEXTS) : Array.from({ length: some(7) }, () => one(PARTS)).join('')
const FOLDERS = ['', ' ', 'Maps', ' Maps ', 'Maps/T17', 'Dump sorting', 'Dump sorting/', 'Heist', 'Heist/mine', 'Charts', 'poe.re', 'Mine', 'PoB builds', 'PoB builds/a', 'PoB builds / a', 'PoB builds/b/c', 'PoB builds/z', 'Atlas strategies', 'Atlas strategies/x', 'Atlas strategiesx', 'PoE 2/Waystones']
const NAMES = ['', 'No reflect', 'Zed 10', 'Zed 9', 'élan', 'Elan', 'my rings', 'Tier 15-16']
const known = [...W.starterEntries(), ...POE2_STARTERS.map((s, i) => ({ ...W.emptyEntry([]), ...s, id: i + 1 }))]
const old = [['Maps', '"tity: \\+([89]\\d|\\d{3})%"'], ['Maps', '"Pack Size: +3"'], ['Maps', 'Reflect'], ['Maps', '"Cannot Leech"'], ['Dump sorting', 'Currency'], ['Dump sorting', '"Divination Card"'], ['Dump sorting', '"Map Tier"']]

function entries (): RegexEntry[] {
  return Array.from({ length: some(12) }, (_, i) => {
    const id = (i * 7) % 13 + 1
    const kind = rnd()
    if (kind < 0.35) return { ...copy(one(known)), tags: ['kept'], id, ...(rnd() < 0.2 ? { hotkey: 'F9' } : {}), ...(rnd() < 0.2 ? { name: 'renamed' } : {}) }
    if (kind < 0.5) { const [category, text] = one(old); return { ...W.emptyEntry([]), id, category, text } }
    return {
      ...W.emptyEntry([]), id, name: one(NAMES), text: typed(), category: one(FOLDERS), tags: rnd() < 0.4 ? ['juice', one(NAMES)] : [], notes: rnd() < 0.3 ? 'Some Note' : '',
      hotkey: rnd() < 0.3 ? 'Alt + 1' : null, ...(rnd() < 0.5 ? { negate: rnd() < 0.7 } : {}), ...(rnd() < 0.6 ? { patch: one(['3.30', '3.29', '']) } : {})
    }
  })
}
function list (): RegexList {
  const l: RegexList = { entries: entries() }
  const folders = () => [...new Set(Array.from({ length: some(5) }, () => one(FOLDERS).trim()).filter(Boolean))]
  if (rnd() < 0.7) l.folders = folders()
  if (rnd() < 0.5) l.folderOrder = folders()
  if (rnd() < 0.5) l.closedFolders = folders()
  if (rnd() < 0.5) l.sortBy = one(['manual', 'name', 'hotkey'] as const)
  return l
}
const pob = () => {
  const f = () => ({
    ...(rnd() < 0.5 ? { buildOrder: ['a.xml', 'n'] } : {}), ...(rnd() < 0.5 ? { pinned: ['b/c.XML'] } : {}), ...(rnd() < 0.3 ? { activeBuild: 'z.xml' } : {}),
    ...(rnd() < 0.3 ? { followChars: { Me: 'a.xml' } } : {}), ...(rnd() < 0.3 ? { loadouts: { 'z.xml': 'x' } } : {}), ...(rnd() < 0.3 ? { myNotes: { 'a.xml': 'x' } } : {})
  })
  return { wmId: 90, wmType: 'woke-pob-builds', ...f(), ...(rnd() < 0.5 ? { fieldsGame: one(['poe1', 'poe2']) } : {}), ...(rnd() < 0.7 ? { byGame: { [one(['poe1', 'poe2'])]: f() } } : {}) }
}

it('writes the regex library goldens', () => {
  const out: unknown[] = []
  for (const text of [...TEXTS, ...Array.from({ length: 1500 }, typed)]) {
    out.push({ kind: 'text', text, can: W.canNegate(text), without: W.effectiveText({ text, negate: true }), lint: W.regexLint(text), marks: W.rowMarks({ text, negate: true, patch: '3.29' }), clip: Site.clipboardSearch(text, W.MAX_SEARCH_LENGTH) })
  }
  for (let n = 0; n < 500; n++) {
    const l = list()
    // As the window sorts them (WidgetRegexLibrary.vue).
    const shown = (e: RegexEntry) => e.name || W.effectiveText(e)
    const name = [...l.entries].sort((a, b) => shown(a).localeCompare(shown(b), undefined, { numeric: true })).map(e => e.id)
    const hotkey = [...l.entries].sort((a, b) => Number(b.hotkey != null) - Number(a.hotkey != null)).map(e => e.id)
    const found = ['', ' JUICE ', 'note', 'é', 'maps', 'z', '"'].map(q => [q, l.entries.filter(e => W.matchesFilter(e, q)).map(e => e.id)])
    out.push({ kind: 'list', list: l, name, hotkey, found, marks: l.entries.map(e => W.rowMarks(e)), shown: l.entries.map(shown) })
  }
  // PoE 2's list the first time the library is there in PoE 2.
  for (let n = 0; n < 600; n++) {
    const lib = (id: number) => ({ wmId: id, wmType: W.REGEX_LIBRARY_TYPE, ...list(), ...(rnd() < 0.6 ? { poe2Starters: true } : {}), ...(rnd() < 0.2 ? { poe2StartersMoved: true } : {}), ...(rnd() < 0.3 ? { poe2: { ...list(), ...(rnd() < 0.5 ? { starters: true } : {}) } } : {}) } as unknown as RegexLibraryWidget)
    const widgets = [lib(1), ...(rnd() < 0.2 ? [lib(2)] : []), ...(rnd() < 0.8 ? [pob()] : [])] as Array<RegexLibraryWidget>
    const was = copy(widgets)
    const first = widgets[0]
    gameList(first, true, widgets)
    const made = copy(widgets)
    if (!gameList(first, true, widgets).starters || (first.poe2Starters && !first.poe2StartersMoved)) {
      const others = widgets.filter(w => w.wmType === W.REGEX_LIBRARY_TYPE && w.poe2).map(l => l.poe2!)
      addPoe2Starters(gameList(first, true, widgets), others)
      dropOldPoe2Starters(first)
    }
    out.push({ kind: 'poe2', was, made, now: copy(widgets) })
  }
  for (const p2 of [false, true]) {
    for (const p of ['', '/', '/maps', '/maps/', '/Vendor?x=1', '/gems#a', '/items', '/boat', '/expedition', '/heist', '/beast', '/tattoo', '/runegraft', '/scarab', '/favorites', '/waystone', '/tablet/x', '/relic', '/item', '//vendor']) {
      for (const page of ['', 'Map Regex', 'Waystone regex ', ' Regex', 'Regexes', 'Beasts']) out.push({ kind: 'site', poe2: p2, path: p, page, category: Site.categoryFor(p, p2), name: Site.suggestName(page, p, p2) })
    }
    out.push({ kind: 'script', poe2: p2, url: Site.poeReUrl(p2), read: Site.readResultJs(p2) })
  }
  for (const v of [null, 3, [], {}, { found: 1 }, { found: true, text: ' "a" ', page: ' P ', path: '/x' }, { found: true, text: 5 }]) out.push({ kind: 'result', v, now: Site.asResult(v) })
  for (const t of ['', ' , ', 'a', 'a, b ,,c d ', 'a,a']) out.push({ kind: 'tags', typed: t, tags: parseTags(t) })
  const starters = { patch: W.GAME_PATCH, most: W.MAX_SEARCH_LENGTH, poe1: W.starterEntries(), poe2: POE2_STARTERS }
  fs.writeFileSync(path.join(__dirname, '../../crates/regex-library/data/starters.json'), JSON.stringify(starters, null, 1) + '\n')
  fs.writeFileSync(path.join(__dirname, 'regex-library.ndjson.gz'), gzipSync(out.map(o => JSON.stringify(o)).join('\n'), { level: 9 }))
})
