// The gear facts Ctrl+Space's gear lists read, per game, fetched the first
// time one asks: the Craft tool's mod lists (craft/pool.ts: craft-mods.json in
// PoE 1, poe2/mod-tiers.json in PoE 2), each base's level, weapon numbers and
// implicits (PoE 1: the tooltip files; PoE 2: base-drops.json), and each
// unique's required level. Read inside a lookup, so its results follow the
// load (gearData() reads a ref).
import { shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { loadCraftModFile } from '../../craft/pool'
import type { CraftGame, CraftModFile } from '../../craft/pool'
import { poe1StatsOf, poe2StatsOf } from '../../craft/setup'
import type { StatsOf } from '../../craft/setup'
import type { TipUnique } from '../../ui/tooltip/tip-content'

export interface GearData {
  game: CraftGame
  mods: CraftModFile
  stats: StatsOf
  // A unique's required level, when the data says (PoE 2: the wiki pack;
  // PoE 1: the tooltip's, the lowest of its versions).
  uniqueLevel: (name: string) => number | undefined
  // A base's required level (PoE 2's base-drops reqs; PoE 1 the tooltip's).
  baseLevel: (name: string) => number | undefined
}

const data = shallowRef<GearData | null>(null)
let job: Promise<void> | null = null
let generation = 0
let failedAt = 0
onSharedDataChange(() => { generation++; data.value = null; job = null })

const json = async (file: string) => {
  const r = await fetch(dataFileUrl(file))
  if (!r.ok) throw new Error(`${file}: HTTP ${r.status}`)
  return await r.json()
}

/** PoE 1: a unique's own required level, the lowest when its versions differ. */
export function poe1UniqueLevels (uniques: Record<string, Pick<TipUnique, 'v'>>): (name: string) => number | undefined {
  return n => {
    const levels = Object.hasOwn(uniques, n) ? uniques[n].v.flatMap(v => v.l ?? []) : []
    return levels.length ? Math.min(...levels) : undefined
  }
}

async function load (game: CraftGame): Promise<GearData> {
  const mods = await loadCraftModFile(game)
  if (game === 'poe2') {
    const [bases, uniques] = await Promise.all([json('poe2/base-drops.json'), json('poe2/uniques.json')])
    const reqs: Record<string, [number, number, number, number]> = bases.reqs ?? {}
    const u: Record<string, { level?: number }> = uniques.uniques ?? {}
    return {
      game,
      mods,
      stats: poe2StatsOf(bases),
      uniqueLevel: n => Object.hasOwn(u, n) ? u[n].level : undefined,
      baseLevel: n => Object.hasOwn(reqs, n) ? reqs[n][0] : undefined
    }
  }
  const [bases, extras, uniques] = await Promise.all([json('tips/bases.json'), json('tips/base-extras.json'), import('../../ui/tooltip/item-tip').then(m => m.loadTipUniques()).catch(() => null)])
  const stats = poe1StatsOf(bases, extras)
  return { game, mods, stats, uniqueLevel: poe1UniqueLevels(uniques ?? {}), baseLevel: n => stats(n)?.level }
}

/** The loaded facts, or null while they load (asking starts the load). */
export function gearData (): GearData | null {
  const now = data.value
  if (now) return now
  // A failed fetch waits a minute: lookups run per key.
  if (!job && Date.now() - failedAt > 60_000) {
    const mine = generation
    job = load(isPoe2Data() ? 'poe2' : 'poe1')
      .then(d => { if (mine === generation) data.value = d })
      .catch(e => { if (mine === generation) { job = null; failedAt = Date.now() } console.warn('[search] gear data', e) })
  }
  return null
}

/** For tests. */
export function setGearData (d: GearData | null) { data.value = d }
