// Keyword search in Ctrl+Space (Guy, 19 Dec): type one of the game's tooltip
// keywords ("onslaught", "blind") and get its card: the game's own definition,
// then everything that mentions it (uniques, mods, gems, passives, other
// keywords). A line mentions a keyword where the tooltip would underline it
// (keywords.ts), so "Blinded" and "Blinds" count for Blind, and a plain word
// that only looks like it doesn't. PoE 1 and PoE 2: each game's palette hands
// in its own keywords and sources. Plain functions, tested without the palette.
import { shallowRef } from 'vue'
import type { KeywordInfo, Keywords } from '../../ui/tooltip/keywords'
import type { Lookup, LookupCard, LookupContext, LookupRow, LookupSection } from './types'

export const KEYWORD_GROUP = 'Keywords'
// Most rows each kind of mention lists.
export const MENTION_LIMIT = 25

/** One thing that may mention keywords: a unique, a mod, a gem, a passive. */
export interface KeywordThing {
  name: string
  lines: readonly string[]
  // Its row shows its item tooltip (a unique, a gem).
  item?: boolean
  // Its row's button searches this (a passive, a keyword).
  search?: string
  // Named like an item but not one: why it has no item tooltip.
  notItem?: string
}

/** A kind of thing: "Uniques", "Mods". `things` gives null while its data loads. */
export interface KeywordSource {
  label: string
  things: () => readonly KeywordThing[] | null
}

const norm = (s: string) => s.trim().toLowerCase().replace(/[’`]/g, "'").replace(/\s+/g, ' ')
// "onslaught", "what is onslaught", "onslaught keyword", "define blind".
const ASK = /^(?:what (?:is|are|does) |define |keyword:? )?(.+?)(?: keywords?| means?| meaning)?\??$/

/** The keywords a search names: the whole search is the keyword or one of its phrases. */
export function keywordsFor (kw: Keywords, query: string): KeywordInfo[] {
  const m = ASK.exec(norm(query))
  if (!m || m[1].length < 3) return []
  const word = m[1]
  const all = kw.all()
  // The term first ("Blind"), then a phrase that links to it ("Blinded").
  const byTerm = all.filter(k => norm(k.term) === word)
  const byPhrase = all.filter(k => !byTerm.includes(k) && k.phrases.some(p => norm(p) === word))
  return [...byTerm, ...byPhrase].slice(0, 2)
}

/** A text with the game's [Id|shown] markup read as the shown words. */
export function plainText (kw: Keywords, text: string): string {
  return kw.split(text).map(p => p.text).join('')
}

interface Mention { thing: KeywordThing, line: string }
const sentences = (text: string) => text.split('\n').flatMap(l => l.split(/(?<=[.!?])\s+(?=[A-Z])/)).map(s => s.trim()).filter(Boolean)
// Each thing list's mentions by keyword id, built once per list and keywords.
const built = new WeakMap<Keywords, WeakMap<readonly KeywordThing[], Map<string, Mention[]>>>()
const perKwOf = (kw: Keywords) => {
  let perKw = built.get(kw)
  if (!perKw) built.set(kw, perKw = new WeakMap())
  return perKw
}
function addMentions (kw: Keywords, thing: KeywordThing, out: Map<string, Mention[]>) {
  const seen = new Set<string>()
  // A row shows the one sentence that names it, not a gem's whole description.
  for (const line of thing.lines.flatMap(sentences)) {
    const pieces = kw.split(line)
    for (const p of pieces) {
      if (!p.kw || seen.has(p.kw)) continue
      seen.add(p.kw)
      const list = out.get(p.kw)
      const m = { thing, line: pieces.map(x => x.text).join('') }
      if (list) list.push(m)
      else out.set(p.kw, [m])
    }
  }
}
export function mentionsOf (kw: Keywords, things: readonly KeywordThing[]): Map<string, Mention[]> {
  const perKw = perKwOf(kw)
  const had = perKw.get(things)
  if (had) return had
  const out = new Map<string, Mention[]>()
  for (const thing of things) addMentions(kw, thing, out)
  perKw.set(things, out)
  return out
}

// The palette builds an index a slice at a time between key presses (all of
// PoE 2's mods take a few hundred ms), and shows "Still loading" until it's
// in; `indexTick` moves when one is done, so the results follow.
export const indexTick = shallowRef(0)
const SLICE = 200
const pending = new WeakMap<Keywords, WeakSet<readonly KeywordThing[]>>()
export function mentionsLater (kw: Keywords, things: readonly KeywordThing[]): Map<string, Mention[]> | null {
  // Read the tick, so the results run again once an index is in.
  if (indexTick.value < 0) return null
  const perKw = perKwOf(kw)
  const had = perKw.get(things)
  if (had) return had
  let started = pending.get(kw)
  if (!started) pending.set(kw, started = new WeakSet())
  if (started.has(things)) return null
  started.add(things)
  const out = new Map<string, Mention[]>()
  let at = 0
  const step = () => {
    const end = Math.min(at + SLICE, things.length)
    for (; at < end; at++) addMentions(kw, things[at], out)
    if (at < things.length) { setTimeout(step, 0); return }
    perKw.set(things, out)
    indexTick.value++
  }
  setTimeout(step, 0)
  return null
}

function section (label: string, mentions: Mention[], ctx: LookupContext): LookupSection {
  // Items priciest first, the rest by name.
  const price = (m: Mention) => m.thing.item ? ctx.price(m.thing.name) ?? -1 : -1
  const sorted = [...mentions].sort((a, b) => price(b) - price(a) || a.thing.name.localeCompare(b.thing.name))
  const shown = sorted.slice(0, MENTION_LIMIT)
  const rows: LookupRow[] = shown.map(({ thing, line }) => ({
    label: thing.name,
    value: line,
    ...(thing.item ? { item: { name: thing.name } } : {}),
    ...(thing.search ? { action: { label: `Search ${thing.search}`, search: thing.search } } : {}),
    ...(thing.notItem ? { notItem: thing.notItem } : {})
  }))
  const count = mentions.length > shown.length ? `${shown.length} of ${mentions.length}` : `${mentions.length}`
  return { label: `${label} · ${count}`, rows }
}

export function keywordCard (kw: Keywords, k: KeywordInfo, sources: readonly KeywordSource[], ctx: LookupContext, later = false): LookupCard {
  const definition = plainText(kw, k.definition).split(/\n+/).map(s => s.trim()).filter(Boolean)
  const sections: LookupSection[] = [{ text: definition }]
  const loading: string[] = []
  let total = 0
  for (const src of sources) {
    const things = src.things()
    const index = things && (later ? mentionsLater(kw, things) : mentionsOf(kw, things))
    if (!index) { loading.push(src.label.toLowerCase()); continue }
    const list = (index.get(k.id) ?? []).filter(m => m.thing.name !== k.term)
    if (!list.length) continue
    total += list.length
    sections.push(section(src.label, list, ctx))
  }
  if (loading.length) sections.push({ text: [`Still loading: ${loading.join(', ')}.`] })
  else if (!total) sections.push({ text: ['Nothing else mentions it.'] })
  return {
    id: `keyword:${k.id}`,
    group: KEYWORD_GROUP,
    name: k.term,
    sub: total ? `Keyword · ${total} mention${total === 1 ? '' : 's'}` : 'Keyword',
    icon: 'fas fa-book-open',
    notItem: 'a game keyword, not an item',
    sections,
    actions: []
  }
}

/** The keyword cards for a search. `sources` are only read once a keyword
 * matched. `later`: build each source's index between key presses (the palette). */
export function keywordLookup (kw: Keywords, sources: () => readonly KeywordSource[], later = false): Lookup {
  return (query, ctx) => {
    const hits = keywordsFor(kw, query)
    if (!hits.length) return []
    const list = sources()
    return hits.map(k => keywordCard(kw, k, list, ctx, later))
  }
}

/** The other keywords whose definitions mention one: a source of their own. */
const kwThings = new WeakMap<Keywords, KeywordThing[]>()
/** `isItem`: a keyword named like an item (PoE 2's Gelid Fangs, a skill and its
 * gem) shows that item's tooltip. */
export function keywordThings (kw: Keywords, isItem: (name: string) => boolean = () => false): KeywordThing[] {
  let list = kwThings.get(kw)
  if (!list) kwThings.set(kw, list = kw.all().map(k => ({ name: k.term, lines: [k.definition], search: k.term, ...(isItem(k.term) ? { item: true } : { notItem: 'a game keyword, not an item' }) })))
  return list
}

/** The craft mods as things, each wording once with the kinds of gear that roll it. */
export function modThings (kinds: ReadonlyArray<{ kind: string, texts: Iterable<string> }>): KeywordThing[] {
  // "+(30-39) to maximum Life" and "+(40-49) to maximum Life" are one wording.
  const shape = (t: string) => t.replace(/\(?-?\d+(?:\.\d+)?(?:-\d+(?:\.\d+)?)?\)?/g, '#')
  const byShape = new Map<string, { text: string, kinds: Set<string> }>()
  for (const { kind, texts } of kinds) {
    for (const text of texts) {
      const key = shape(text)
      const had = byShape.get(key)
      if (had) had.kinds.add(kind)
      else byShape.set(key, { text, kinds: new Set([kind]) })
    }
  }
  return [...byShape.values()].map(({ text, kinds }) => {
    const list = [...kinds].sort()
    return { name: list.length > 3 ? `${list.slice(0, 3).join(', ')} +${list.length - 3}` : list.join(', '), lines: text.split('\n') }
  })
}
