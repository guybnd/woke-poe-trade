// Quest item lookup: what a quest item does, where it comes from, its quest
// and act, in both games. The price check shows the card for a quest item
// (QuestItemCheck.vue); Ctrl+Space finds them by name (lookups/quest-items.ts
// in PoE 1, search/poe2/quest-items.ts in PoE 2). Data: data/quest-items.json
// and data/poe2/quest-items.json, built by scripts/build-quest-items.mjs from
// the game files, with the wikis' drop line ("from").
import { shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { matchRank } from '../search/search'
import type { Lookup, LookupCard, LookupRow, LookupSection } from '../search/lookups/types'
import type { TipModel } from '../ui/tooltip/tip-content'
import type { LookupTip } from '../ui/tooltip/tooltip'

export interface QuestWay {
  // "Act 3", "Interlude"
  act?: string
  quest?: string
  // The wiki's drop line.
  from?: string
  // Quest log steps that name the item, from the game.
  log?: string[]
}

export interface QuestItem {
  name: string
  flavour?: string
  // What it gives ("Grants +10% to Cold Resistance").
  does?: string
  // How it's used ("Right-click to drink it.").
  use?: string
  art?: string
  w?: number
  h?: number
  ways?: QuestWay[]
}

export interface QuestItemsFile { patch: string, items: QuestItem[] }

export interface QuestTable { byName: Map<string, QuestItem>, items: QuestItem[] }

export function questTable (file: QuestItemsFile): QuestTable {
  return { items: file.items, byName: new Map(file.items.map(i => [i.name.toLowerCase(), i])) }
}

// ---- loading: one file per game, read on first use ----

export const questTables = { poe1: shallowRef<QuestTable | null>(null), poe2: shallowRef<QuestTable | null>(null) }
const jobs: Partial<Record<'poe1' | 'poe2', Promise<QuestTable>>> = {}
onSharedDataChange(() => { delete jobs.poe1; delete jobs.poe2; questTables.poe1.value = null; questTables.poe2.value = null })

const gameNow = () => isPoe2Data() ? 'poe2' : 'poe1'

/** The current game's quest items; one read for every caller, a failed one tried again next time. */
export function loadQuestItems (game: 'poe1' | 'poe2' = gameNow()): Promise<QuestTable> {
  let job = jobs[game]
  if (!job) {
    const mine: Promise<QuestTable> = fetch(dataFileUrl(game === 'poe2' ? 'poe2/quest-items.json' : 'quest-items.json'))
      .then(r => { if (!r.ok) throw new Error(`quest-items.json: HTTP ${r.status}`); return r.json() as Promise<QuestItemsFile> })
      .then(f => { const t = questTable(f); if (jobs[game] === mine) questTables[game].value = t; return t })
      .catch((e: unknown) => { if (jobs[game] === mine) jobs[game] = undefined; throw e })
    jobs[game] = mine
    job = mine
  }
  return job
}

export function findQuestItem (table: QuestTable | null, name: string): QuestItem | null {
  return table?.byName.get(name.trim().toLowerCase()) ?? null
}

/**
 * What the price check shows for a quest item: grey lines while the file
 * loads, an error with Try again when the read failed, its card, or the card
 * head with "No notes yet" when the file (read fine) doesn't have it. A failed
 * read is never shown as "no notes".
 */
export type QuestView = 'loading' | 'failed' | 'card' | 'no-notes'

export function questView (table: QuestTable | null, failed: boolean, name: string): QuestView {
  if (table) return findQuestItem(table, name) ? 'card' : 'no-notes'
  return failed ? 'failed' : 'loading'
}

// The copied item's name: quest-name.ts.
export { questItemName } from './quest-name'

// ---- the card ----

/** The item as the game's tooltip shows it: name, flavour, art. */
export function questTipModel (q: QuestItem): TipModel {
  const sections: TipModel['sections'] = []
  if (q.flavour) sections.push(q.flavour.split('\n').map(t => [{ text: t, tone: 'flavour' as const }]))
  return { name: q.name, frame: 'quest', sections, ...(q.art ? { art: q.art } : {}) }
}

export function questTip (q: QuestItem): LookupTip {
  return { kind: 'lookup', model: questTipModel(q), market: null }
}

/** "Act 3 · Ancient Vows" */
function wayHead (w: QuestWay): string {
  return [w.act, w.quest].filter(Boolean).join(' · ')
}

/** A line under the result's name: its act(s), or what it gives. */
export function questSub (q: QuestItem): string {
  const acts = [...new Set((q.ways ?? []).map(w => w.act).filter(Boolean))]
  if (acts.length > 2) return `${acts[0]} to ${acts[acts.length - 1]} · ${q.ways!.length} sources`
  if (acts.length) return acts.join(', ')
  return q.does ?? 'Quest item'
}

export function questSections (q: QuestItem): LookupSection[] {
  const out: LookupSection[] = [{ tip: questTipModel(q) }]
  const facts: LookupRow[] = []
  if (q.does) facts.push({ label: 'Does', value: q.does })
  if (q.use) facts.push({ label: 'Use', value: q.use })
  if (facts.length) out.push({ rows: facts })
  const ways = q.ways ?? []
  if (ways.length === 1) {
    const w = ways[0]
    const rows: LookupRow[] = []
    if (w.from) rows.push({ label: 'Where from', value: w.from })
    if (w.act || w.quest) rows.push({ label: w.quest ? 'Quest' : 'Act', value: wayHead(w) })
    if (rows.length) out.push({ rows })
    if (w.log?.length) out.push({ label: 'Quest log', text: w.log })
  } else if (ways.length > 1 && ways.every(w => !w.quest && !w.from && !w.log)) {
    // Only acts (Book of Skill: one per act): one row that lists them.
    out.push({ rows: [{ label: 'Acts', value: ways.map(w => w.act?.replace(/^Act /, '') ?? '?').join(', ') }] })
  } else if (ways.length > 1) {
    // Several of one name (twelve Books of Specialisation): one row each.
    out.push({ label: 'Where from', rows: ways.map(w => ({ label: wayHead(w) || 'Elsewhere', value: w.from ?? w.log?.[0] ?? '' })) })
  }
  if (q.ways?.some(w => w.from)) out.push({ text: ['Where from: the PoE wiki. The rest: the game files.'] })
  return out
}

export function questCard (q: QuestItem): LookupCard {
  return {
    id: `quest-item:${q.name}`,
    group: 'Quest items',
    name: q.name,
    sub: questSub(q),
    icon: q.art ?? 'fas fa-scroll',
    tip: { name: q.name, content: questTip(q) },
    sections: questSections(q),
    actions: [{ label: 'Copy name', copy: q.name }]
  }
}

// ---- Ctrl+Space ----

const QUEST_WORD = /^quest(\s+items?)?\b\s*/i

/** Quest items by name; "quest <words>" lists only them. Short queries wait for 3 letters. */
export function questItemLookup (table: QuestTable | null): Lookup {
  return (query) => {
    if (!table) return []
    let q = query.trim()
    const asked = QUEST_WORD.exec(q)
    if (asked) q = q.slice(asked[0].length)
    if (q.length < 3) return []
    return table.items
      .map(i => ({ i, r: matchRank(i.name, q) }))
      .filter(x => x.r >= 0)
      .sort((a, b) => a.r - b.r || a.i.name.length - b.i.name.length)
      .slice(0, asked ? 12 : 4)
      .map(x => questCard(x.i))
  }
}
