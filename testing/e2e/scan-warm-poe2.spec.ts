import { test, haveOcr } from './harness'
import { poe2League, routePoe2 } from './poe2-world'
import { opensWarm } from './scan-warm'

test.skip(!haveOcr, 'OCR files missing: npm run get:ocr')
test.use({ ownApp: 'scan-warm-poe2' })

test('PoE 2: opening Expedition Solver loads the screen reader', async ({ overlay, fakeApp }) => {
  await routePoe2(overlay)
  await overlay.boot({ game: 'poe2', patch: poe2League, widgets: [{ wmType: 'woke-runeshape-scan', wmWants: 'hide', wmFlags: ['invisible-on-blur'] }], overlayActive: true })
  await opensWarm(overlay, fakeApp, 'Expedition Solver')
})
