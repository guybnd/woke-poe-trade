// Every What's new line for node-side tests: news.ts's NEWS plus the per-PR
// files in tab-bar/news/ (in the app, Vite gathers those; node can't). Loaded
// with require, not a top-level await import, so this file and the specs that
// use it stay ordinary test modules for Playwright's loader.
import fs from 'fs'
import { createRequire } from 'module'
import { fileURLToPath } from 'url'
import { NEWS, newsFromFiles } from '../../renderer/src/web/woke/tab-bar/news'
import type { NewsItem } from '../../renderer/src/web/woke/tab-bar/news'

const require = createRequire(import.meta.url)
const dir = fileURLToPath(new URL('../../renderer/src/web/woke/tab-bar/news/', import.meta.url))
const files = fs.existsSync(dir) ? fs.readdirSync(dir).filter(f => f.endsWith('.ts')) : []
const mods: Record<string, { default: NewsItem[] }> = {}
for (const f of files) {
  // A compiled file can come back wrapped: { default: { default: [...] } }.
  const m = require(dir + f)
  const lines = Array.isArray(m.default) ? m.default : Array.isArray(m.default?.default) ? m.default.default : m
  mods['./news/' + f] = { default: lines }
}

export const ALL_NEWS: NewsItem[] = [...newsFromFiles(mods), ...NEWS]
