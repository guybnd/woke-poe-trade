// A Thread type's art and colour edge (pick atlthreads A): the mechanic's icon
// (Breach Ring, Ritual Splinter...) until poe.ninja lists Thread items with
// their own art, framed in the mechanic's colour. PoE 1 only (3.30 Threads).
import { THREAD_TYPES } from './strategies'

export interface ThreadArt {
  // A mechanic id for WIcon (ui/game-icons.ts MECHANIC_ICONS), or an item name.
  mechanic?: string
  item?: string
  fa: string
  edge: string
}

const ART: Record<string, ThreadArt> = {
  Breach: { mechanic: 'breach', fa: 'fas fa-hand-paper', edge: '#b05cff' },
  Ritual: { mechanic: 'ritual', fa: 'fas fa-circle-notch', edge: '#d0403a' },
  Ultimatum: { mechanic: 'ultimatum', fa: 'fas fa-dungeon', edge: '#d6b25a' },
  Expedition: { mechanic: 'expedition', fa: 'fas fa-compass', edge: '#e0a43a' },
  Incursion: { mechanic: 'incursion', fa: 'fas fa-dungeon', edge: '#5fb2a8' },
  Abyss: { item: 'Abyss Scarab', fa: 'fas fa-eye', edge: '#6fb04a' },
  Bestiary: { mechanic: 'bestiary', fa: 'fas fa-paw', edge: '#e06a3a' },
  Blight: { mechanic: 'blight', fa: 'fas fa-tint', edge: '#5fb04a' },
  Betrayal: { mechanic: 'betrayal', fa: 'fas fa-user-secret', edge: '#8a9ad8' },
  Legion: { mechanic: 'legion', fa: 'fas fa-shield-alt', edge: '#c49a52' }
}

const NONE: ThreadArt = { fa: 'fas fa-circle', edge: 'var(--w-frame, var(--w-line-strong))' }

export function threadArt (type: string): ThreadArt {
  return ART[type] ?? NONE
}

// Every type has its art (a test checks it, so a new type isn't left grey).
export function typesWithoutArt (): string[] {
  return THREAD_TYPES.filter(t => !ART[t])
}

// The list row's second line (pick atllist A): each Thread type once with its
// count, in the strategy's order. Types with no count drop out.
export function threadCounts (threads: Array<{ type: string, count: number }>): Array<{ type: string, count: number }> {
  const out = new Map<string, number>()
  for (const t of threads) if (t.count > 0) out.set(t.type, (out.get(t.type) ?? 0) + t.count)
  return [...out].map(([type, count]) => ({ type, count }))
}

// A Thread row's hover (pick atlthreads A): the Thread's item tooltip, with
// the count so the price strip gives the sum, and the sum written out.
export function threadTip (t: { type: string, count: number, item: { name: string, chaos: number } | null }, fmt: (chaos: number) => string): { name: string, count: number, note: string } {
  const note = t.item
    ? `${t.count} × ${fmt(t.item.chaos)} = ${fmt(t.item.chaos * t.count)}`
    : `${t.count} per map · no poe.ninja price yet`
  return { name: t.item?.name ?? `${t.type} Thread`, count: t.count, note }
}
