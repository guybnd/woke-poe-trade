// The vision worker's functions, loadable in-process for OCR tests
// (testing/vision). Same code the app's worker runs.
export * as Bindings from '../../main/src/vision/wasm-bindings'
export { scanTooltip, scanAreaModList, areaModStack, ocrLine } from '../../main/src/woke/map-scan-vision'
export { scanEssenceLabel, scanAllEssenceLabels } from '../../main/src/woke/essence-scan-vision'
export { decodePng } from './png'
export { findRumourPanels, readRumourPanel, lineImage, findMapTooltip, readMapTooltip } from '../../main/src/woke/rumour-vision'
export { scanRuneshape, readTooltipText } from '../../main/src/woke/runeshape-scan-vision'
export { readCombinationRows, combinationsRegion } from '../../main/src/woke/runeshape-vision'
