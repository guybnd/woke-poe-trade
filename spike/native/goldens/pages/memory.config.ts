// Memory of each tool window: see README.md. WOKE_NATIVE_HOST set: on the
// native parts; else today's app's.
import path from 'path'
import base from './playwright.config'

export default {
  ...base,
  testMatch: `**/tool-${process.env.WOKE_MEASURE ?? 'memory'}.measure.ts`,
  workers: 1,
  repeatEach: Number(process.env.WOKE_MEMORY_RUNS ?? 3),
  globalSetup: process.env.WOKE_NATIVE_HOST ? base.globalSetup : path.join(__dirname, '../../../../testing/e2e/global-setup.ts'),
  // The whole browser at the laptop's size: the small one the tests use draws no layers.
  ...process.env.WOKE_MEASURE === 'layers' ? { use: { ...base.use, channel: 'chromium', viewport: { width: 2560, height: 1440 }, launchOptions: { args: ['--enable-unsafe-swiftshader', '--enable-gpu-rasterization', '--ignore-gpu-blocklist', '--use-angle=swiftshader', ...(process.env.WOKE_WEB_FLAGS ?? '').split(' ').filter(Boolean)] } } } : {},
  outputDir: path.join(__dirname, 'out/memory-results'),
  reporter: [['list']]
}
