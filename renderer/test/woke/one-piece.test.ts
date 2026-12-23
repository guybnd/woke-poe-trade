// When the price check window shows (Guy, 23 Dec: drawn within 150 ms of the
// key press, fade included): on the first frame it's drawn, never earlier, with
// a fade that takes the time that's left.
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { shallowRef } from 'vue'

const FRAME = 16
let now = 0
let frames: Array<() => void> = []
let faded: number[] = []
let body = 0
let img: { complete: boolean, loading: string, src: string, getBoundingClientRect: () => object }
let onePiece: typeof import('@/web/price-check/one-piece')
let lazy: typeof import('@/web/price-check/lazy-part')

const box = (height: number) => ({ x: 0, y: 0, top: 0, left: 0, right: 400, bottom: height, width: 400, height })
const flush = async () => { for (let i = 0; i < 5; i++) await Promise.resolve() }

beforeEach(async () => {
  now = 1000; frames = []; faded = []; body = 0
  img = { complete: true, loading: 'lazy', src: 'http://app/images/ring.png', getBoundingClientRect: () => box(40) }
  vi.stubGlobal('window', { matchMedia: () => ({ matches: false }), innerHeight: 1440, innerWidth: 2560 })
  vi.stubGlobal('location', { origin: 'http://app' })
  vi.stubGlobal('performance', { now: () => now })
  vi.stubGlobal('requestAnimationFrame', (fn: () => void) => { frames.push(fn) })
  vi.stubGlobal('getComputedStyle', () => ({ opacity: '1' }))
  vi.resetModules()
  onePiece = await import('@/web/price-check/one-piece')
  lazy = await import('@/web/price-check/lazy-part')
})
afterEach(() => { vi.unstubAllGlobals() })

function open (pressedMs?: number) {
  const win = { getBoundingClientRect: () => box(body), children: [] }
  const root = {
    children: [win],
    querySelector: () => win,
    getElementsByTagName: () => [img],
    animate: (_: unknown, o: { duration: number }) => { faded.push(o.duration) }
  }
  const piece = onePiece.useOnePiece(shallowRef(root as unknown as HTMLElement))
  piece.start(pressedMs)
  return piece
}
async function frame (after = FRAME) {
  now += after
  for (const fn of frames.splice(0)) fn()
  await flush()
}

describe('the price check window shows once it\'s drawn', () => {
  it('on the first frame it is drawn, with no set wait', async () => {
    const piece = open(35)
    await frame()
    expect(piece.settling.value, 'only a title bar yet').toBe(true)
    body = 600
    await frame()
    expect(piece.settling.value).toBe(false)
  })

  it('the fade takes the time that\'s left: longer for a quick check, never a blink', async () => {
    body = 600
    open(35)
    await frame()
    expect(faded).toEqual([115 - 35 - FRAME])

    faded = []
    open(0)
    await frame(4)
    expect(faded[0]).toBeLessThanOrEqual(120)

    faded = []
    open(90)
    await frame(60)
    expect(faded).toEqual([50])
  })

  it('waits for code still loading', async () => {
    body = 600
    let done!: (c: object) => void
    const part = lazy.lazyPart(() => new Promise<object>(resolve => { done = resolve })) as unknown as { __asyncLoader: () => Promise<unknown> }
    const loading = part.__asyncLoader()
    const piece = open()
    await frame(); await frame()
    expect(piece.settling.value).toBe(true)
    done({ render: () => null })
    await loading
    await frame()
    expect(piece.settling.value).toBe(false)
  })

  it('asks for the app\'s own art early and waits for it a moment, not for a website\'s', async () => {
    body = 600
    img.complete = false
    const piece = open()
    await flush()
    expect(img.loading).toBe('eager')
    await frame()
    expect(piece.settling.value).toBe(true)
    await frame(41)
    expect(piece.settling.value, 'a picture that never comes').toBe(false)

    img.loading = 'lazy'
    img.src = 'https://web.example/ring.png'
    open()
    await flush()
    expect(img.loading).toBe('lazy')
  })

  it('already late, it shows without waiting for a picture', async () => {
    img.complete = false
    const piece = open(35)
    await frame(40)
    expect(piece.settling.value, 'only a title bar yet').toBe(true)
    body = 600
    await frame()
    expect(piece.settling.value).toBe(false)
    expect(faded).toEqual([50])
  })

  it('closed before it showed, it does not flash up', async () => {
    body = 600
    const piece = open()
    piece.cancel()
    await frame()
    expect(piece.settling.value).toBe(true)
    expect(faded).toEqual([])
  })
})
