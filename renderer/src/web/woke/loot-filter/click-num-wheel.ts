// The mouse wheel over a clicked-into ClickNum (#1565): each notch steps the
// number (as the browser's own number box does), and the steps save together
// once the wheel rests, through the same `set` as a typed number. Before, the
// box changed on screen but nothing saved until Enter. Over a number you
// haven't clicked into, the wheel scrolls the page.

export const WHEEL_SAVE_MS = 400

// The number one wheel notch gives: up adds a step, down takes one away.
// `step: 'any'` steps by 1, as the browser does. Unsigned numbers keep above
// zero (their smallest is `min`). Up from that smallest goes back on the
// whole steps: 1 down to 0.01 and up again is 1, not 1.01.
export function wheelNext (cur: number, deltaY: number, opts: { step: number | 'any', min: number, signed: boolean }): number | null {
  if (!deltaY || !Number.isFinite(cur)) return null
  const step = opts.step === 'any' ? 1 : opts.step
  const tidy = (n: number) => Number(n.toPrecision(12))
  if (!opts.signed && deltaY < 0 && cur <= opts.min) return tidy(Math.max(opts.min, (Math.floor(opts.min / step) + 1) * step))
  const next = tidy(cur + (deltaY < 0 ? step : -step))
  if (opts.signed) return next
  return Math.max(opts.min, next)
}

// The wheel over a number not clicked into scrolls what holds it, as over
// any text. Chromium itself steps a hovered number box (and that step never
// saved), so ClickNum stops the wheel there and scrolls on its behalf.
export function scrollPast (el: Element, deltaY: number, deltaMode = 0): void {
  const px = deltaY * (deltaMode === 1 ? 40 : deltaMode === 2 ? 400 : 1)
  for (let p = el.parentElement; p; p = p.parentElement) {
    const oy = getComputedStyle(p).overflowY
    if ((oy === 'auto' || oy === 'scroll') && p.scrollHeight > p.clientHeight) { p.scrollBy({ top: px }); return }
  }
  document.scrollingElement?.scrollBy({ top: px })
}

// Wheel events to notches: a mouse notch is one event of about 100 pixels; a
// touchpad sends many small ones. Small ones add up until they make half a
// notch, and one event is never more than one step, so a swipe isn't dozens
// of steps. A pause or a turn the other way starts the count again. Gives
// the step's direction as a deltaY sign (-1 up, 1 down), or 0 for none yet.
export const WHEEL_NOTCH_PX = 50
const WHEEL_IDLE_MS = 300
export function wheelNotches () {
  let sum = 0
  let last = -Infinity
  return (deltaY: number, deltaMode = 0, at = Date.now()): -1 | 0 | 1 => {
    // Lines and pages (Firefox, some mice) to pixels.
    const px = deltaY * (deltaMode === 1 ? 40 : deltaMode === 2 ? 400 : 1)
    if (at - last > WHEEL_IDLE_MS || Math.sign(px) !== Math.sign(sum)) sum = 0
    last = at
    sum += px
    if (Math.abs(sum) < WHEEL_NOTCH_PX) return 0
    const dir = sum < 0 ? -1 : 1
    sum = 0
    return dir
  }
}

// A burst of notches is one change: the last number saves WHEEL_SAVE_MS after
// the last notch. flush saves a waiting number now (Enter, leaving the box);
// cancel drops it (Esc).
export function wheelSaver (save: (n: number) => void, delay = WHEEL_SAVE_MS) {
  let timer: ReturnType<typeof setTimeout> | undefined
  let waiting: number | undefined
  function flush () {
    if (timer) clearTimeout(timer)
    timer = undefined
    const n = waiting
    waiting = undefined
    if (n !== undefined) save(n)
  }
  return {
    schedule (n: number) {
      waiting = n
      if (timer) clearTimeout(timer)
      timer = setTimeout(flush, delay)
    },
    flush,
    cancel () {
      if (timer) clearTimeout(timer)
      timer = undefined
      waiting = undefined
    },
    get pending () { return waiting !== undefined }
  }
}
