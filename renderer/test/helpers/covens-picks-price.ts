// Real poe.ninja rows (Covens, 2026-12-20) for the PoE 1 price picks: imbued
// gems (ImbuedGem), Scrying Orbs by map area (ScryingOrb), Screams of the
// Desiccated by shrine buff (ShrineBelt) and Vaal transfigured gems
// (SkillGem). A lookup that answers like Prices.ts findPriceByQuery /
// findPricesByName, by namespace.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { namespaceForType } from '@/web/woke/market/types'

export interface PicksRow { name: string, variant?: string, chaos: number, graph: Array<number | null> }

const file = JSON.parse(readFileSync(join(__dirname, '../../../testing/fixtures/ninja-picks-price/covens-rows.json'), 'utf8')) as {
  blocks: Array<{ type: string, lines: PicksRow[] }>
}

export const PICKS_BLOCKS = file.blocks
export const PICKS_ROWS = file.blocks.flatMap(b => b.lines.map(l => ({ ns: namespaceForType(b.type), type: b.type, ...l })))

export function picksByName (ns: string, name: string): PicksRow[] {
  return PICKS_ROWS.filter(r => r.ns === ns && r.name === name)
}

export function picksByQuery (q: { ns: string, name: string, variant?: string }): PicksRow | null {
  return PICKS_ROWS.find(r => r.ns === q.ns && r.name === q.name && (r.variant ?? undefined) === q.variant) ?? null
}
