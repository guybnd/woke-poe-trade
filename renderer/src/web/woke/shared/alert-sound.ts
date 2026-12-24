// The short sounds that call you back: a whisper, a live search's new result, a
// big card. Made, not loaded. A sound device that was asleep, or a page that was
// just woken, can take a while before it plays anything, so the notes wait until
// silence has gone through (its end only comes while the sound's clock moves).
import { uiTrace } from '../app/ui-trace'

export interface Note {
  freq: number
  type?: OscillatorType
  // Seconds after the first note.
  at?: number
  gain: number
  // Seconds from silent to `gain` (none: starts at it), then down to nothing at `fade`.
  rise?: number
  fade: number
  end?: number
}

const LEAD_S = 0.03
// Not playing by then: a second one is tried next to it, and whichever plays first has the notes.
const RETRY_MS = 2000
const GIVE_UP_MS = 10_000
// How long after its last note one may take to say it's done.
const SPARE_MS = 5000
// Cut off before this, by a page that ends, you didn't hear it.
const HEARD_MS = 150

// Held here so none is cleaned up before it has played.
const open = new Set<AudioContext>()
const waiting = new Map<string, { playing: Promise<boolean>, told: Array<() => void> }>()

function shut (ctx: AudioContext) {
  // Each holds an audio thread until it's closed.
  if (open.delete(ctx)) ctx.close().catch(() => {})
}

// Calls back once its clock moves.
function begin (moves: (ctx: AudioContext) => void): AudioContext | null {
  try {
    const ctx = new AudioContext()
    open.add(ctx)
    const lead = ctx.createConstantSource()
    const silent = ctx.createGain()
    silent.gain.value = 0
    lead.connect(silent).connect(ctx.destination)
    lead.onended = () => { moves(ctx) }
    lead.start()
    lead.stop(ctx.currentTime + LEAD_S)
    if (ctx.state !== 'running') ctx.resume().catch(() => {})
    return ctx
  } catch { return null }
}

function playNotes (ctx: AudioContext, notes: Note[]): Promise<boolean> {
  return new Promise(resolve => {
    const from = ctx.currentTime
    const ends = notes.map(n => (n.at ?? 0) + (n.end ?? n.fade))
    const last = ends.indexOf(Math.max(...ends))
    const timer = setTimeout(() => { resolve(false) }, ends[last] * 1000 + SPARE_MS)
    notes.forEach((n, i) => {
      const osc = ctx.createOscillator()
      const gain = ctx.createGain()
      const start = from + (n.at ?? 0)
      if (n.type) osc.type = n.type
      osc.frequency.value = n.freq
      gain.gain.setValueAtTime(n.rise ? 0.0001 : n.gain, start)
      if (n.rise) gain.gain.exponentialRampToValueAtTime(n.gain, start + n.rise)
      gain.gain.exponentialRampToValueAtTime(0.001, start + n.fade)
      osc.connect(gain).connect(ctx.destination)
      if (i === last) osc.onended = () => { clearTimeout(timer); resolve(true) }
      osc.start(start)
      osc.stop(from + ends[i])
    })
  })
}

async function play (name: string, notes: Note[], started: (plays: boolean) => void): Promise<boolean> {
  const tried: Array<AudioContext | null> = []
  let retry: ReturnType<typeof setTimeout> | undefined
  let giveUp: ReturnType<typeof setTimeout> | undefined
  const ctx = await new Promise<AudioContext | null>(resolve => {
    tried.push(begin(resolve))
    retry = setTimeout(() => { tried.push(begin(resolve)) }, RETRY_MS)
    giveUp = setTimeout(() => { resolve(null) }, GIVE_UP_MS)
  })
  clearTimeout(retry)
  clearTimeout(giveUp)
  started(ctx != null)
  const states = tried.map(c => c?.state ?? 'none').join(', ')
  for (const other of tried) if (other && other !== ctx) shut(other)
  if (!ctx) {
    uiTrace(`alert sound not played: ${name} (sound ${states})`)
    return false
  }
  let done = false
  let why = 'stopped halfway'
  try { done = await playNotes(ctx, notes) } catch (e) { why = (e as Error).message }
  if (!done) uiTrace(`alert sound not played to its end: ${name} (${why}, sound ${ctx.state})`)
  shut(ctx)
  return done
}

// On a busy PC the timer can come late, and the page can end in between.
function heardSoon (tell: () => void) {
  const since = performance.now()
  const now = () => {
    clearTimeout(timer)
    window.removeEventListener('pagehide', leaves)
    tell()
  }
  const leaves = () => { if (performance.now() - since >= HEARD_MS) now() }
  const timer = setTimeout(now, HEARD_MS)
  window.addEventListener('pagehide', leaves)
}

// The same alert again while the first still waits for the sound to start is one
// sound. `onHeard`: its first note has been going for a moment. Answers whether it played.
export function playAlert (name: string, notes: Note[], onHeard?: () => void): Promise<boolean> {
  const same = waiting.get(name)
  if (same) {
    if (onHeard) same.told.push(onHeard)
    return same.playing
  }
  const told = onHeard ? [onHeard] : []
  const playing = play(name, notes, (plays) => {
    waiting.delete(name)
    if (plays) heardSoon(() => { for (const tell of told) tell() })
  })
  waiting.set(name, { playing, told })
  return playing
}
