// The game's items, stats and texts, as every tool of the app looks them up.
// One game and one language at a time. The lookups are replaced whole when other
// data takes over, so a tool that keeps something made from them can tell by the
// lookup itself that it's out of date.
import type { DropEntry, Stat, TranslationDict } from './interfaces'
import { buildItemIndexes, buildStatIndexes } from './build-indexes.mjs'
import { itemLookups, type ItemLookups } from './items'
import { statLookups, type StatLookups } from './stats'
import { loadShippedArt } from './item-art'

export * from './interfaces'
export { useArtFallback } from './item-art'

// Set before init by web/woke/game.ts (WOKEPOET-731).
let DATA_GAME: 'poe1' | 'poe2' = 'poe1'
export function useGameData (game: 'poe1' | 'poe2') { DATA_GAME = game }
export const isPoe2Data = () => DATA_GAME === 'poe2'

export let CLIENT_STRINGS: TranslationDict
/** The English texts, whatever language the game is in. */
export let CLIENT_STRINGS_REF: TranslationDict
export let ITEM_DROP: DropEntry[]
export let APP_PATRONS: Array<{ from: string, months: number, style: number }>

export let ITEM_BY_TRANSLATED: ItemLookups['ITEM_BY_TRANSLATED'] = () => undefined
export let ITEM_BY_REF: ItemLookups['ITEM_BY_REF'] = () => undefined
export let ITEMS_ITERATOR: ItemLookups['ITEMS_ITERATOR'] = function * () {}
export let ALTQ_GEM_NAMES: ItemLookups['ALTQ_GEM_NAMES'] = () => []
export let REPLICA_UNIQUE_NAMES: ItemLookups['REPLICA_UNIQUE_NAMES'] = () => []

export let STAT_BY_MATCH_STR: StatLookups['STAT_BY_MATCH_STR'] = () => undefined
export let STAT_BY_MATCH_STR_V2: StatLookups['STAT_BY_MATCH_STR_V2'] = () => undefined
export let STAT_BY_REF_V2: StatLookups['STAT_BY_REF_V2'] = () => undefined
export let STATS_ITERATOR: StatLookups['STATS_ITERATOR'] = function * () {}

function useItems (lookups: ItemLookups) {
  ({ ITEM_BY_TRANSLATED, ITEM_BY_REF, ITEMS_ITERATOR, ALTQ_GEM_NAMES, REPLICA_UNIQUE_NAMES } = lookups)
}

function useStats (lookups: StatLookups) {
  ({ STAT_BY_MATCH_STR, STAT_BY_MATCH_STR_V2, STAT_BY_REF_V2, STATS_ITERATOR } = lookups)
}

export function pseudoStatByRef (ref: string): Stat | undefined {
  const found = STAT_BY_REF_V2(ref)
  if (!found) return undefined
  if ('stats' in found) return found.stats.find(stat => stat.ref === ref && 'pseudo' in stat.trade.ids)
  // PoE 2's data has no pseudo stats: a plain stat of the same wording ("#%
  // increased Fire Damage") isn't one, and taking it folded the item's own mods
  // into a filter with no trade id, so they left the price check.
  return isPoe2Data() && !('pseudo' in found.trade.ids) ? undefined : found
}

// Every stat the code names, so that one the data no longer has shows at the
// app's start (and in the tests), not as a search that silently lacks it.
const named = new Set<string>()
const checked = new Set<string>()
export function stat (ref: string) {
  if (!checked.has(ref)) named.add(ref)
  return ref
}

// @throws when the data lacks one of these
function checkStats (refs: Iterable<string>, byRef: StatLookups['STAT_BY_REF_V2'], lang: string) {
  for (const ref of refs) {
    const found = byRef(ref)
    if (!found) throw new Error(`Cannot find stat: ${ref}`)
    // Other languages can have other stats under the same text.
    if (lang === 'en' && 'stats' in found && found.stats.some(stat => stat.ref !== ref)) {
      throw new Error(`Some stats have different ref text: ${ref}`)
    }
  }
}

export async function init (lang: string) {
  await Promise.all([
    loadTexts('en').then(texts => { CLIENT_STRINGS_REF = texts }),
    // PoE 1's drop groups. PoE 2 has none: its names can be the same (its
    // Headhunter read as The Doctor's reward).
    isPoe2Data() ? (ITEM_DROP = []) : loadJson<DropEntry[]>('item-drop.json').then(groups => { ITEM_DROP = groups }),
    loadJson<typeof APP_PATRONS>('patrons.json').then(patrons => { APP_PATRONS = patrons }),
    loadForLang(lang)
  ])

  if (isPoe2Data()) {
    // PoE 2's data lacks many of PoE 1's stats that code names up front; the
    // tools using them are hidden there, so a missing one is only logged.
    const missing = Array.from(named).filter(ref => !STAT_BY_REF_V2(ref))
    if (missing.length) console.info(`[data] PoE 2 data lacks ${missing.length} PoE 1 stats`)
  } else {
    checkStats(named, STAT_BY_REF_V2, lang)
  }
  for (const ref of named) checked.add(ref)
  named.clear()
}

export async function loadForLang (lang: string) {
  const dir = langDir(lang)
  await Promise.all([
    loadTexts(lang).then(texts => { CLIENT_STRINGS = texts }),
    Promise.all([
      loadFile(`${dir}/items.ndjson`).then(async r => await r.text()),
      loadTable(`${dir}/items-name.index.bin`),
      loadTable(`${dir}/items-ref.index.bin`),
      isPoe2Data() ? loadShippedArt() : undefined
    ]).then(([ndjson, names, refNames]) => { useItems(itemLookups(ndjson, names, refNames, isPoe2Data())) }),
    Promise.all([
      loadFile(`${dir}/stats.ndjson`).then(async r => await r.text()),
      loadTable(`${dir}/stats-ref.index.bin`),
      loadTable(`${dir}/stats-matcher.index.bin`)
    ]).then(([ndjson, refs, matchers]) => { useStats(statLookups(ndjson, refs, matchers)) })
  ])
}

// PoE 2's data is our own build, English only.
const langDir = (lang: string) => isPoe2Data() ? 'poe2/en' : lang

const loadFile = async (file: string) => await fetch(`${import.meta.env.BASE_URL}data/${file}`)
const loadJson = async <T>(file: string) => await (await loadFile(file)).json() as T
const loadTable = async (file: string) => new Uint32Array(await (await loadFile(file)).arrayBuffer())
async function loadTexts (lang: string): Promise<TranslationDict> {
  const module = await import(/* @vite-ignore */`${import.meta.env.BASE_URL}data/${langDir(lang)}/client_strings.js`)
  return module.default
}

/**
 * Item and stat data the app downloaded, in place of what it's using.
 * @throws when it doesn't pass the checks the app's own data does; then nothing changes
 */
export function useLiveData (lang: string, itemsText: string, statsText: string) {
  if (!itemsText || !statsText) throw new Error('Empty data')
  const itemTables = buildItemIndexes(itemsText)
  const statTables = buildStatIndexes(statsText)
  const items = itemLookups(itemsText, itemTables.names, itemTables.refNames, isPoe2Data())
  const stats = statLookups(statsText, statTables.refs, statTables.matchers)

  const hasItem = (name: string) => Boolean(items.ITEM_BY_REF('ITEM', name)?.length)
  if (isPoe2Data()) {
    // PoE 2 lacks many of the named stats (see init), and a patch can reword
    // some: it's the wrong or a broken file when most of those it had are gone.
    const had = Array.from(checked).filter(ref => STAT_BY_REF_V2(ref))
    if (had.filter(ref => stats.STAT_BY_REF_V2(ref)).length < had.length / 2) throw new Error('Most stats are missing')
    if (!hasItem('Divine Orb')) throw new Error('Cannot find item: Divine Orb')
    if (hasItem('Map')) throw new Error('This is PoE 1 data')
  } else {
    checkStats([...checked, ...named], stats.STAT_BY_REF_V2, lang)
    // The price check relies on this one being there.
    if (!hasItem('Map')) throw new Error('Cannot find item: Map')
  }

  useItems(items)
  useStats(stats)
}
