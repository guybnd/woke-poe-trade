// Ctrl+Space in PoE 2 finds its providers by file name (search/poe2/registry.ts):
// a provider in a file it doesn't look at would never show.
import { describe, expect, it } from 'vitest'
import fs from 'fs'
import path from 'path'
import { POE2_PROVIDER_FILES, byOrder } from '@/web/woke/search/poe2/registry'

const WOKE = path.join(__dirname, '../../src/web/woke')
const REGISTRY = path.join(WOKE, 'search/poe2')

function walk (dir: string): string[] {
  return fs.readdirSync(dir, { withFileTypes: true }).flatMap(d => d.isDirectory() ? walk(path.join(dir, d.name)) : [path.join(dir, d.name)])
}

describe('PoE 2 Ctrl+Space providers', () => {
  it('finds every module that exports a provider', () => {
    const found = new Set(POE2_PROVIDER_FILES.map(f => path.resolve(REGISTRY, f)))
    const providers = walk(WOKE).filter(f => /\.ts$/.test(f) && /export const provider: Poe2SearchProvider\b/.test(fs.readFileSync(f, 'utf8')))
    expect(providers.length).toBeGreaterThanOrEqual(9)
    for (const f of providers) expect(found, path.relative(WOKE, f)).toContain(f)
  })

  it('orders by order, then id; none goes after the rest', () => {
    const a = { id: 'a', lookup: () => () => [] }
    const b = { id: 'b', lookup: () => () => [] }
    const z = { id: 'z', order: 5, lookup: () => () => [] }
    expect([b, a, z].sort(byOrder).map(p => p.id)).toEqual(['z', 'a', 'b'])
  })
})
