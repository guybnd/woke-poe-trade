/* eslint-disable @typescript-eslint/no-explicit-any -- a stand-in page and a component's own setup state */
// Runs a component's setup, watchers and lifecycle on a stand-in page, without
// drawing it: for tests of what a window does rather than how it looks.
import { createRenderer, h, nextTick, shallowReactive, ssrContextKey } from 'vue'
import { createI18n } from 'vue-i18n'
import { vi } from 'vitest'

const noop = () => {}
const node = (tag = '#') => ({ tag, children: [] as unknown[], parent: null as any, props: {} as Record<string, unknown>, text: '' })
const { createApp } = createRenderer<any, any>({
  insert (c, p) { p.children.push(c); c.parent = p },
  remove (c) { if (c.parent) c.parent.children = c.parent.children.filter((x: unknown) => x !== c) },
  createElement: t => node(t),
  createText: t => ({ ...node('#t'), text: t }),
  createComment: () => node('#c'),
  setText (n, t) { n.text = t },
  setElementText (n, t) { n.children = []; n.text = t },
  parentNode: n => n.parent,
  nextSibling: () => null,
  querySelector: () => null,
  patchProp (n, k, _o, v) { n.props[k] = v }
})

/** Call before importing the component. Undo with vi.unstubAllGlobals(). */
export function stubPage () {
  // Anything the imports ask of a page answers with itself.
  const any: any = new Proxy(function () {}, { get: (_t, k) => k === Symbol.toPrimitive ? () => '' : k === Symbol.iterator ? function * () {} : k === 'then' ? undefined : any, apply: () => any, set: () => true })
  vi.stubGlobal('document', any)
  vi.stubGlobal('ResizeObserver', class { observe = noop; unobserve = noop; disconnect = noop })
  vi.stubGlobal('window', Object.assign(globalThis.window ?? {}, { addEventListener: noop, removeEventListener: noop, innerWidth: 1920, innerHeight: 1080 }))
}

/** `state`: what setup returns. Change `props` to change the component's. */
export function mountSetup (component: any, given: Record<string, unknown>, provided: Record<string, unknown> = {}) {
  const props = shallowReactive({ ...given })
  const app = createApp({ render: () => h({ ...component, render: () => null }, { ...props }) })
  app.config.warnHandler = noop
  app.provide(ssrContextKey, {})
  for (const [k, v] of Object.entries(provided)) app.provide(k, v)
  app.use(createI18n({ legacy: false, locale: 'en', messages: { en: {} }, missingWarn: false, fallbackWarn: false }))
  app.mount(node())
  return { props, state: (app as any)._instance.subTree.component.setupState as any, unmount: () => { app.unmount() } }
}

export const settle = async (turns = 10) => { for (let i = 0; i < turns; i++) { await new Promise(resolve => setTimeout(resolve, 0)); await nextTick() } }
