// A tool window's contents are built the first time it's shown (WPanel's
// `opened`, from the surrounding Widget), so the tools nobody opens cost no
// page elements or click handlers. The live side (it fills on opening, and
// stays filled after closing) is in testing/e2e/window-first-open.spec.ts.
import { createSSRApp, defineComponent, h } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { describe, expect, it, vi } from 'vitest'
import WPanel from '@/web/woke/ui/WPanel.vue'

async function render (cfg: Record<string, unknown> | null, built = vi.fn()) {
  const Inside = defineComponent({ setup () { built(); return () => h('i', 'inside') } })
  const app = createSSRApp({
    render: () => h(WPanel, { title: 'Market', resizable: true }, {
      default: () => h(Inside),
      tabs: () => 'tabs',
      footer: () => 'foot'
    })
  })
  if (cfg) app.provide('wokeWidgetConfig', cfg)
  const html = await renderToString(app)
  return { html, built }
}

describe('a window not opened yet', () => {
  it('has its frame and nothing in it', async () => {
    const { html, built } = await render({ opened: false })
    expect(html).toContain('data-w-panel')
    for (const part of ['Market', 'inside', 'tabs', 'foot', 'Resize']) expect(html).not.toContain(part)
    expect(built).not.toHaveBeenCalled()
  })

  it('is whole once it has been shown', async () => {
    const { html, built } = await render({ opened: true })
    for (const part of ['Market', 'inside', 'tabs', 'foot']) expect(html).toContain(part)
    expect(built).toHaveBeenCalledOnce()
  })

  it('is whole when nothing says otherwise: a panel outside a widget, or in an old one', async () => {
    expect((await render(null)).html).toContain('inside')
    expect((await render({})).html).toContain('inside')
  })
})
