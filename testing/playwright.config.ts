// End-to-end tests: the overlay page in Chromium, talking to the fake app
// (main process + fake game). See README.md.
import { defineConfig } from '@playwright/test'

export default defineConfig({
  testDir: 'e2e',
  globalSetup: './e2e/global-setup.ts',
  timeout: 45_000,
  expect: { timeout: 8_000 },
  // One fake app per worker process; tests in a file share it.
  fullyParallel: false,
  // CI: 3 on GitHub's 4-core runners (WOKE_CI_WORKERS overrides it).
  // Locally, half the cores would each start a fake app and Chromium, which
  // stutters a game running alongside. WOKE_TEST_WORKERS overrides it.
  workers: process.env.CI ? (Number(process.env.WOKE_CI_WORKERS) || 3) : (Number(process.env.WOKE_TEST_WORKERS) || 2),
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI
    ? [['list'], ['html', { open: 'never', outputFolder: 'report' }], ['github']]
    : [['list'], ['html', { open: 'never', outputFolder: 'report' }]],
  outputDir: 'test-results',
  use: {
    // WOKE_VIEWPORT=2560x1440 runs the tests on a bigger screen (layout audit).
    viewport: /^\d+x\d+$/i.test(process.env.WOKE_VIEWPORT ?? '')
      ? { width: Number(process.env.WOKE_VIEWPORT!.split(/x/i)[0]), height: Number(process.env.WOKE_VIEWPORT!.split(/x/i)[1]) }
      : { width: 1920, height: 1080 },
    // The website's pictures are taken at double resolution (e2e/site-snap.ts).
    ...process.env.WOKE_SITE_SHOTS ? { deviceScaleFactor: 2 } : {},
    // Overlay mode: APT checks for Electron in the user agent.
    userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) awakened-poe-trade/0.0.0-test Chrome/140.0.0.0 Electron/40.0.0 Safari/537.36',
    // As in the app: a sound needs no click in the page first.
    launchOptions: { args: ['--autoplay-policy=no-user-gesture-required'] },
    screenshot: 'only-on-failure',
    // Recording a trace of every test took 40% of the run (59 s against 100 s
    // for two spec files) and the load made tests flaky. CI records the second
    // try, so a test that fails twice has one; `--trace on` gets one any time.
    trace: process.env.CI ? 'on-first-retry' : 'off'
  }
})
