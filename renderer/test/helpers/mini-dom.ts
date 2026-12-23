// Mounts a component in Node with working clicks: Vue's own renderer over a
// small tree of plain objects, for tests that press buttons in a screen. No
// layout, no CSS: a class is the name the component gave it ($style.active).
import { createRenderer, h } from 'vue'
import type { Component } from 'vue'

export class MiniNode {
  parent: MiniNode | null = null
  children: MiniNode[] = []
  props: Record<string, any> = {}
  style: Record<string, any> = { setProperty () {}, removeProperty () {}, getPropertyValue: () => '' }
  dataset: Record<string, string> = {}
  text = ''
  value: any = ''
  scrolled = 0
  constructor (readonly tag: string) {}

  get tagName () { return this.tag.toUpperCase() }
  get isConnected () { return true }
  get offsetHeight () { return 0 }
  get textContent (): string { return this.tag === '#text' ? this.text : this.children.map(c => c.textContent).join('') }
  get parentElement () { return this.parent }
  get classes (): string[] {
    // CSS module names come hashed in tests ("_active_1a2b3c").
    return String(this.props.class ?? '').split(/\s+/).filter(Boolean).map(c => c.replace(/^_(.+)_[^_]+$/, '$1'))
  }

  get classList () { return { add () {}, remove () {}, toggle () {}, contains: (c: string) => this.classes.includes(c) } }
  addEventListener () {}
  removeEventListener () {}
  setAttribute (k: string, v: unknown) { this.props[k] = v }
  removeAttribute (k: string) { delete this.props[k] }
  toggleAttribute (k: string, on: boolean) { if (on) this.props[k] = ''; else delete this.props[k] }
  getAttribute (k: string) { return this.props[k] ?? null }
  hasAttribute (k: string) { return this.props[k] != null }
  getBoundingClientRect () { return { left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 } }
  scrollIntoView () { this.scrolled++ }
  contains (n: MiniNode | null) { for (let x = n; x; x = x.parent) if (x === this) return true; return false }
  closest () { return null }
  focus () {}
  blur () { this.fire('blur') }

  all (test: (n: MiniNode) => boolean): MiniNode[] {
    return this.children.flatMap(c => [...(c.tag[0] !== '#' && test(c) ? [c] : []), ...c.all(test)])
  }

  // [attr], [attr="x"] and [attr~="x"], one at a time: what the code under test asks for.
  querySelectorAll (sel: string): MiniNode[] {
    const m = /^\[([\w-]+)(?:(~?=)"(.*)")?\]$/.exec(sel)
    if (!m) return []
    return this.all(n => {
      const v = n.props[m[1]]
      if (v == null) return false
      return !m[2] || (m[2] === '=' ? String(v) === m[3] : String(v).split(' ').includes(m[3]))
    })
  }

  querySelector (sel: string): MiniNode | null { return this.querySelectorAll(sel)[0] ?? null }
  byClass (name: string) { return this.all(n => n.classes.includes(name)) }
  byText (tag: string, text: string) { return this.all(n => n.tag === tag && n.textContent.trim() === text)[0] }

  // Runs the handlers a template put on the element, with a stand-in event.
  fire (event: string, over: Record<string, unknown> = {}) {
    const e = { target: this, currentTarget: this, preventDefault () {}, stopPropagation () {}, shiftKey: false, ctrlKey: false, button: 0, clientX: 0, clientY: 0, ...over }
    const key = `on${event[0].toUpperCase()}${event.slice(1)}`
    for (const h of [this.props[key]].flat()) if (h) h(e)
  }
}

// The page's own things a component may touch while loading or mounting. Set as
// this file loads: import it before the component.
{
  const g = globalThis as any
  const body = new MiniNode('body')
  const none = { addEventListener () {}, removeEventListener () {} }
  g.window ??= Object.assign(g, { innerWidth: 1920, innerHeight: 1080, ...none })
  g.document ??= { ...none, body, documentElement: new MiniNode('html'), activeElement: body, createElement: (t: string) => new MiniNode(t), querySelector: () => null, querySelectorAll: () => [], hidden: false }
  g.CSS ??= { escape: (s: string) => s }
  for (const c of ['ResizeObserver', 'IntersectionObserver', 'MutationObserver']) g[c] ??= class { observe () {} unobserve () {} disconnect () {} }
  for (const c of ['Node', 'Element', 'HTMLElement', 'HTMLImageElement', 'HTMLInputElement']) g[c] ??= class {}
  g.requestAnimationFrame ??= (fn: () => void) => setTimeout(fn, 0)
  g.cancelAnimationFrame ??= (id: number) => { clearTimeout(id) }
  g.getComputedStyle ??= () => ({ getPropertyValue: () => '' })
  g.matchMedia ??= () => ({ matches: false, ...none })
}

const { createApp } = createRenderer<MiniNode, MiniNode>({
  createElement: tag => new MiniNode(tag),
  createText: text => Object.assign(new MiniNode('#text'), { text }),
  createComment: () => new MiniNode('#comment'),
  setText (node, text) { node.text = text },
  setElementText (el, text) { el.children = [Object.assign(new MiniNode('#text'), { text, parent: el })] },
  insert (child, parent, anchor) {
    if (child.parent) child.parent.children = child.parent.children.filter(c => c !== child)
    const at = anchor ? parent.children.indexOf(anchor) : -1
    if (at < 0) parent.children.push(child)
    else parent.children.splice(at, 0, child)
    child.parent = parent
  },
  remove (child) {
    if (child.parent) child.parent.children = child.parent.children.filter(c => c !== child)
    child.parent = null
  },
  parentNode: node => node.parent,
  nextSibling: node => node.parent?.children[node.parent.children.indexOf(node) + 1] ?? null,
  querySelector: () => new MiniNode('body'),
  patchProp (el, key, _prev, next) {
    if (next == null) delete el.props[key]
    else el.props[key] = next
    if (key === 'value') el.value = next
  }
})

// `props` may be shallowReactive: changing one re-renders, as a parent does.
export function mountMini (component: Component, props: object) {
  const root = new MiniNode('root')
  const app = createApp({ render: () => h(component as any, { ...props }) })
  const warnings: string[] = []
  app.config.warnHandler = m => { warnings.push(m) }
  app.mount(root)
  return { root, app, warnings }
}
