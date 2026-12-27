// Presses, programs in front and hides at made-up times, and when today's
// snip-hold.ts lets the overlay hide.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { vi } from 'vitest'
import { SnipHold, isShellProcess, isSnipKey, isSnipProcess } from '../../../../main/src/windowing/snip-hold'

let seed = 5
// The products stay whole numbers: rounded ones come round again after a few hundred.
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const one = <T>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]
const NAMES = ['SnippingTool', 'snippingtool', 'ScreenClippingHost', 'ScreenSketch', 'ShareX', 'Greenshot', 'Lightshot', 'Flameshot', '', 'explorer', 'Explorer', 'ShellExperienceHost',
  'ShellHost', 'StartMenuExperienceHost', 'SearchHost', 'dwm', 'chrome', 'PathOfExile', 'SnippingTool2', 'explorer.exe']

it('writes the snip golden', () => {
  vi.useFakeTimers()
  const lines: unknown[] = [{ names: NAMES.map(n => [n, isSnipProcess(n), isShellProcess(n)]) }]
  const keys = []
  for (const [vk, keycode] of [[0x53, 31], [0x2c, 3639], [0x44, 32]]) {
    for (let m = 0; m < 16; m++) keys.push([vk, m, isSnipKey({ keycode, metaKey: !!(m & 1), shiftKey: !!(m & 2), ctrlKey: !!(m & 4), altKey: !!(m & 8) })])
  }
  lines.push({ keys })
  for (let run = 0; run < 1500; run++) {
    const start = Date.now()
    const hides: number[] = []
    let back = false
    let front: ((name: string) => void) | null = null
    const hold = new SnipHold(() => { hides.push(Date.now() - start) }, () => back, () => {}, (on) => { front = on; return () => { front = null } })
    const steps: unknown[] = []
    let last: string | null = null
    for (let n = 0; n < 14; n++) {
      vi.advanceTimersByTime(Math.floor(one([7, 90, 400, 2_000, 5_000, 21_000, 40_000]) * (0.5 + rnd())))
      const at = Date.now() - start
      const what = n ? one(['press', 'hide', 'hide', 'front', 'front', 'front', 'back', 'away']) : 'press'
      let name = ''
      let stays = null
      if (what === 'press') { if (!front) last = null; hold.arm() }
      if (what === 'hide') stays = hold.holdHide()
      if (what === 'front') {
        name = one(rnd() < 0.5 ? NAMES.slice(0, 4) : NAMES)
        // The watcher tells changes only.
        if (front && name !== last) { last = name; (front as (n: string) => void)(name) }
      }
      if (what === 'back') { back = true; hold.cancel() }
      if (what === 'away') back = false
      steps.push({ at, what, name, stays, watches: front != null })
    }
    vi.advanceTimersByTime(200_000)
    lines.push({ steps, hides })
    hold.cancel()
  }
  vi.useRealTimers()
  fs.writeFileSync(path.join(__dirname, 'snip.ndjson.gz'), gzipSync(lines.map(l => JSON.stringify(l)).join('\n') + '\n', { level: 9 }))
})
