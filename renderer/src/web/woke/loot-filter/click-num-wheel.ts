// The mouse wheel over a ClickNum (hovered or clicked into): each notch steps
// the number (as the browser's own number box does), and the steps save
// together once the wheel rests, through the same `set` as a typed number.
// Before, the box changed on screen but nothing saved until Enter.

export const WHEEL_SAVE_MS = 400

// The number one wheel notch gives: up adds a step, down takes one away.
// `step: 'any'` steps by 1, as the browser does. Unsigned numbers keep above
// zero (their smallest is `min`).
export function wheelNext (cur: number, deltaY: number, opts: { step: number | 'any', min: number, signed: boolean }): number | null {
  if (!deltaY || !Number.isFinite(cur)) return null
  const step = opts.step === 'any' ? 1 : opts.step
  const next = Number((cur + (deltaY < 0 ? step : -step)).toPrecision(12))
  if (opts.signed) return next
  return Math.max(opts.min, next)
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
