import fnv1a from '@sindresorhus/fnv1a'
import type { BaseType, DropEntry, ShippedStat, Stat, StatGroup, StatOrGroup, StatMatcher, TranslationDict } from './interfaces'
import { buildItemIndexes, buildStatIndexes } from './build-indexes'

export * from './interfaces'

export let ITEM_DROP: DropEntry[]

// woke: PoE 2's item and stat data (our own build, English only) sits in
// data/poe2/en. Set before init by web/woke/game.ts (WOKEPOET-731).
let DATA_GAME: 'poe1' | 'poe2' = 'poe1'
export function useGameData (game: 'poe1' | 'poe2') { DATA_GAME = game }
export const isPoe2Data = () => DATA_GAME === 'poe2'

// woke: art for an item the data has none for ('%NOT_FOUND%'), learned while
// the app runs (PoE 2: web/woke/ui/poe2/listed-art.ts). Every item lookup fills it in.
let ART_FALLBACK: ((ns: BaseType['namespace'], refName: string) => string | undefined) | null = null
export function useArtFallback (fn: typeof ART_FALLBACK) { ART_FALLBACK = fn }
// woke: PoE 2 pictures from the game's files that this app ships
// (public/images/poe2-art, listed in its files.json). Downloaded item data can
// be newer than the app and name pictures it lacks: those count as no art.
const LOCAL_ART_DIR = '/images/poe2-art/'
let LOCAL_ART_FILES: Set<string> | null = null
async function loadLocalArtFiles (): Promise<Set<string>> {
  try {
    const res = await fetch(`${import.meta.env.BASE_URL}images/poe2-art/files.json`)
    return new Set(res.ok ? (await res.json() as string[]).map(f => LOCAL_ART_DIR + f) : [])
  } catch {
    return new Set()
  }
}
function withArt (record: BaseType): BaseType {
  // The game's own picture, shipped with the app (PoE 2 items nobody has listed yet).
  if (record.icon === '%NOT_FOUND%' && record.localArt && LOCAL_ART_FILES?.has(record.localArt)) record.icon = record.localArt
  if (ART_FALLBACK && record.icon === '%NOT_FOUND%') {
    const icon = ART_FALLBACK(record.namespace, record.refName)
    if (icon) record.icon = icon
  }
  // A unique with no art of its own yet (PoE 2 1.0's Agnar) looks like its
  // base until a listing teaches its own; artFromBase keeps it marked as artless.
  if (record.icon === '%NOT_FOUND%' && record.namespace === 'UNIQUE' && record.unique?.base) {
    const base = ITEM_BY_REF('ITEM', record.unique.base)?.find(b => b.icon !== '%NOT_FOUND%')?.icon
    if (base) { record.icon = base; record.artFromBase = true }
  }
  return record
}
const langDir = (language: string) => DATA_GAME === 'poe2' ? 'poe2/en' : language
export let CLIENT_STRINGS: TranslationDict
export let CLIENT_STRINGS_REF: TranslationDict
export let APP_PATRONS: Array<{ from: string, months: number, style: number }>

export let ITEM_BY_TRANSLATED: (ns: BaseType['namespace'], name: string) => BaseType[] | undefined = () => undefined
export let ITEM_BY_REF: (ns: BaseType['namespace'], name: string) => BaseType[] | undefined = () => undefined
export let ITEMS_ITERATOR: (includes: string, andIncludes?: string[]) => Generator<BaseType> = function * () {}

export let ALTQ_GEM_NAMES: () => Generator<string> = function * () {}
export let REPLICA_UNIQUE_NAMES: () => Generator<string> = function * () {}

export let STAT_BY_MATCH_STR: (name: string) => { matcher: StatMatcher, stat: Stat } | undefined = () => undefined
export let STAT_BY_MATCH_STR_V2: (name: string) => StatOrGroup | undefined = () => undefined
export let STAT_BY_REF_V2: (name: string) => StatOrGroup | undefined = () => undefined
export let STATS_ITERATOR: (includes: string, andIncludes?: string[]) => Generator<Stat> = function * () {}

function dataBinarySearch (data: Uint32Array, value: number, rowOffset: number, rowSize: number) {
  let left = 0
  let right = (data.length / rowSize) - 1
  while (left <= right) {
    const mid = Math.floor((left + right) / 2)
    const midValue = data[(mid * rowSize) + rowOffset]
    if (midValue < value) {
      left = mid + 1
    } else if (midValue > value) {
      right = mid - 1
    } else {
      return mid
    }
  }
  return -1
}

function ndjsonFindLines<T> (ndjson: string, read: (line: string) => T = line => JSON.parse(line) as T) {
  // it's preferable that passed `searchString` has good entropy
  return function * (searchString: string, andIncludes: string[] = []): Generator<T> {
    let start = 0
    while (start !== ndjson.length) {
      const matchPos = ndjson.indexOf(searchString, start)
      if (matchPos === -1) break
      // works for first line too (-1 + 1 = 0)
      start = ndjson.lastIndexOf('\n', matchPos) + 1
      const end = ndjson.indexOf('\n', matchPos)
      const jsonLine = ndjson.slice(start, end)
      if (andIncludes.every(str => jsonLine.includes(str))) {
        yield read(jsonLine)
      }
      start = end + 1
    }
  }
}

function itemNamesFromLines (items: Generator<BaseType>) {
  let cached = ''
  return function * (): Generator<string> {
    if (!cached.length) {
      for (const item of items) {
        cached += (item.name + '\n')
      }
    }

    let start = 0
    while (start !== cached.length) {
      const end = cached.indexOf('\n', start)
      yield cached.slice(start, end)
      start = end + 1
    }
  }
}

async function loadItems (language: string) {
  // woke: the three files load side by side (they were fetched one by one).
  const [ndjson, namesBuf, refNamesBuf, artFiles] = await Promise.all([
    fetch(`${import.meta.env.BASE_URL}data/${langDir(language)}/items.ndjson`).then(r => r.text()),
    fetch(`${import.meta.env.BASE_URL}data/${langDir(language)}/items-name.index.bin`).then(r => r.arrayBuffer()),
    fetch(`${import.meta.env.BASE_URL}data/${langDir(language)}/items-ref.index.bin`).then(r => r.arrayBuffer()),
    DATA_GAME === 'poe2' && !LOCAL_ART_FILES ? loadLocalArtFiles() : null
  ])
  if (artFiles?.size) LOCAL_ART_FILES = artFiles
  useItems(ndjson, new Uint32Array(namesBuf), new Uint32Array(refNamesBuf))
}

function useItems (ndjson: string, indexNames: Uint32Array, indexRefNames: Uint32Array) {
  const INDEX_WIDTH = 2

  function commonFind (index: Uint32Array, prop: 'name' | 'refName') {
    return function (ns: BaseType['namespace'], name: string): BaseType[] | undefined {
      let start = dataBinarySearch(index, Number(fnv1a(`${ns}::${name}`, { size: 32 })), 0, INDEX_WIDTH)
      if (start === -1) return undefined
      start = index[start * INDEX_WIDTH + 1]
      const out: BaseType[] = []
      while (start !== ndjson.length) {
        const end = ndjson.indexOf('\n', start)
        const record = withArt(JSON.parse(ndjson.slice(start, end)) as BaseType)
        if (record.namespace === ns && record[prop] === name) {
          out.push(record)
          // woke: PoE 2's data repeats some bases (two Ornate Bucklers with
          // different Evasion); the reader picks the one that fits the copy.
          if (!record.disc && !record.unique && !isPoe2Data()) break
        } else { break }
        start = end + 1
      }
      return out
    }
  }

  ITEM_BY_TRANSLATED = commonFind(indexNames, 'name')
  ITEM_BY_REF = commonFind(indexRefNames, 'refName')
  const lines = ndjsonFindLines<BaseType>(ndjson)
  // woke: a `gone` line (an item the game and the trade site dropped: a removed gem,
  // a pre-1.0 base or unique name, PoE 2's "INCOMPLETE" placeholders) still reads
  // by name (ITEM_BY_REF, ITEM_BY_TRANSLATED), so an old copy parses, but lists
  // and searches never offer it.
  ITEMS_ITERATOR = function * (includes, andIncludes) { for (const r of lines(includes, andIncludes)) if (!r.gone) yield withArt(r) }
  ALTQ_GEM_NAMES = itemNamesFromLines(ITEMS_ITERATOR('altQuality":["Anomalous'))
  REPLICA_UNIQUE_NAMES = itemNamesFromLines(ITEMS_ITERATOR('refName":"Replica'))
}

async function loadStats (language: string) {
  // woke: side by side, as in loadItems.
  const [ndjson, refBuf, matcherBuf] = await Promise.all([
    fetch(`${import.meta.env.BASE_URL}data/${langDir(language)}/stats.ndjson`).then(r => r.text()),
    fetch(`${import.meta.env.BASE_URL}data/${langDir(language)}/stats-ref.index.bin`).then(r => r.arrayBuffer()),
    fetch(`${import.meta.env.BASE_URL}data/${langDir(language)}/stats-matcher.index.bin`).then(r => r.arrayBuffer())
  ])
  useStats(ndjson, new Uint32Array(refBuf), new Uint32Array(matcherBuf))
}

// woke: a stat with this app's values (ShippedStat).
function currentStat (stat: ShippedStat): Stat {
  if (!stat.now) return stat
  const { now: { inverted, ...rest }, ...line } = stat
  return { ...line, ...rest, trade: inverted ? { ...line.trade, inverted } : line.trade }
}

function readStat (line: string): StatOrGroup {
  const read = JSON.parse(line) as ShippedStat | StatGroup
  return 'stats' in read ? { ...read, stats: read.stats.map(currentStat) } : currentStat(read)
}

function useStats (ndjson: string, indexRef: Uint32Array, indexMatcher: Uint32Array) {
  const INDEX_WIDTH = 2

  STAT_BY_REF_V2 = function (ref: string) {
    let start = dataBinarySearch(indexRef, Number(fnv1a(ref, { size: 32 })), 0, INDEX_WIDTH)
    if (start === -1) return undefined
    start = indexRef[start * INDEX_WIDTH + 1]
    const end = ndjson.indexOf('\n', start)
    return readStat(ndjson.slice(start, end))
  }

  STAT_BY_MATCH_STR_V2 = function (matchStr: string) {
    let start = dataBinarySearch(indexMatcher, Number(fnv1a(matchStr, { size: 32 })), 0, INDEX_WIDTH)
    if (start === -1) return undefined
    start = indexMatcher[start * INDEX_WIDTH + 1]
    const end = ndjson.indexOf('\n', start)
    const statOrGroup = readStat(ndjson.slice(start, end))
    const stats = ('stats' in statOrGroup) ? statOrGroup.stats : [statOrGroup]
    if (!stats.some(stat =>
      stat.matchers.some(m => m.string === matchStr || m.advanced === matchStr))
    ) {
      // console.log('fnv1a32 collision')
      return undefined
    }
    return statOrGroup
  }

  STAT_BY_MATCH_STR = function (matchStr: string) {
    const statOrGroup = STAT_BY_MATCH_STR_V2(matchStr)
    if (!statOrGroup) return undefined

    let stat: Stat
    if ('stats' in statOrGroup) {
      const stats = statOrGroup.stats.filter(stat =>
        stat.matchers.some(m => m.string === matchStr || m.advanced === matchStr))
      if (stats.length !== 1) return undefined
      stat = stats[0]
    } else {
      stat = statOrGroup
    }
    const matcher = stat.matchers.find(m =>
      m.string === matchStr || m.advanced === matchStr)!
    return { stat, matcher }
  }

  const _STATS_ITERATOR = ndjsonFindLines(ndjson, readStat)

  STATS_ITERATOR = function * (includes, andIncludes) {
    for (const statOrGroup of _STATS_ITERATOR(includes, andIncludes)) {
      if ('stats' in statOrGroup) {
        for (const stat of statOrGroup.stats) {
          yield stat
        }
      } else {
        yield statOrGroup
      }
    }
  }
}

export function pseudoStatByRef (ref: string): Stat | undefined {
  const statOrGroup = STAT_BY_REF_V2(ref)
  if (statOrGroup != null && 'stats' in statOrGroup) {
    return statOrGroup.stats.find(stat =>
      stat.ref === ref &&
      'pseudo' in stat.trade.ids)
  }
  // woke: PoE 2's data has no pseudo stats: a plain stat of the same wording
  // ("#% increased Fire Damage") isn't one, and taking it folded the item's own
  // mods into a filter with no trade id, so they left the price check.
  if (statOrGroup != null && isPoe2Data() && !('pseudo' in statOrGroup.trade.ids)) return undefined
  return statOrGroup
}

// assertion, to avoid regressions in stats.ndjson
const DELAYED_STAT_VALIDATION = new Set<string>()
// woke: every one checked so far, for checking downloaded data the same way.
const CHECKED_STATS = new Set<string>()
// type StatCheck =
//   | 'ref-match' // text will be used for comparison with other stat refs
//   | 'pseudo-find' // text will only be used in `pseudoStatByRef`
export function stat (text: string) {
  DELAYED_STAT_VALIDATION.add(text)
  return text
}

export async function init (lang: string) {
  // woke: everything loads side by side; it used to be ten requests in a row.
  await Promise.all([
    import(/* @vite-ignore */`${import.meta.env.BASE_URL}data/${langDir('en')}/client_strings.js`).then(m => { CLIENT_STRINGS_REF = m.default }),
    // woke: PoE 1's drop groups; PoE 2 names can be the same (its Headhunter
    // read as The Doctor's reward), so PoE 2 has none.
    DATA_GAME === 'poe2' ? Promise.resolve().then(() => { ITEM_DROP = [] }) : fetch(`${import.meta.env.BASE_URL}data/item-drop.json`).then(r => r.json()).then(d => { ITEM_DROP = d }),
    fetch(`${import.meta.env.BASE_URL}data/patrons.json`).then(r => r.json()).then(d => { APP_PATRONS = d }),
    loadForLang(lang)
  ])

  // woke: PoE 2's data lacks many of PoE 1's stats that code names up front;
  // the tools using them are hidden there, so a missing one is only logged.
  if (DATA_GAME === 'poe2') {
    const missing = [...DELAYED_STAT_VALIDATION].filter(text => !STAT_BY_REF_V2(text))
    if (missing.length) console.info(`[data] PoE 2 data lacks ${missing.length} PoE 1 stats`)
  } else {
    validateStats(DELAYED_STAT_VALIDATION, lang)
  }
  for (const text of DELAYED_STAT_VALIDATION) CHECKED_STATS.add(text)
  DELAYED_STAT_VALIDATION.clear()
}

function validateStats (texts: Iterable<string>, lang: string) {
  for (const text of texts) {
    const statOrGroup = STAT_BY_REF_V2(text)
    if (!statOrGroup) {
      throw new Error(`Cannot find stat: ${text}`)
    }
    if (
      'stats' in statOrGroup &&
      // other languages are allowed to have unrelated stats grouped with our `ref`
      lang === 'en' &&
      statOrGroup.stats.some(stat => stat.ref !== text)
    ) {
      // TODO implement `StatCheck` if this causes error later.
      // This check cannot be delegated to ndjson creation time because only
      // a subset of groups need to adhere to it (that are seen in `stat()`).
      throw new Error(`Some stats have different ref text: ${text}`)
    }
  }
}

// woke: item and stat data the app downloaded, in place of what it's using. It
// has to pass the same checks as bundled data, or nothing changes (it throws).
export function useLiveData (lang: string, items: string, stats: string) {
  if (!items.length || !stats.length) throw new Error('Empty data')
  const itemIndexes = buildItemIndexes(items)
  const statIndexes = buildStatIndexes(stats)
  const before = {
    ITEM_BY_TRANSLATED,
    ITEM_BY_REF,
    ITEMS_ITERATOR,
    ALTQ_GEM_NAMES,
    REPLICA_UNIQUE_NAMES,
    STAT_BY_REF_V2,
    STAT_BY_MATCH_STR_V2,
    STAT_BY_MATCH_STR,
    STATS_ITERATOR
  }
  useItems(items, itemIndexes.names, itemIndexes.refNames)
  useStats(stats, statIndexes.refs, statIndexes.matchers)
  try {
    if (DATA_GAME === 'poe2') {
      // PoE 2 lacks many of these (see init), and a patch can reword some: it's
      // the wrong or a broken file when most of those it had are gone.
      const had = [...CHECKED_STATS].filter(text => before.STAT_BY_REF_V2(text))
      if (had.filter(text => STAT_BY_REF_V2(text)).length < had.length / 2) throw new Error('Most stats are missing')
      if (!ITEM_BY_REF('ITEM', 'Divine Orb')?.length) throw new Error('Cannot find item: Divine Orb')
      if (ITEM_BY_REF('ITEM', 'Map')?.length) throw new Error('This is PoE 1 data')
    } else {
      validateStats([...CHECKED_STATS, ...DELAYED_STAT_VALIDATION], lang)
      // The price check relies on this one being there.
      if (!ITEM_BY_REF('ITEM', 'Map')?.length) throw new Error('Cannot find item: Map')
    }
  } catch (e) {
    ;({
      ITEM_BY_TRANSLATED, ITEM_BY_REF, ITEMS_ITERATOR, ALTQ_GEM_NAMES, REPLICA_UNIQUE_NAMES,
      STAT_BY_REF_V2, STAT_BY_MATCH_STR_V2, STAT_BY_MATCH_STR, STATS_ITERATOR
    } = before)
    throw e
  }
}

export async function loadForLang (lang: string) {
  await Promise.all([
    import(/* @vite-ignore */`${import.meta.env.BASE_URL}data/${langDir(lang)}/client_strings.js`).then(m => { CLIENT_STRINGS = m.default }),
    loadItems(lang),
    loadStats(lang)
  ])
}
