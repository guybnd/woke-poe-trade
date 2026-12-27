// Line images read before aren't read again (main/src/woke/read-line.ts).
import { describe, it, expect, vi, beforeEach } from 'vitest'
import type { LineImage } from '../../main/src/woke/map-scan-vision'

const read = vi.hoisted(() => vi.fn((l: { data: Uint8Array }) => `text ${l.data.join(',')}`))
vi.mock('../../main/src/woke/map-scan-vision', () => ({ ocrLine: read }))

const line = (...data: number[]): LineImage => ({ width: data.length, height: 1, data: Uint8Array.from(data) })

describe('a line image seen before', () => {
  let readLine: (l: LineImage) => string
  beforeEach(async () => {
    vi.resetModules()
    read.mockClear()
    readLine = (await import('../../main/src/woke/read-line')).readLine
  })

  it('is read once; one pixel, or the shape, apart is another line', () => {
    expect([readLine(line(1, 2, 200, 255)), readLine(line(1, 2, 200, 255))]).toEqual(['text 1,2,200,255', 'text 1,2,200,255'])
    expect(read).toHaveBeenCalledTimes(1)
    expect(readLine(line(1, 2, 201, 255))).toBe('text 1,2,201,255')
    readLine({ width: 2, height: 2, data: Uint8Array.from([1, 2, 200, 255]) })
    expect(read).toHaveBeenCalledTimes(3)
  })

  it('only the part of a shared buffer that is the line counts', () => {
    const buffer = Uint8Array.from([9, 1, 2, 3, 9])
    expect(readLine({ width: 3, height: 1, data: buffer.subarray(1, 4) })).toBe('text 1,2,3')
    readLine(line(1, 2, 3))
    expect(read).toHaveBeenCalledTimes(1)
  })

  it('keeps the last 64, by when they were last on screen', () => {
    for (let i = 0; i < 64; i++) readLine(line(i))
    readLine(line(0))
    readLine(line(100))
    expect(read).toHaveBeenCalledTimes(65)
    readLine(line(0))
    expect(read, 'seen again since').toHaveBeenCalledTimes(65)
    readLine(line(1))
    expect(read, 'the oldest went').toHaveBeenCalledTimes(66)
  })
})
