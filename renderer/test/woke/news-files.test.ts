// What's new lines from tab-bar/news/<branch>.ts (one file per pull request).
import { describe, expect, it } from 'vitest'
import { NEWS, newsFromFiles } from '@/web/woke/tab-bar/news'
import type { NewsItem } from '@/web/woke/tab-bar/news'

const line = (id: string, since: string): NewsItem => ({ id, since, wmType: 'woke-net-worth', name: 'Net worth', note: 'New: ' + id })

describe('newsFromFiles', () => {
  it('puts the newest release first and keeps file order within a release', () => {
    const got = newsFromFiles({
      './news/b.ts': { default: [line('b1', '1.330.26')] },
      './news/a.ts': { default: [line('a1', '1.330.9'), line('a2', '1.330.26')] },
      './news/c.ts': { default: [line('c1', '1.330.100')] },
    })
    expect(got.map(n => n.id)).toEqual(['c1', 'a2', 'b1', 'a1'])
  })

  it('is empty with no files', () => {
    expect(newsFromFiles({})).toEqual([])
  })
})

describe('NEWS with the files folder', () => {
  it('has no repeated ids across news.ts and the files', () => {
    const ids = NEWS.map(n => n.id)
    expect(new Set(ids).size).toBe(ids.length)
  })
})
