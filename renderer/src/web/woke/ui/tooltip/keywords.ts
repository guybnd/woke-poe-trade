// The game's keywords: the underlined words in its tooltips ("Hits",
// "Onslaught") and the tooltip each opens. From the game's own files
// (scripts/build-keywords.mjs): public/data/tips/keywords.json for PoE 1,
// public/data/poe2/keywords.json for PoE 2. Our item data has lost the game's
// "[Hit|Hits]" markup, so a line is underlined where it has a phrase the game
// links (the file lists only phrases the game links at least a quarter of the
// times it writes them). Text that still has the markup keeps its own links.
// Loaded on the first tooltip.
import { shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { liveJson } from '../../app/live-json'

export interface KeywordFile {
  v?: string
  k: Record<string, [term: string, definition: string]>
  p: Array<[phrase: string, id: string]>
}

/** A piece of text, and the keyword it links, if any. */
export interface KeywordPiece { text: string, kw?: string }

export interface Keywords {
  /** The term and definition (with its own links) of a keyword. */
  entry: (id: string) => { term: string, definition: string } | null
  /** A text split where it names keywords. */
  split: (text: string) => KeywordPiece[]
  /** Every keyword, with the phrases that link to it (Ctrl+Space's keyword search). */
  all: () => KeywordInfo[]
}

export interface KeywordInfo { id: string, term: string, definition: string, phrases: string[] }

const MARKUP = /\[([^\]|\n]+)(?:\|([^\]\n]+))?\]/g
const escape = (s: string) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')

export function keywordsFrom (file: KeywordFile): Keywords {
  const byPhrase = new Map(file.p)
  // Longest first, so "Critical Hit" wins over "Hit". Not inside a word or a
  // hyphenated one ("Hit-based").
  const phrases = [...byPhrase.keys()].sort((a, b) => b.length - a.length)
  const match = phrases.length ? new RegExp(`(?<![\\w'-])(?:${phrases.map(escape).join('|')})(?![\\w'-])`, 'g') : null
  const entry = (id: string) => {
    const k = Object.prototype.hasOwnProperty.call(file.k, id) ? file.k[id] : undefined
    return k ? { term: k[0], definition: k[1] } : null
  }
  const plain = (text: string): KeywordPiece[] => {
    if (!match || !text) return text ? [{ text }] : []
    const out: KeywordPiece[] = []
    let last = 0
    for (const m of text.matchAll(match)) {
      const at = m.index ?? 0
      if (at > last) out.push({ text: text.slice(last, at) })
      out.push({ text: m[0], kw: byPhrase.get(m[0]) })
      last = at + m[0].length
    }
    if (last < text.length) out.push({ text: text.slice(last) })
    return out
  }
  const split = (text: string): KeywordPiece[] => {
    // The game's own links, where the text kept them; the rest by phrase.
    if (!text.includes('[')) return plain(text)
    const out: KeywordPiece[] = []
    let last = 0
    for (const m of text.matchAll(MARKUP)) {
      const at = m.index ?? 0
      out.push(...plain(text.slice(last, at)))
      const id = m[1].trim()
      const shown = (m[2] ?? m[1]).trim()
      out.push(entry(id) ? { text: shown, kw: id } : { text: shown })
      last = at + m[0].length
    }
    out.push(...plain(text.slice(last)))
    return out
  }
  let list: KeywordInfo[] | null = null
  const all = () => {
    if (!list) {
      const phrasesOf = new Map<string, string[]>()
      for (const [phrase, id] of file.p) phrasesOf.set(id, [...phrasesOf.get(id) ?? [], phrase])
      list = Object.entries(file.k).map(([id, [term, definition]]) => ({ id, term, definition, phrases: phrasesOf.get(id) ?? [] }))
    }
    return list
  }
  return { entry, split, all }
}

const NONE: Keywords = { entry: () => null, split: text => text ? [{ text }] : [], all: () => [] }

/** The keywords of the game the data is for, once loaded; none until then. */
export const keywords = shallowRef<Keywords>(NONE)

let asked: string | null = null
let loadedFile: string | null = null
const fileForGame = () => isPoe2Data() ? 'poe2/keywords.json' : 'tips/keywords.json'
const reader = liveJson(fileForGame, keywordsFrom, {
  use: (kw) => { loadedFile = asked; keywords.value = kw },
  failed: (e) => { console.warn('[tip] keywords', e); asked = null },
  // Read again at once, the old ones kept until then: an open tooltip follows.
  changed: (was) => { asked = null; if (was) loadKeywords() }
})
/** The running game's keywords, or null while they load (right after a game
 * switch the ref still holds the other game's). Starts the load. */
export function gameKeywords (): Keywords | null {
  loadKeywords()
  const kw = keywords.value
  return loadedFile === fileForGame() ? kw : null
}
/** Loads the game's keywords (once per game); a failed load leaves none. */
export function loadKeywords (): void {
  const file = fileForGame()
  if (asked === file) return
  asked = file
  // The other game's, read or still reading, no longer counts.
  reader.forget()
  reader.load().catch(() => {})
}

/** Keywords for buffs and conditions, drawn in gold (Guy's tooltip colour
 * picks, 2026-12-19). Ailments take their element's colour through their
 * words (element-words.ts); other keywords keep the plain underline. Ids of
 * both games' files. */
export const BUFFS: ReadonlySet<string> = new Set([
  'Onslaught', 'ArcaneSurge', 'Tailwind', 'Rage', 'Lucky', 'Unlucky', 'LowLife',
  'Surge', 'StormSurge', 'Empowered', 'EmpoweredSpell', 'Intangibility', 'Toughness'
])
