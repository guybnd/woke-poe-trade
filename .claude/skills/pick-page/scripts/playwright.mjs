// Finds Playwright for the pick page scripts, from wherever it is installed.
// Order: $PICK_PLAYWRIGHT (a folder whose node_modules has playwright), this scripts folder, the current folder.
import { createRequire } from 'module'; import path from 'path'; import { fileURLToPath } from 'url'
const here = path.dirname(fileURLToPath(import.meta.url))
export function chromium () {
  for (const base of [process.env.PICK_PLAYWRIGHT, here, process.cwd()].filter(Boolean)) {
    try { return createRequire(path.join(base, 'noop.js'))('playwright').chromium } catch {}
  }
  console.error(`Playwright not found. Run "npm i playwright" in ${here} (then "npx playwright install chromium" if no browser is installed), or set PICK_PLAYWRIGHT to a folder that has it.`)
  process.exit(2)
}
export const launchOpts = process.env.PICK_CHROMIUM ? { executablePath: process.env.PICK_CHROMIUM } : {}
