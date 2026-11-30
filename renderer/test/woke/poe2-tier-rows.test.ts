// PoE 2's II/III marks on Greater/Perfect orbs show on every row with the
// item's art, not only the instant card (Guy's pick P12 A, 2026-12-01).
import { afterAll, beforeAll, describe, expect, it } from 'vitest'
import { createSSRApp, h } from 'vue'
import type { Component } from 'vue'
import { renderToString } from 'vue/server-renderer'
import * as Data from '@/assets/data'
import { readFileSync } from 'node:fs'
import path from 'node:path'

async function render (c: Component, props: Record<string, unknown>) {
  const app = createSSRApp({ render: () => h(c, props) })
  app.directive('item-tip', {})
  return (await renderToString(app)).replace(/<!--[\s\S]*?-->/g, '')
}

describe('tier marks on item rows', () => {
  beforeAll(async () => {
    Data.useGameData('poe2')
    await Data.init('en')
  })
  afterAll(() => Data.useGameData('poe1'))

  it('marks a Greater orb on its own art', async () => {
    const { default: TierMark } = await import('@/web/woke/poe2/TierMark.vue')
    expect(await render(TierMark, { name: 'Greater Chaos Orb' })).toContain('>II<')
    expect(await render(TierMark, { name: 'Perfect Chaos Orb' })).toContain('>III<')
    expect(await render(TierMark, { name: 'Chaos Orb' })).not.toContain('poe2-tier-mark')
  })

  it('WItemRow, the related rows and the bulk verdict draw it (PoE 2 only)', () => {
    // WItemRow needs a DOM to render here; its source says where the mark goes.
    const src = (f: string) => readFileSync(path.resolve(__dirname, '../../src/web', f), 'utf8')
    expect(src('woke/ui/WItemRow.vue')).toMatch(/v-if="art !== false && poe2"[^\n]*<TierMark :name="item\?\.name" \/>/)
    expect(src('price-check/related-items/RelatedItems.vue')).toMatch(/<PriceArt v-if="poe2"[^>]*:name="row\.info\.refName"/)
    expect(src('woke/price-insight/BulkVerdict.vue')).toMatch(/<PriceArt v-if="itemIcon && poe2"/)
  })

  it('the price art the related rows and bulk verdict use marks it too', async () => {
    const { default: PriceArt } = await import('@/web/woke/price-insight/PriceArt.vue')
    expect(await render(PriceArt, { src: '/x.png', name: 'Perfect Exalted Orb' })).toContain('>III<')
  })
})
