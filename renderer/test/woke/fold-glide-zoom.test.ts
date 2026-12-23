// Folds glide between the heights the box really has, at every panel size.
// The box's height is set inside the panel's CSS zoom (its own px), while
// getBoundingClientRect measures screen px.
import { expect, it, vi } from 'vitest'
import { nextTick } from 'vue'

class El {
  children: El[] = []
  parentElement: El | null = null
  isConnected = true
  style: Record<string, string> = { overflow: '' }
  frames: Array<Record<string, string>> | null = null
  offsetHeight = 0
  constructor (public currentCSSZoom: number, public stop = false) {}
  matches () { return this.stop }
  getBoundingClientRect () { return { height: this.offsetHeight * this.currentCSSZoom } }
  animate (frames: Array<Record<string, string>>) { this.frames = frames; return { cancel () {} } }
}
const win = new EventTarget() as EventTarget & { matchMedia: () => { matches: boolean } }
win.matchMedia = () => ({ matches: false })
vi.stubGlobal('window', win)
vi.stubGlobal('HTMLElement', El)

it.each([[1, '1080p'], [1.35, '1440p'], [1.6, '4K']])('a fold opening from 28 to 128 px glides 28 to 128 at zoom %s (%s)', async (zoom) => {
  const { glideFold } = await import('@/web/woke/ui/motion')
  const box = new El(zoom, true)
  const head = new El(zoom)
  head.parentElement = box
  box.children = [head]
  box.offsetHeight = 28
  glideFold(head as unknown as Element)
  box.offsetHeight = 128
  win.dispatchEvent(new Event('click'))
  await nextTick(); await nextTick()
  const px = box.frames!.map(f => parseFloat(f.height))
  expect(px[0]).toBeCloseTo(28)
  expect(px[1]).toBeCloseTo(128)
})
