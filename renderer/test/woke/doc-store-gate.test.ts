// Saved documents go through shared/doc-store.ts. Asking for them by hand lost
// players' data about ten times: 'doc-get' answers null for a file that's
// locked too, and the next save then writes over it. A file that still asks
// itself is listed here with which calls and why. The list only shrinks: a new
// store uses docStore, and a call that's gone comes off the list.
import { describe, expect, it } from 'vitest'
import { readdirSync, readFileSync, statSync } from 'fs'
import path from 'path'

const ROOT = path.resolve(__dirname, '../../src/web')

const SHOWN = 'only shown, never written back'
const ALLOWED: Record<string, { ops: string[], why: string }> = {
  'woke/shared/doc-store.ts': { ops: ['get-strict', 'put'], why: 'the store itself' },

  // Reads for a glance or a list.
  'woke/atlas/run-earnings.ts': { ops: ['get'], why: SHOWN },
  'woke/net-worth/WidgetNetWorth.vue': { ops: ['get'], why: SHOWN },
  'woke/search/WidgetSearch.vue': { ops: ['get'], why: SHOWN },
  'woke/session-story/GlanceBar.vue': { ops: ['get'], why: SHOWN },
  'woke/shared/map-history.ts': { ops: ['get', 'get-strict', 'list'], why: SHOWN },
  'woke/shared/stash-gains.ts': { ops: ['get', 'get-strict'], why: 'shown; the strict read is for net-worth/store.ts' },
  'woke/net-worth/line-out-store.ts': { ops: ['get'], why: 'the copy an older version kept in the other folder' },

  // Written whole from what's in memory, never from the file.
  'woke/net-worth/NetWorthPanel.vue': { ops: ['put'], why: 'the listings\' worth, worked out new each time' },
  'woke/net-worth/RunSummary.vue': { ops: ['put'], why: 'the last run, replaced whole' },
  'woke/net-worth/pending-store.ts': { ops: ['put'], why: 'the dock\'s glance, worked out new each time' },

  // Their own rules.
  'woke/campaign/run-timeline-store.ts': { ops: ['delete', 'exists', 'get', 'get-strict', 'put'], why: 'one document per run, deleted with it' },
  'woke/loot-filter/history-file.ts': { ops: ['get-strict', 'put'], why: 'undo steps: ones made before the file is read can\'t be put on top of its own' },
  'woke/loot-filter/move-log.ts': { ops: ['delete', 'get-strict', 'put'], why: 'an index and day files written together, old days deleted' },
  'woke/loot-filter/poe2/store.ts': { ops: ['get-strict', 'put'], why: 'undo steps, as history-file.ts' },
  'woke/loot-filter/poe2/shadow/store.ts': { ops: ['get-strict', 'put'], why: 'not moved yet' },
  'woke/loot-filter/store.ts': { ops: ['delete', 'get', 'put'], why: 'not moved yet' },
  'woke/net-worth/run-store.ts': { ops: ['get', 'get-strict', 'put'], why: 'a run shows only once it\'s saved' },
  'woke/net-worth/store.ts': { ops: ['get', 'get-strict', 'put'], why: 'not moved yet' },
  'woke/session-story/store.ts': { ops: ['get', 'get-strict', 'put'], why: 'tonight: a longer night in the file is never replaced by a later read\'s' }
}

function files (dir: string): string[] {
  return readdirSync(dir).flatMap(name => {
    const p = path.join(dir, name)
    if (statSync(p).isDirectory()) return files(p)
    return /\.(vue|ts)$/.test(name) ? [p] : []
  })
}

describe('saved documents', () => {
  it('are read and written through docStore, or by a file listed here', () => {
    const found: Record<string, string[]> = {}
    for (const file of files(ROOT)) {
      const ops = [...readFileSync(file, 'utf-8').matchAll(/['"`]doc-(get-strict|get|put|list|delete|exists)['"`]/g)].map(m => m[1])
      if (ops.length) found[path.relative(ROOT, file).replace(/\\/g, '/')] = [...new Set(ops)].sort()
    }
    expect(found, 'use docStore (woke/shared/doc-store.ts) instead of doc-get / doc-put').toEqual(
      Object.fromEntries(Object.entries(ALLOWED).map(([f, a]) => [f, a.ops])))
  })
})
