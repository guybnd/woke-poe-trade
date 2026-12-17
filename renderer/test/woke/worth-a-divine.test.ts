// A price worth exactly one divine reads "1 div" in both games. worthADivine
// rounded the price but not the divine, so with a divine at 404.4 ex a Divine
// Orb read "404 ex" (Runeshape scan's "1x Divine Orb" chip, PR 1666).
import { createSSRApp, h } from 'vue'
import type { Component } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { describe, expect, it } from 'vitest'
import WPrice from '@/web/woke/ui/WPrice.vue'
import { formatChaos, worthADivine } from '@/web/woke/ui/format'

async function price (props: Record<string, unknown>) {
  const app = createSSRApp({ render: () => h(WPrice as Component, props) })
  const html = (await renderToString(app)).replace(/<!--[\s\S]*?-->/g, '')
  const text = html.replace(/<img[^>]*alt="([^"]+)"[^>]*>/g, ' $1').replace(/<[^>]+>/g, '').replace(/\s+/g, ' ').trim()
  return text
}

// PoE 2: the small unit is the exalt; here an exalt is 0.25c.
const EX = 0.25

describe('worth a divine, PoE 2 (exalts)', () => {
  for (const divEx of [404.6, 404.4]) {
    const divine = divEx * EX
    it(`divine at ${divEx} ex: 1 div reads "1 div"`, async () => {
      expect(worthADivine(divEx, divEx)).toBe(true)
      expect(await price({ chaos: divine, divine, exalt: EX })).toBe('1 div')
    })
    it(`divine at ${divEx} ex: 0.99 div stays in exalts`, async () => {
      expect(await price({ chaos: divine * 0.99, divine, exalt: EX })).toBe(`${Math.round(divEx * 0.99)} ex`)
    })
    it(`divine at ${divEx} ex: 1.01 div reads in divines`, async () => {
      expect(await price({ chaos: divine * 1.01, divine, exalt: EX })).toBe('1 div')
    })
  }
})

// formatChaos decides in chaos, where PoE 2's divine can be ~15: a price at
// 0.94 of a divine must not read "0.9 div" (rounded 14.5 -> 15 >= 15.49 -> 15).
describe('never under 1 div', () => {
  it('a small divine keeps prices under one in the small unit', () => {
    expect(formatChaos(14.5, 15.49, 'auto', 0.05)).toBe('290 ex')
    expect(formatChaos(15.49, 15.49, 'auto', 0.05)).toBe('1 div')
    expect(formatChaos(9.96, 10.49, 'auto', 0)).toBe('10 c')
    expect(formatChaos(0.96, 1.04, 'auto', 0)).toBe('1 c')
    expect(worthADivine(0.035, 0.044)).toBe(false)
  })
})

describe('worth a divine, PoE 1 (chaos)', () => {
  it('divine at 200c: 199.6c and 200c read "1 div"', async () => {
    expect(formatChaos(199.6, 200, 'auto', 0)).toBe('1 div')
    expect(formatChaos(200, 200, 'auto', 0)).toBe('1 div')
    expect(await price({ chaos: 199.6, divine: 200, exalt: null })).toBe('1 div')
    expect(await price({ chaos: 200, divine: 200, exalt: null })).toBe('1 div')
    expect(formatChaos(199.4, 200, 'auto', 0)).toBe('199 c')
  })
  it('divine at 200.4c: 200.4c reads "1 div", 199.4c stays chaos', async () => {
    expect(formatChaos(200.4, 200.4, 'auto', 0)).toBe('1 div')
    expect(await price({ chaos: 200.4, divine: 200.4, exalt: null })).toBe('1 div')
    expect(formatChaos(199.4, 200.4, 'auto', 0)).toBe('199 c')
  })
})
