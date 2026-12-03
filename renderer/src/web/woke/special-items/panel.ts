// The price check's PoE 1 special-item panels (WOKEPOET-907, 908). PoE 2's
// Inscribed Ultimatum has no sacrifice or reward and PoE 2 has no Temple, so
// neither ever shows there.
export type SpecialPanel = 'ultimatum' | 'temple'

export function specialPanel (refName: string, poe2: boolean): SpecialPanel | null {
  if (poe2) return null
  if (refName === 'Inscribed Ultimatum') return 'ultimatum'
  if (refName === 'Chronicle of Atzoatl') return 'temple'
  return null
}
