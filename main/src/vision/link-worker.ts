import { parentPort } from 'worker_threads'
import * as Comlink from 'comlink'
import nodeEndpoint from 'comlink/dist/umd/node-adapter'
import * as Bindings from './wasm-bindings'
import { ImageData } from './utils'
import { scanAreaModList } from '../woke/map-scan-vision'
import type { ScanOptions, LineImage } from '../woke/map-scan-vision'
import { readLine } from '../woke/read-line'
import { scanEssenceLabel, scanAllEssenceLabels } from '../woke/essence-scan-vision'
import { scanRuneshape, readTooltipText } from '../woke/runeshape-scan-vision'

const WorkerBody = {
  // model: our own, trained on the game's font. Tesseract's English takes as
  // long again to load, so only when there's no other.
  async init (binDir: string, model: Uint8Array | null) {
    await Bindings.init(binDir)
    try {
      if (model) {
        Bindings.loadModelData(model, 'poe')
        return
      }
    } catch {}
    await Bindings.changeLanguage('en', binDir)
  },
  // woke scans: OCR a tooltip's lines
  async ocrLines (lines: LineImage[]) {
    return lines.map(readLine)
  },
  // woke Sessions: the game's list of the area's mods
  async scanAreaModList (corner: ImageData, refH: number) {
    return scanAreaModList(corner, refH)?.map(readLine) ?? null
  },
  // woke essence scan mode
  async scanEssenceLabel (screenshot: ImageData, opts: ScanOptions) {
    return scanEssenceLabel(screenshot, opts)
  },
  // woke essence scan: one pass over the whole screen
  async scanAllEssenceLabels (screenshot: ImageData) {
    return scanAllEssenceLabels(screenshot)
  },
  // woke runeshape scan (PoE 2 Combinations and Uncharted Waters panels)
  async scanRuneshape (screenshot: ImageData, opts: ScanOptions) {
    return scanRuneshape(screenshot, opts)
  },
  async readTooltipText (screenshot: ImageData, cursor: { x: number, y: number }) {
    return readTooltipText(screenshot, cursor)
  }
}
Comlink.expose(WorkerBody, nodeEndpoint(parentPort!))

export type WorkerAPI = Comlink.Remote<typeof WorkerBody>
