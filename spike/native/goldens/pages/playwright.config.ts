// The fake-game specs as they are, on the native side.
import path from 'path'
import base from '../../../../testing/playwright.config'

export default {
  ...base,
  testDir: path.join(__dirname, '../../../../testing/e2e'),
  globalSetup: path.join(__dirname, 'setup.ts'),
  outputDir: path.join(__dirname, 'out/test-results'),
  reporter: [['list'], ['json', { outputFile: path.join(__dirname, 'out/results.json') }]]
}
