// The vision worker's functions, loadable in-process for OCR tests
// (testing/vision). Same code the app's worker runs.
export * as Bindings from '../../main/src/vision/wasm-bindings'
export { scanTooltip, scanAreaModList, areaModStack, ocrLine } from '../../main/src/woke/map-scan-vision'
export { scanEssenceLabel, scanAllEssenceLabels } from '../../main/src/woke/essence-scan-vision'
export { decodePng } from './png'
export { findRumourPanels, readRumourPanel, lineImage, findMapTooltip, readMapTooltip } from '../../main/src/woke/rumour-vision'
export { readTooltipText } from '../../main/src/woke/runeshape-scan-vision'
import { scanRuneshape as scanRuneshapeFrame } from '../../main/src/woke/runeshape-scan-vision'
import { ocrLine as ocrOne } from '../../main/src/woke/map-scan-vision'
import type { ScanOptions, ScanResult } from '../../main/src/woke/map-scan-vision'
import type { ImageData as VisionImage } from '../../main/src/vision/utils'

// As the app runs it: main OCRs the reward texts (here one by one) and puts
// each in its row.
export function scanRuneshape (img: VisionImage, opts: ScanOptions): ScanResult {
  const res = scanRuneshapeFrame(img, opts)
  const rows = (res.data as { rows?: Array<{ text: string }> } | undefined)?.rows
  if (res.lineImages && res.lineRows && rows) {
    res.lineRows.forEach((row, i) => { rows[row].text = ocrOne(res.lineImages![i]) })
    res.lines = ['combos']
  }
  return res
}
export { readCombinationRows, combinationsRegion } from '../../main/src/woke/runeshape-vision'
