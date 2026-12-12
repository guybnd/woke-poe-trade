// The mouse wheel over a gem tooltip's level bar (TipLevelBar.vue): up raises
// the level, down lowers it. A mouse notch is one level; a touchpad's small
// steps add up to one level per 50 px, so a flick doesn't race to the end.
// At either end of the range the wheel isn't taken, so the list under the
// tooltip scrolls on.
export interface LevelWheel { px: number, dir: number }

export function levelWheel (state: LevelWheel, e: { deltaY: number, deltaMode: number }, at: number, range: { min: number, max: number }): { take: boolean, at: number } {
  if (!e.deltaY) return { take: false, at }
  const dir = e.deltaY < 0 ? 1 : -1
  if (at + dir < range.min || at + dir > range.max) { state.px = 0; return { take: false, at } }
  if (dir !== state.dir) { state.dir = dir; state.px = 0 }
  // deltaMode 1 is lines (Firefox-style mice): about 40 px each.
  state.px += Math.abs(e.deltaMode === 0 ? e.deltaY : e.deltaY * 40)
  if (state.px < 50) return { take: true, at }
  state.px = 0
  return { take: true, at: at + dir }
}
