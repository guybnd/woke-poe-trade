import { test, haveOcr } from './harness'
import { opensWarm } from './scan-warm'

test.skip(!haveOcr, 'OCR files missing: npm run get:ocr')
test.use({ ownApp: 'scan-warm-poe1' })

test('PoE 1: opening Essence scan loads the screen reader', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [{ wmType: 'woke-essence-scan', wmWants: 'hide' }], overlayActive: true })
  await opensWarm(overlay, fakeApp, 'woke-essence-scan', 'Essence scan')
})
