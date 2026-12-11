// The Regex library per game (regex-library/game-list.ts, TRD-3): PoE 2 gets a
// list of its own with PoE 2's starters only, PoE 1's list stays as it was,
// and a player who already used the library in PoE 2 keeps their own strings.
// Also poe2.re for "Generate on poe.re" in PoE 2.
import { describe, it, expect } from 'vitest'
import { computed, reactive } from 'vue'
import { SHARED_STARTER_TEXTS, gameList, gameListRead, isPoe1Starter, newPoe2List, poeReSite } from '@/web/woke/regex-library/game-list'
import { POE2_STARTERS, addPoe2Starters } from '@/web/woke/regex-library/poe2/starters'
import { starterEntries } from '@/web/woke/regex-library/widget'
import type { RegexEntry, RegexLibraryWidget } from '@/web/woke/regex-library/widget'
import { POE2_READ_RESULT_JS, POE2_RE_URL, POE_RE_URL, READ_RESULT_JS, asResult, categoryFor, poeReUrl, readResultJs, suggestName } from '@/web/woke/regex-library/poe-re-widget'

const POE1_NAMES = starterEntries().map(e => e.name)
const POE1_TEXTS = starterEntries().map(e => e.text)

function library (extra: Partial<RegexLibraryWidget> = {}): RegexLibraryWidget {
  return { wmId: 3, wmType: 'woke-regex-library', wmTitle: 'Regex library', wmWants: 'hide', wmZorder: null, wmFlags: [], anchor: { pos: 'cc', x: 50, y: 50 }, enableHotkeys: true, entries: starterEntries(), ...extra } as RegexLibraryWidget
}

function own (id: number, name: string, text: string, category: string, hotkey: string | null = null): RegexEntry {
  return { id, name, text, category, tags: ['mine'], notes: '', hotkey }
}

// How a PoE 2 player's library looked before this change: PoE 1's starters,
// PoE 2's starters added to the same list, and strings they saved in PoE 2.
function oldPoe2Player (): RegexLibraryWidget {
  const w = library({ folders: ['Logbooks'], closedFolders: ['Maps'], sortBy: 'name' })
  addPoe2Starters(w)
  w.poe2Starters = true
  delete w.starters
  w.entries.push(
    own(90, 'Kalguuran logbooks', '"kalguur"', 'Logbooks', 'Ctrl + 1'),
    own(91, 'Tablets 10 uses', '"10 uses"', 'PoB builds/1.0/Monk', null)
  )
  return w
}

describe('Regex library per game', () => {
  it('PoE 1 uses the widget itself and adds nothing', () => {
    const w = library()
    const before = JSON.stringify(w)
    expect(gameList(w, false)).toBe(w)
    expect(gameListRead(w, false)).toBe(w)
    expect(JSON.stringify(w)).toBe(before)
  })

  it('a new PoE 2 player gets PoE 2\'s starters only, and PoE 1\'s list is untouched', () => {
    const w = library()
    const before = JSON.stringify(w.entries)
    const list = gameList(w, true)
    expect(list).not.toBe(w)
    expect(list.entries).toEqual([])
    expect(addPoe2Starters(list)).toBe(true)
    expect(list.entries.map(e => e.name)).toEqual(POE2_STARTERS.map(s => s.name))
    expect(list.entries.some(e => POE1_NAMES.includes(e.name) && e.category === 'Maps')).toBe(false)
    expect(list.entries.some(e => e.name === 'No reflect' || e.name === 'Atlas Drops 80%+' || e.name.startsWith('Chaos recipe'))).toBe(false)
    // Deleted starters stay deleted.
    list.entries = list.entries.slice(1)
    expect(addPoe2Starters(list)).toBe(false)
    expect(list.entries).toHaveLength(POE2_STARTERS.length - 1)
    // PoE 1 still reads its own list, as it was.
    expect(JSON.stringify(gameList(w, false).entries)).toBe(before)
    expect(w.poe2Starters).toBeUndefined()
  })

  it('reading only never makes PoE 2\'s list', () => {
    const w = library()
    expect(gameListRead(w, true).entries).toEqual([])
    expect(w.poe2).toBeUndefined()
  })

  it('an existing PoE 2 player keeps their own strings and PoE 2\'s starters; PoE 1\'s starters stay out', () => {
    const w = oldPoe2Player()
    const poe1Before = JSON.stringify(w)
    const list = gameList(w, true)
    const names = list.entries.map(e => e.name)
    expect(names).toContain('Kalguuran logbooks')
    expect(names).toContain('Tablets 10 uses')
    for (const s of POE2_STARTERS) expect(names).toContain(s.name)
    for (const t of POE1_TEXTS.filter(t => !SHARED_STARTER_TEXTS.includes(t))) expect(list.entries.map(e => e.text)).not.toContain(t)
    // "unidentified" is in both games' starters: it was PoE 1's copy all along, and comes over once.
    expect(list.entries.filter(e => e.text === 'unidentified')).toHaveLength(1)
    // Hotkey, folder and the list's own settings come over.
    expect(list.entries.find(e => e.name === 'Kalguuran logbooks')).toMatchObject({ id: 90, hotkey: 'Ctrl + 1', category: 'Logbooks' })
    expect(list.folders).toEqual(['Logbooks'])
    expect(list.sortBy).toBe('name')
    // The PoE 2 starters are already there: not added a second time.
    expect(list.starters).toBe(true)
    expect(addPoe2Starters(list)).toBe(false)
    expect(list.entries.filter(e => e.text === POE2_STARTERS[0].text)).toHaveLength(1)
    // PoE 1's list is exactly as it was (only the new `poe2` key is added).
    const poe1 = { ...w }
    delete poe1.poe2
    expect(JSON.stringify(poe1)).toBe(poe1Before)
  })

  it('the two games\' copies are separate: an edit in PoE 2 leaves PoE 1\'s entry alone', () => {
    const w = oldPoe2Player()
    const list = gameList(w, true)
    const e = list.entries.find(x => x.name === 'Kalguuran logbooks')!
    e.name = 'Logbooks (PoE 2)'
    e.tags.push('poe2')
    const poe1 = w.entries.find(x => x.id === 90)!
    expect(poe1.name).toBe('Kalguuran logbooks')
    expect(poe1.tags).toEqual(['mine'])
  })

  it('the PoE 2 mark on another library window counts too', () => {
    const first = oldPoe2Player()
    const second = library({ wmId: 4, entries: [...starterEntries(), own(20, 'Second window', '"rune of"', 'Runes')] })
    const list = gameList(second, true, [first, second])
    expect(list.entries.map(e => e.name)).toEqual(['Unidentified', 'Second window'])
    expect(list.starters).toBe(true)
  })

  it('the strings both games\' starters share are listed', () => {
    const poe2 = new Set(POE2_STARTERS.map(s => s.text))
    expect(POE1_TEXTS.filter(t => poe2.has(t))).toEqual([...SHARED_STARTER_TEXTS])
  })

  it('PoE 1\'s Maps starter from before 3.30 counts as a starter', () => {
    expect(isPoe1Starter({ text: '"tity: \\+([89]\\d|\\d{3})%"' })).toBe(true)
    expect(isPoe1Starter({ text: '"tier 1[56]"' })).toBe(false)
    const w = library({ poe2Starters: true, entries: [own(1, 'Quantity 80%+', '"tity: \\+([89]\\d|\\d{3})%"', 'Maps')] })
    expect(newPoe2List(w).entries).toEqual([])
  })

  it('is made once, from the raw widget, so a computed reading it stays clean', () => {
    const w = reactive(library())
    const c = computed(() => gameList(w, true).entries.length)
    expect(c.value).toBe(0)
    const made = w.poe2
    expect(gameList(w, true)).toBe(made)
  })
})

// A stand-in page: just what the reading scripts look at.
function fakePage (box: { cls: string[], text: string, hidden?: string } | null, heading: string, path: string): unknown {
  const el = (text: string, cls: string[] = [], kids: Record<string, unknown> = {}) => ({
    textContent: text,
    classList: { contains: (c: string) => cls.includes(c) },
    querySelector: (sel: string) => kids[sel] ?? null
  })
  const result = box
    ? el(box.text, box.cls, box.hidden != null ? { '.rrb-result-hidden': el(box.hidden) } : {})
    : null
  const document = { querySelector: (sel: string) => sel === '.rrb-result-text' ? result : sel === 'h1.page-header' ? el(heading) : null }
  // eslint-disable-next-line no-new-func
  return (js: string) => asResult(new Function('document', 'location', `return ${js}`)(document, { pathname: path }))
}

describe('Generate on poe.re: poe2.re in PoE 2', () => {
  it('opens the game\'s own site', () => {
    expect(poeReUrl(false)).toBe(POE_RE_URL)
    expect(poeReUrl(true)).toBe(POE2_RE_URL)
    expect(POE2_RE_URL).toBe('https://poe2.re/')
    expect(poeReSite(false)).toBe('poe.re')
    expect(poeReSite(true)).toBe('poe2.re')
    expect(readResultJs(false)).toBe(READ_RESULT_JS)
    expect(readResultJs(true)).toBe(POE2_READ_RESULT_JS)
  })

  it('reads poe2.re\'s result box (the same .rrb-result-text as poe.re)', () => {
    // poe2.re's Waystone page, a string built: <div class="rrb-result-text">…</div>, <h1 class="page-header">Waystone Regex</h1>.
    const read = fakePage({ cls: ['rrb-result-text'], text: '"tier 1[56]" "ze: .([3-9]\\d|\\d{3})%"' }, 'Waystone Regex', '/waystone') as (js: string) => ReturnType<typeof asResult>
    expect(read(POE2_READ_RESULT_JS)).toEqual({ found: true, text: '"tier 1[56]" "ze: .([3-9]\\d|\\d{3})%"', page: 'Waystone Regex', path: '/waystone' })
    // PoE 1's reading, unchanged, gets the same from a box like this.
    expect(read(READ_RESULT_JS).text).toBe('"tier 1[56]" "ze: .([3-9]\\d|\\d{3})%"')
  })

  it('while poe2.re is still working the string out, reads the string and not the spinner', () => {
    const read = fakePage({ cls: ['rrb-result-text', 'rrb-result-loading'], text: '"tier 1[56]"Loading…', hidden: '"tier 1[56]"' }, 'Tablet Regex', '/tablet') as (js: string) => ReturnType<typeof asResult>
    expect(read(POE2_READ_RESULT_JS).text).toBe('"tier 1[56]"')
  })

  it('no box: not found, so the window falls back to the clipboard', () => {
    const read = fakePage(null, '', '/') as (js: string) => ReturnType<typeof asResult>
    expect(read(POE2_READ_RESULT_JS)).toEqual({ found: false, text: '', page: '', path: '/' })
  })

  it('files a poe2.re string beside PoE 2\'s starters; PoE 1\'s folders are unchanged', () => {
    expect(categoryFor('/waystone', true)).toBe('PoE 2/Waystones')
    expect(categoryFor('/tablet', true)).toBe('PoE 2/Tablets')
    expect(categoryFor('/relic', true)).toBe('PoE 2/Relics')
    expect(categoryFor('/vendor', true)).toBe('PoE 2/Vendor')
    expect(categoryFor('/item', true)).toBe('PoE 2/Items')
    expect(categoryFor('/favorites', true)).toBe('PoE 2')
    expect(suggestName('Waystone Regex', '/waystone', true)).toBe('Waystone')
    expect(suggestName('', '/relic', true)).toBe('Relics')
    // PoE 1 as before.
    expect(categoryFor('/maps')).toBe('Maps')
    expect(categoryFor('/nope')).toBe('poe.re')
    expect(suggestName('', '/maps')).toBe('Maps')
  })
})
