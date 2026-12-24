// Today's dock beside what its page tells the native app: see dock-cards.spec.ts.
import path from 'path'
import base from '../../../../testing/playwright.config'

export default {
  ...base,
  testDir: __dirname,
  testMatch: '*.spec.ts',
  globalSetup: path.join(__dirname, '../../../../testing/e2e/global-setup.ts'),
  outputDir: path.join(__dirname, 'out/test-results'),
  reporter: [['list']],
  workers: 1,
  use: { ...base.use, viewport: { width: 1600, height: 900 }, screenshot: 'off' as const }
}
