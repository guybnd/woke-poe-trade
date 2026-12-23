// What a component's script sets up, by name, without drawing it: for the
// texts a screen works out itself. Stub `document` and `window` first
// (stubPage) when the component loads the theme.
import { createSSRApp, h } from 'vue'
import type { Component } from 'vue'
import { renderToString } from 'vue/server-renderer'
import { vi } from 'vitest'

export type Bag = Record<string, any>

export async function inside (comp: unknown, props: Record<string, unknown>, provide: Record<string, unknown> = {}): Promise<Bag> {
  const c = comp as { setup: (p: unknown, ctx: unknown) => Bag }
  let bag: Bag = {}
  const spy = { ...c, ssrRender: undefined, setup: (p: unknown, ctx: unknown) => { bag = c.setup(p, ctx); return () => null } }
  const app = createSSRApp({ render: () => h(spy as Component, props) })
  for (const [k, v] of Object.entries(provide)) app.provide(k, v)
  await renderToString(app)
  return bag
}

/** A page that takes anything: the theme and scale write to it as they load. */
export function stubPage () {
  const page: any = new Proxy(function () {}, { get: (_t, k) => k === Symbol.toPrimitive ? () => 0 : k === 'innerHeight' ? 1080 : page, apply: () => page, set: () => true })
  for (const k of ['document', 'window', 'matchMedia']) vi.stubGlobal(k, page)
  vi.stubGlobal('Element', class {})
}
