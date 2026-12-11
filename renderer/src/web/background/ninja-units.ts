// The unit poe.ninja prices a PoE 2 reply in. Each reply names its `primary`
// (the orb its values are in) and gives `rates`: how many of each other orb one
// primary is worth. Live leagues have answered in divines so far, but an empty
// or new league answers `primary: "chaos"`, and the unit can change, so every
// reader goes through here instead of assuming divines.
//
//   primary divine:  rates { chaos: 10.28, exalted: 351.2 }   (per divine)
//   primary chaos:   rates { divine: 0.0973, exalted: 34.2 }  (per chaos)
//   primary exalted: rates { chaos: 0.0293, divine: 0.00285 } (per exalt)
export interface NinjaCore { rates?: Record<string, number>, primary?: string }

/** How many of `orb` (poe.ninja's id: chaos, divine, exalted) one primary is worth, or null. */
export function perPrimary (core: NinjaCore | undefined, orb: string): number | null {
  const primary = core?.primary
  if (!primary) return null
  if (primary === orb) return 1
  const rate = core?.rates?.[orb]
  return typeof rate === 'number' && rate > 0 ? rate : null
}

/** Chaos Orbs one primary is worth (1 when the reply is priced in chaos). */
export const chaosPerPrimary = (core: NinjaCore | undefined) => perPrimary(core, 'chaos')

/** Chaos Orbs one `orb` is worth, from the reply's rates (null when it can't tell). */
export function chaosPerOrb (core: NinjaCore | undefined, orb: string): number | null {
  const chaos = perPrimary(core, 'chaos')
  const n = perPrimary(core, orb)
  return chaos && n ? chaos / n : null
}

/** Divine Orbs one `orb` is worth, from the reply's rates (null when it can't tell). */
export function divinesPerOrb (core: NinjaCore | undefined, orb: string): number | null {
  const div = perPrimary(core, 'divine')
  const n = perPrimary(core, orb)
  return div && n ? div / n : null
}
