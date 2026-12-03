// Your own searches of uniques that price one version of them (unique-premiums.ts
// classifySearch): kept on this PC as a file (woke-docs/unique-premiums), the
// latest per unique, league, game and version. They fill in the multipliers
// poe.ninja has no row for (corrupted, foil, PoE 2's sockets).

import { shallowRef } from 'vue'
import { hostRequest } from '../shared/host'
import type { OwnRead } from './unique-premiums'

const DOC = { collection: 'unique-premiums', key: 'reads' }
const MAX_READS = 1500
// Older reads go when the file is written.
const KEEP_MS = 14 * 24 * 60 * 60 * 1000

export const uniqueReads = shallowRef<OwnRead[]>([])

function valid (v: unknown): OwnRead[] {
  return Array.isArray(v)
    ? v.filter(r => r && typeof r.name === 'string' && typeof r.tag === 'string' && typeof r.fair === 'number' && typeof r.ts === 'number')
    : []
}

let loading: Promise<void> | null = null
let loaded = false
export function loadUniqueReads (): Promise<void> {
  loading ??= (hostRequest('doc-get', DOC) as Promise<unknown>)
    .then(v => {
      loaded = true
      // Reads made before the file came back stay.
      const have = uniqueReads.value
      uniqueReads.value = have.length ? merge(valid(v), have) : valid(v)
    })
    .catch(() => { loading = null })
  return loading
}

const sameVersion = (a: OwnRead, b: OwnRead) =>
  a.g === b.g && a.league === b.league && a.name === b.name && a.tag === b.tag && a.s === b.s

function merge (list: OwnRead[], add: OwnRead[]): OwnRead[] {
  let out = list
  for (const r of add) out = [...out.filter(o => !sameVersion(o, r)), r]
  return out
}

export function addUniqueRead (read: OwnRead, now = Date.now()) {
  // Never over a file not read yet: it would lose the reads in it.
  if (!loaded) { loadUniqueReads().then(() => { if (loaded) addUniqueRead(read, now) }).catch(() => {}); return }
  const last = uniqueReads.value.find(o => sameVersion(o, read))
  if (last && last.ts === read.ts && last.fair === read.fair && last.n === read.n) return
  const list = merge(uniqueReads.value, [read]).filter(r => now - r.ts < KEEP_MS).slice(-MAX_READS)
  uniqueReads.value = list
  hostRequest('doc-put', { ...DOC, value: list }).catch(() => {})
}

/** Reads of one unique in one league and game. */
export function readsOf (name: string, league: string, game: 'poe1' | 'poe2', list = uniqueReads.value): OwnRead[] {
  const g = game === 'poe2' ? 'poe2' : undefined
  return list.filter(r => r.name === name && r.league === league && r.g === g)
}
