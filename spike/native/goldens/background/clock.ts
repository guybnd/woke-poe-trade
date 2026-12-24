// A clock of our own for today's code, so that hours of waiting between calls
// take no time and both apps see the same moment. Imported before anything
// that keeps a hold of Date.now or setTimeout.
const real = globalThis.setTimeout
let now = 0
let last = 0
let going = false
const timers = new Map<number, { at: number, fn: () => void }>()
// `held`: no wait ends while an answer is being made, so that it is made at the
// same moment in both apps.
export const clock = { asking: 0, held: false, hold (on: boolean) { clock.held = on; if (!on) stir() }, set (t: number) { now = t }, pass (ms: number) { now += ms; stir() } }

// Closing a file goes by a name of its own.
const onDisk = () => (process as any).getActiveResourcesInfo().some((r: string) => r.startsWith('FSReq') || r === 'CloseReq')

// Nothing asked of the site, no file being read or written and nothing going
// on: the next wait is over.
function stir () {
  if (going) return
  going = true
  real(() => {
    going = false
    if (clock.held || clock.asking || !timers.size) return
    if (onDisk()) { stir(); return }
    const [id, t] = [...timers].sort((a, b) => a[1].at - b[1].at || a[0] - b[0])[0]
    timers.delete(id)
    now = Math.max(now, t.at)
    t.fn()
    stir()
  }, 1)
}

// Files being read as the app starts: done.
export function started (then: () => void, quiet = 0) {
  real(() => { if (quiet >= 3 && !onDisk()) then(); else started(then, onDisk() ? 0 : quiet + 1) }, 2)
}

// Done when nothing waits any more and no file is being read or written, six
// looks in a row.
export function settled (then: () => void, quiet = 0) {
  real(() => {
    const still = clock.asking || timers.size || onDisk()
    if (!still && quiet >= 5) then()
    else settled(then, still ? 0 : quiet + 1)
  }, 10)
}

Date.now = () => now
globalThis.setTimeout = ((fn: (...a: unknown[]) => void, ms = 0, ...args: unknown[]) => {
  const id = ++last
  timers.set(id, { at: now + ms, fn: () => { fn(...args) } })
  stir()
  return { id, unref () { return this }, ref () { return this } }
}) as any
globalThis.clearTimeout = ((t?: { id: number }) => { if (t) timers.delete(t.id) }) as any
