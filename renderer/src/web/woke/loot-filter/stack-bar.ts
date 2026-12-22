// A Loot row's stack bar (Guy's pick C3, 2026-11-29): one bar from a single
// item to a full stack, each piece the step those piles get. It replaces the
// row of "Hidden 1–4 · Hidden 5+ (Small off)" chips.
import type { CStep } from './currency-settings'

// `off`: the piles would get a step that's turned off, so they hide.
export interface StackSeg { step: CStep, from: number, to: number, off: boolean }

export function stackSegs (stacks: ReadonlyArray<number | null>, off: readonly number[], full: number): StackSeg[] {
  const top = Math.max(1, Math.floor(full))
  const starts = [...new Set([1, ...stacks.filter((k): k is number => k != null && k >= 1 && k <= top)])].sort((a, b) => a - b)
  const out: StackSeg[] = []
  starts.forEach((from, i) => {
    const to = (starts[i + 1] ?? top + 1) - 1
    let step: CStep = 0
    for (let s = stacks.length - 1; s >= 0; s--) if (stacks[s] != null && from >= stacks[s]!) { step = (s + 1) as CStep; break }
    const isOff = step > 0 && off.includes(step)
    const last = out.at(-1)
    if (last && last.step === step && last.off === isOff) last.to = to
    else out.push({ step, from, to, off: isOff })
  })
  return out
}

// How wide each piece is, in %: by pile count, or by log once stacks get big
// (gold-sized ones) so a 1-4 piece still shows.
export function segWidths (segs: readonly StackSeg[]): number[] {
  const full = segs.at(-1)?.to ?? 1
  const len = (s: StackSeg) => full > 200 ? Math.log(s.to + 1) - Math.log(s.from) : s.to - s.from + 1
  const sum = segs.reduce((a, s) => a + len(s), 0) || 1
  return segs.map(s => len(s) / sum * 100)
}

// A pile count as toLocaleString writes it. One formatter for all: the Loot
// page writes a thousand of these each time it opens.
const COUNT = new Intl.NumberFormat()
export const grouped = (n: number) => COUNT.format(n)

const range = (s: StackSeg) => s.from === s.to ? `${s.from}` : `${s.from}–${grouped(s.to)}`
// `under`: what a pile under the min price does ('hidden', or 'Faint' while
// Faint is on); `why` replaces it when a rule hides every pile (an Off).
export function segText (s: StackSeg, names: readonly string[], under = 'hidden', why = ''): string {
  if (s.off) return `${range(s)}: ${names[s.step]}, which is off, so hidden`
  if (!s.step && why) return `${range(s)}: ${why}`
  return `${range(s)}: ${s.step ? names[s.step] : `${under} (under the min price)`}`
}
