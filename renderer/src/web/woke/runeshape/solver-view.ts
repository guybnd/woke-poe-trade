// What Expedition Solver's window and card show (Guy's pick A, small tools
// polish 2026-12-20): the two scan tiles, the carried-rune grid, the area chip.
import { runeById, runeIconUrl } from './runes'

// One carried rune as a grid slot: its icon, else a framed letter ("?" for a
// gilded rune the scan couldn't name). Name and effect go in the hover.
export interface CarriedSlot {
  id: string
  name: string
  title: string
  icon: string | null
  glyph: string
}

export function carriedSlot (id: string): CarriedSlot {
  const r = runeById(id)
  const name = r?.name.replace(/ Rune$/, '') ?? 'Unnamed rune'
  return {
    id,
    name,
    title: r ? `${r.name}: ${r.effect}` : 'A gilded rune the scan couldn\'t name',
    icon: r ? runeIconUrl(r.id) : null,
    glyph: r ? (name.trim()[0] ?? '?').toUpperCase() : '?'
  }
}

// Which tile is lit. Read once: the one-off read (Alt + Q) is running.
// Watch: Expedition mode is on; "paused" while another scan has the screen.
export type TileLight = 'on' | 'paused' | 'off'

export function solverTiles (s: { running: boolean, readOnce: boolean, paused: boolean }): { read: TileLight, watch: TileLight } {
  if (!s.running) return { read: 'off', watch: 'off' }
  if (s.readOnce) return { read: s.paused ? 'paused' : 'on', watch: 'off' }
  return { read: 'off', watch: s.paused ? 'paused' : 'on' }
}

// The head's area chip: the built-in place, or one set by hand.
export function areaChipLabel (area: unknown): string {
  return area ? 'Area: set' : 'Area: auto'
}
