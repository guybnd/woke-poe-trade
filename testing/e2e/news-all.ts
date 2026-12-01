// Every What's new line for node-side tests: news.ts's NEWS plus the per-PR
// files in tab-bar/news/ (in the app, Vite gathers those; node can't).
import fs from 'fs'
import { NEWS, newsFromFiles } from '../../renderer/src/web/woke/tab-bar/news'
import type { NewsItem } from '../../renderer/src/web/woke/tab-bar/news'

const dir = new URL('../../renderer/src/web/woke/tab-bar/news/', import.meta.url)
const files = fs.existsSync(dir) ? fs.readdirSync(dir).filter(f => f.endsWith('.ts')) : []
const mods: Record<string, { default: NewsItem[] }> = {}
for (const f of files) mods['./news/' + f] = await import(new URL(f, dir).href)

export const ALL_NEWS: NewsItem[] = [...newsFromFiles(mods), ...NEWS]
