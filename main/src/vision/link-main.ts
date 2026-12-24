import { Worker } from 'worker_threads'
import * as Comlink from 'comlink'
import nodeEndpoint from 'comlink/dist/umd/node-adapter'
import type { WorkerAPI } from './link-worker'
import type { ImageData } from './utils'
import type { ScanOptions, LineImage } from '../woke/map-scan-vision'
import { ocrDir } from '../woke/ocr-dir'
import { perfTime } from '../woke/perf'

export class OcrWorker {
  // woke: how many are loaded now (each holds about 100 MB); for the perf tests.
  static live = 0

  // woke: the installer ships the OCR files; the config folder copy still wins.
  private binDir = ocrDir()
  private api: Comlink.Remote<WorkerAPI>
  private worker: Worker
  // The text reader's load. Every call waits for it, and fails if it failed.
  private ready: Promise<void> = Promise.resolve()

  private constructor () {
    this.worker = new Worker(__dirname + '/vision.js')
    OcrWorker.live++
    this.worker.once('exit', () => { OcrWorker.live-- })
    this.api = Comlink.wrap<WorkerAPI>(nodeEndpoint(this.worker))
  }

  // Resolves once the reader is loaded (or failed to: then every call says why).
  // model: the text model to read with, or none for Tesseract's English.
  static async create (model: Promise<Uint8Array | null>) {
    const worker = new OcrWorker()
    const load = async () => {
      const data = await model
      await worker.api.init(worker.binDir, data && Comlink.transfer(data, [data.buffer]))
    }
    worker.ready = perfTime('OCR worker load', load())
    await worker.ready.catch(() => {})
    return worker
  }

  // Frees the worker's memory (tesseract's heap); the object is unusable after.
  async terminate () {
    await this.worker.terminate()
  }

  async scanAreaModList (corner: ImageData, refH: number) {
    await this.ready
    return await this.api.scanAreaModList(Comlink.transfer(corner, [corner.data.buffer]), refH)
  }

  async ocrLines (lines: LineImage[]) {
    await this.ready
    return await this.api.ocrLines(
      Comlink.transfer(lines, lines.map(l => l.data.buffer)))
  }

  async scanAllEssenceLabels (image: ImageData) {
    await this.ready
    return await this.api.scanAllEssenceLabels(
      Comlink.transfer(image, [image.data.buffer]))
  }

  async scanEssenceLabel (image: ImageData, opts: ScanOptions) {
    await this.ready
    return await this.api.scanEssenceLabel(
      Comlink.transfer(image, [image.data.buffer]), opts)
  }

  async scanRuneshape (image: ImageData, opts: ScanOptions) {
    await this.ready
    return await this.api.scanRuneshape(
      Comlink.transfer(image, [image.data.buffer]), opts)
  }

  async readTooltipText (image: ImageData, cursor: { x: number, y: number }) {
    await this.ready
    return await this.api.readTooltipText(
      Comlink.transfer(image, [image.data.buffer]), cursor)
  }
}
