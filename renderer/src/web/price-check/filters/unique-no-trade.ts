// A unique's explicit line the parser can't read shows plain ("no trade
// filter") only when it is on the shipped list of unique lines the trade site
// has no stat for (bug hunt 13 Dec, pick A). Everything else keeps the orange
// "Not recognized modifier" warning: a patch rewording, a copy we read wrong,
// a Foulborn mutated line. Before, every unread unique line went plain, so a
// real gap in the stat data looked harmless.
//
// The lists are data/unique-no-trade.json (PoE 1) and data/poe2/unique-no-trade.json,
// written by test/woke/unique-mod-sweep.test.ts (WRITE_UNIQUE_NO_TRADE=1),
// which also fails when they drift from the game's unique lines. Fetched on
// the first price check that needs one, not at startup.
import { shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { ItemRarity } from '@/parser'
import type { ParsedItem } from '@/parser'
import { ModifierMechanic, ModifierType } from '@/parser/modifiers'

export interface NoTradeFile { built: string, lines: string[] }

// A line with its numbers as # and its roll ranges gone, so any roll of a
// listed line matches: "22(15-30)% increased x" and "17% increased x" are
// both "#% increased x".
export function noTradeKey (text: string): string {
  return text
    .replace(/ — Unscalable Value$/, '')
    .replace(/\(-?[\d.]+--?[\d.]+\)/g, '')
    .replace(/\d+(?:\.\d+)?/g, '#')
    .trim()
}

type Unknown = ParsedItem['unknownModifiers'][number]
// Plain only for a unique's explicit line on the list; never a Foulborn one.
export function isKnownNoTrade (item: Pick<ParsedItem, 'rarity'>, stat: Unknown, list: ReadonlySet<string> | null): boolean {
  if (!list || item.rarity !== ItemRarity.Unique || stat.type !== ModifierType.Explicit) return false
  if (stat.mechanic === ModifierMechanic.Foulborn) return false
  return list.has(noTradeKey(stat.text))
}

const lists = { poe1: shallowRef<ReadonlySet<string> | null>(null), poe2: shallowRef<ReadonlySet<string> | null>(null) }
const loading: Partial<Record<keyof typeof lists, Promise<void>>> = {}
onSharedDataChange(() => { loading.poe1 = undefined; loading.poe2 = undefined })

// The list for the game in use, reactive: null until fetched (lines show
// orange meanwhile). A failed fetch is tried again on the next call.
export function noTradeList (): ReadonlySet<string> | null {
  const game = isPoe2Data() ? 'poe2' : 'poe1'
  if (!loading[game]) {
    loading[game] = fetch(dataFileUrl(game === 'poe2' ? 'poe2/unique-no-trade.json' : 'unique-no-trade.json'))
      .then(r => {
        if (!r.ok) throw new Error(`unique-no-trade.json: HTTP ${r.status}`)
        return r.json() as Promise<NoTradeFile>
      })
      .then(file => { lists[game].value = new Set(file.lines) })
      .catch(() => { loading[game] = undefined })
  }
  return lists[game].value
}
