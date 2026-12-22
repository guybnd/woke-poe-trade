// Pure helpers for how see-through the overlay is (no DOM, so tests can load them).

export const MIN_PANEL_OPACITY = 30
export const MAX_PANEL_OPACITY = 100

export function parsePanelOpacity (v: string | null): number {
  const n = Number(v)
  if (!v || !Number.isFinite(n)) return MAX_PANEL_OPACITY
  return Math.min(MAX_PANEL_OPACITY, Math.max(MIN_PANEL_OPACITY, Math.round(n)))
}

// "Darken the game while the overlay is open": APT stores the backdrop as a CSS
// colour (config.overlayBackground). Settings shows it as a strength slider:
// the colour's alpha in percent, 0 = off. Writes black at that alpha; older
// colours (APT's grey default, or a hand-typed one) read back by their alpha.

export const NO_BACKDROP = 'rgba(255, 255, 255, 0)'
export const MAX_BACKDROP = 60

export function backdropPercent (colour: string): number {
  const s = colour.trim().toLowerCase()
  if (!s || s === 'transparent') return 0
  const m = /^rgba?\(([^)]*)\)$/.exec(s)
  if (!m) return 100
  const parts = m[1].split(/[\s,/]+/).filter(Boolean)
  if (parts.length < 4) return 100
  const a = parts[3].endsWith('%') ? Number(parts[3].slice(0, -1)) / 100 : Number(parts[3])
  if (!Number.isFinite(a)) return 100
  return Math.round(Math.min(1, Math.max(0, a)) * 100)
}

export function backdropColour (pct: number): string {
  const p = Math.min(MAX_BACKDROP, Math.max(0, Math.round(pct)))
  return p === 0 ? NO_BACKDROP : `rgba(0, 0, 0, ${p / 100})`
}

// How the backdrop looks (Guy's pick, 22 Dec overlay background page). The
// slider's strength (the colour's alpha) sets how dark it gets; the look sets
// where. Tune the shapes here.
// The least a pixel can show (alpha 1 of 255): still takes the click on a see-through window.
export const CLICK_FLOOR = 'rgba(0, 0, 0, 0.004)'

export type BackdropLook = 'flat' | 'dim' | 'vignette'
export const BACKDROP_LOOK: BackdropLook = 'vignette'

const shade = (a: number) => `rgba(0, 0, 0, ${Math.min(0.9, Math.round(a * 1000) / 1000)})`

export function backdropPaint (colour: string, look: BackdropLook = BACKDROP_LOOK): string {
  const s = backdropPercent(colour) / 100
  if (s <= 0) return 'none'
  if (look === 'flat') return colour
  if (look === 'dim') return shade(s * 1.5)
  // Clear in the middle where the character is, darker towards the edges.
  return `radial-gradient(ellipse 72% 72% at 50% 52%, rgba(0, 0, 0, 0) 34%, ${shade(s * 2.1)} 68%, ${shade(s * 4.1)} 100%)`
}
