// Real poe.ninja rows (Covens, 2026-12-20) for the uniques it prices only by
// a mod: Mageblood by flask count, Grand Spectrum by kind, Forbidden jewels by
// notable (ForbiddenJewel), Coven Queen's Crown by effect. A lookup that
// answers like Prices.ts findPriceByQuery / findPricesByName, by namespace.
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { namespaceForType } from '@/web/woke/market/types'

export interface CovensRow { name: string, variant?: string, chaos: number, graph: Array<number | null> }

const file = JSON.parse(readFileSync(join(__dirname, '../../../testing/fixtures/ninja-mod-keyed/covens-rows.json'), 'utf8')) as {
  blocks: Array<{ type: string, lines: CovensRow[] }>
}

export const COVENS_ROWS = file.blocks.flatMap(b => b.lines.map(l => ({ ns: namespaceForType(b.type), type: b.type, ...l })))

export function covensByName (ns: string, name: string): CovensRow[] {
  return COVENS_ROWS.filter(r => r.ns === ns && r.name === name)
}

export function covensByQuery (q: { ns: string, name: string, variant?: string }): CovensRow | null {
  return COVENS_ROWS.find(r => r.ns === q.ns && r.name === q.name && (r.variant ?? undefined) === q.variant) ?? null
}
