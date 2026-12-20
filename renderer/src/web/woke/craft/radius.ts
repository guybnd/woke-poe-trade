// PoE 2 radius jewels (Time-Lost) repeat "Notable/Small Passive Skills in
// Radius also grant" on every mod. Craft's lists show a short Notable or Small
// tag instead, so the part that differs leads (Guy, 20 Dec, pick B); the item
// card keeps the game's full wording.
export type RadiusKind = 'Notable' | 'Small'
export interface RadiusLine { kind: RadiusKind | null, lead: string, rest: string }

const RADIUS = /^(Notable|Small) Passive Skills in Radius also grant (.+)$/s

export function radiusSplit (text: string): RadiusLine {
  const m = RADIUS.exec(text)
  if (!m) return { kind: null, lead: '', rest: text }
  return { kind: m[1] as RadiusKind, lead: `${m[1]} Passive Skills in Radius also grant`, rest: m[2] }
}
