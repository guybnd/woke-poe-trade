// Adds the What's new lines from news/<branch>.ts to NEWS (see news.ts).
// Imported once for its effect by main.ts; unit tests that import news.ts get it too
// (renderer/vitest.config.mts).
import { NEWS, newsFromFiles } from './news'
import type { NewsItem } from './news'

const FILES = import.meta.glob<{ default: NewsItem[] }>('./news/*.ts', { eager: true })
const have = new Set(NEWS.map(n => n.id))
NEWS.unshift(...newsFromFiles(FILES).filter(n => !have.has(n.id)))
