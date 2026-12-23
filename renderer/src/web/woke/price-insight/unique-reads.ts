// Your own searches of uniques that price one version of them (unique-premiums.ts
// classifySearch): kept on this PC as a file (woke-docs/unique-premiums), the
// latest per unique, league, game and version. They fill in the multipliers
// poe.ninja has no row for (corrupted, foil, PoE 2's sockets).

import { docStore } from '../shared/doc-store'
import type { OwnRead } from './unique-premiums'

const MAX_READS = 1500
// Older reads go when the file is written.
const KEEP_MS = 14 * 24 * 60 * 60 * 1000

function valid (v: unknown): OwnRead[] {
  return Array.isArray(v)
    ? v.filter(r => r && typeof r.name === 'string' && typeof r.tag === 'string' && typeof r.fair === 'number' && typeof r.ts === 'number')
    : []
}

// One file for both games: each read says its game (`g`).
const store = docStore<OwnRead[]>({ collection: () => 'unique-premiums', key: 'reads', parse: valid, empty: () => [] })
export const uniqueReads = store.value
export const loadUniqueReads = () => store.load()

const sameVersion = (a: OwnRead, b: OwnRead) =>
  a.g === b.g && a.league === b.league && a.name === b.name && a.tag === b.tag && a.s === b.s

export function addUniqueRead (read: OwnRead, now = Date.now()) {
  store.update(list => {
    const last = list.find(o => sameVersion(o, read))
    if (last && last.ts === read.ts && last.fair === read.fair && last.n === read.n) return list
    return [...list.filter(o => !sameVersion(o, read)), read].filter(r => now - r.ts < KEEP_MS).slice(-MAX_READS)
  }).catch(() => {})
}

/** Reads of one unique in one league and game. */
export function readsOf (name: string, league: string, game: 'poe1' | 'poe2', list = uniqueReads.value): OwnRead[] {
  const g = game === 'poe2' ? 'poe2' : undefined
  return list.filter(r => r.name === name && r.league === league && r.g === g)
}
