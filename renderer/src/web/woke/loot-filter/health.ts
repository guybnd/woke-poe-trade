// How much an item is worth next to your safety net's line, and the net's items
// you said aren't for you.
import type { BaseVerdict } from './safety'

export type PriceGrade = 'high' | 'mid' | 'trash' | 'unknown'

// Under this it isn't worth picking up, whatever your safety net line is.
export const TRASH_BELOW = 5

export function priceGrade (chaos: number | null, line: number): PriceGrade {
  if (chaos == null) return 'unknown'
  if (chaos >= line) return 'high'
  return chaos < TRASH_BELOW ? 'trash' : 'mid'
}

export interface PricedName { name: string, chaos: number | null, thin: boolean }

export interface HealthItem extends PricedName {
  grade: PriceGrade
}

// Most valuable first, with no price last.
export function gradeItems (list: PricedName[], line: number): HealthItem[] {
  return list
    .map(i => ({ ...i, grade: priceGrade(i.chaos, line) }))
    .sort((a, b) => (b.chaos ?? -1) - (a.chaos ?? -1))
}

export const GRADE_LABEL: Record<PriceGrade, string> = { high: 'worth it', mid: 'some value', trash: 'trash', unknown: '' }

export function healthKey (v: Pick<BaseVerdict, 'group' | 'base'>): string {
  return `${v.group.type}|${v.base}`
}

// "Not for me" holds until the price doubles from what it was then.
export function isDismissed (dismissed: Record<string, number>, v: Pick<BaseVerdict, 'group' | 'base' | 'chaos'>): boolean {
  const at = dismissed[healthKey(v)]
  return at != null && v.chaos < at * 2
}
