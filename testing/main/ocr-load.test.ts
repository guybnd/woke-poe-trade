// A text reader that can't load (main/src/vision/link-main.ts): start-up of the
// worker goes on, and every read says why it failed.
import { describe, it, expect, vi } from 'vitest'

// Answers as the worker does (Comlink's messages).
const api = vi.hoisted(() => ({ init: vi.fn(), ocrLines: vi.fn(async () => ['text']) }))
vi.mock('worker_threads', async (real) => {
  const { EventEmitter } = await import('events')
  return {
    ...await real<object>(),
    Worker: class extends EventEmitter {
      postMessage ({ id, path }: { id: string, path: Array<keyof typeof api> }) {
        Promise.resolve(api[path[0]]()).then(
          value => { this.emit('message', { id, type: 'RAW', value }) },
          (err: Error) => { this.emit('message', { id, type: 'HANDLER', name: 'throw', value: { isError: true, value: { message: err.message, name: err.name } } }) })
      }
    }
  }
})

const { OcrWorker } = await import('../../main/src/vision/link-main')

describe('the text reader', () => {
  it('is up only once it is loaded', async () => {
    let loaded = () => {}
    api.init.mockReturnValueOnce(new Promise<void>(resolve => { loaded = resolve }))
    const up = vi.fn()
    const worker = OcrWorker.create(Promise.resolve(null)).then(w => { up(); return w })
    await new Promise(resolve => setTimeout(resolve, 20))
    expect(up).not.toHaveBeenCalled()
    loaded()
    expect(await (await worker).ocrLines([])).toEqual(['text'])
  })

  it('that failed to load fails every read with the reason', async () => {
    api.init.mockRejectedValueOnce(new Error('bad wasm'))
    const worker = await OcrWorker.create(Promise.resolve(null))
    for (let i = 0; i < 2; i++) await expect(worker.ocrLines([])).rejects.toThrow('bad wasm')
  })
})
