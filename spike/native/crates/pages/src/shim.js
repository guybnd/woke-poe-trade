// Runs before today's page. Its line to the app goes through the browser's
// message channel; the app hears which windows show, and where. What the page
// had from Electron alone is here: <webview>, places in screen pixels, and a
// price check asked for from inside a tool.
(() => {
  const { key, native } = /*setup*/{ key: null, native: [] }
  // renderer/src/web/woke/shared/native.ts reads it.
  window.wokeNative = native
  const own = 'wss://woke.invalid/events'
  const app = window.chrome.webview
  const say = text => { app.postMessage(text) }
  const tellApp = what => { say('!' + JSON.stringify(what)) }
  // renderer/src/web/woke/shared/native.ts says it when a tool opens.
  window.wokeTell = tellApp
  let overlayKey = key
  let panelKeys = new Set()
  const post = window.setTimeout
  /*unsaved*/

  // ---- The line to the app ----

  // The app counts in real pixels from the page's corner, the page in its own
  // from the screen's.
  const toApp = p => ({ x: (p.x - window.screenX) * devicePixelRatio, y: (p.y - window.screenY) * devicePixelRatio })
  const fromApp = p => ({ x: window.screenX + p.x / devicePixelRatio, y: window.screenY + p.y / devicePixelRatio })

  const readAhead = {
    'OVERLAY->MAIN::woke-panel-keys': p => { panelKeys = new Set(p.keys) },
    'CLIENT->MAIN::update-host-config': p => { overlayKey = p.overlayKey },
    'OVERLAY->MAIN::woke-hover-zones': p => {
      const z = devicePixelRatio
      for (const r of p.zones) { const c = toApp(r); r.px = [c.x, c.y, r.width * z, r.height * z] }
      return true
    }
  }

  const Real = window.WebSocket
  class Line {
    readyState = 0
    constructor () {
      app.addEventListener('message', e => {
        if (typeof e.data !== 'string') return
        if (e.data[0] === '!') { heard(JSON.parse(e.data.slice(1))); return }
        let text = e.data
        if (text.includes('"px":')) {
          const event = JSON.parse(text)
          if (event.payload?.px) event.payload.position = fromApp(event.payload.px)
          text = JSON.stringify(event)
        }
        if (text.startsWith('{"name":"MAIN->CLIENT::config-changed"')) this.kept.came(JSON.parse(text).payload.contents)
        else this.onmessage?.({ data: text })
      })
      const hear = (name, payload) => { this.onmessage?.({ data: JSON.stringify({ name, payload }) }) }
      this.kept = unsavedKept({
        hear: contents => { hear('MAIN->CLIENT::config-changed', { contents }) },
        tell: {
          theirs: contents => { for (const kind of opensNatively(contents)) asked.add(kind) },
          ask: () => { hear('MAIN->CLIENT::config-flush', null) },
          save: contents => { say(JSON.stringify({ name: 'CLIENT->MAIN::save-config', payload: { contents, isTemporary: false, quiet: true } })) }
        }
      })
      post(() => { this.readyState = 1; tellApp({ line: true }); this.onopen?.() })
    }

    send (text) {
      const name = /^\{"name":"([^"]+)"/.exec(text)?.[1]
      if (name === 'CLIENT->MAIN::save-config' || name === 'CLIENT->MAIN::config-flushed') {
        if (this.kept.said(name, JSON.parse(text).payload)) return
      }
      const first = readAhead[name]
      if (first) {
        const event = JSON.parse(text)
        if (first(event.payload)) text = JSON.stringify(event)
      }
      say(text)
    }

    close () {}
  }
  window.WebSocket = new Proxy(Real, { construct: (_, args) => String(args[0]).startsWith(own) ? new Line() : new Real(...args) })

  // The page's own price check is off: one asked for in a tool goes to the app's.
  const dispatch = EventTarget.prototype.dispatchEvent
  EventTarget.prototype.dispatchEvent = function (e) {
    if (e.type === 'MAIN->CLIENT::item-text' && e.detail?.target === 'price-check' && native.includes('price-check')) {
      const { clipboard, item, position, live, focusOverlay, listing } = e.detail
      const at = toApp(position ?? { x: window.screenX, y: window.screenY })
      let whole = null
      try { whole = item === undefined ? null : JSON.parse(JSON.stringify(item)) } catch {}
      tellApp({ priceCheck: { clipboard, item: whole, px: at, live: live === true, focusOverlay: focusOverlay !== false, listing } })
      return true
    }
    return dispatch.call(this, e)
  }

  // ---- The look ----

  // The native windows wear what Settings › Look keeps in this page's storage:
  // all of it now, and again whenever one of them changes, here or in the setup window.
  const looks = /*looks*/[]
  let looked = ''
  const tellLook = () => {
    const all = {}
    for (const k of looks) { const v = localStorage.getItem(k); if (v !== null) all[k] = v }
    const text = JSON.stringify(all)
    if (text !== looked) { looked = text; tellApp({ look: all }) }
  }
  if (looks.length) {
    for (const name of ['setItem', 'removeItem', 'clear']) {
      const real = Storage.prototype[name]
      Storage.prototype[name] = function (...args) {
        const out = real.apply(this, args)
        if (this === localStorage && (name === 'clear' || looks.includes(String(args[0])))) tellLook()
        return out
      }
    }
    window.addEventListener('storage', e => { if (e.storageArea === localStorage) tellLook() })
    tellLook()
  }

  // ---- What is native, or the app's to do ----

  const css = new CSSStyleSheet()
  const hidden = ['#overlay-window > div:first-child', '.w-backdrop', '[data-woke-launch-toast]', '#overlay-window > .bg-blue-600',
    ...(native.includes('menu') ? ['[data-dock-row]'] : []), ...native.map(k => `[data-wm-type="${k}"]`)]
  css.replaceSync(`${hidden.join(', ')} { display: none !important } webview { display: flex }`)
  document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]

  // As main reads keys before the page does. Only real ones: Escape for a box on
  // the dock is sent to that box by the page itself.
  window.addEventListener('keydown', e => {
    if (!e.isTrusted) return
    const plain = e.code.replace(/^(Key|Digit)/, '')
    const code = [[e.ctrlKey, 'Ctrl'], [e.shiftKey, 'Shift'], [e.altKey, 'Alt']].filter(k => k[0]).map(k => k[1] + ' + ').join('') + plain
    if (code === 'Escape' || code === 'Ctrl + W' || code === overlayKey) {
      say(JSON.stringify({ name: 'OVERLAY->MAIN::focus-game' }))
    } else if (panelKeys.has(code)) {
      if (!e.repeat) tellApp({ panelKey: code })
    } else return
    e.preventDefault()
    e.stopImmediatePropagation()
  }, true)

  // ---- <webview>: another site inside a window ----
  //
  // The app shows it in a browser window of its own over the tag's place. The
  // tag has the parts of Electron's that the page uses.

  const sites = new Map()
  const waiting = new Map()
  let count = 0
  const NOT_YET = 'The WebView must be attached to the DOM and the dom-ready event emitted before this method can be called.'

  function makeSite (el) {
    const site = { id: 0, el, src: '', url: '', title: '', ready: false, place: '' }
    const ask = (what, more) => {
      if (!site.id || !site.ready) return Promise.reject(new Error(NOT_YET))
      const call = ++count
      return new Promise((resolve, reject) => {
        waiting.set(call, { resolve, reject, id: site.id })
        tellApp({ site: { id: site.id, call, ...{ [what]: more } } })
      })
    }
    const set = el.setAttribute.bind(el)
    const go = url => {
      url = String(url ?? '')
      set('src', url)
      site.src = url
      if (site.id && url) tellApp({ site: { id: site.id, go: url } })
    }
    el.setAttribute = (name, value) => { if (name === 'src') go(value); else set(name, value) }
    Object.defineProperty(el, 'src', { get: () => site.src, set: go, configurable: true })
    const now = value => { if (!site.id) throw new Error(NOT_YET); return value() }
    el.getURL = () => now(() => site.url)
    el.getTitle = () => now(() => site.title)
    el.reload = () => now(() => { tellApp({ site: { id: site.id, reload: true } }) })
    el.executeJavaScript = code => ask('run', String(code))
    el.insertCSS = text => ask('css', String(text))
    el.site = site
    return el
  }
  const create = Document.prototype.createElement
  Document.prototype.createElement = function (tag, options) {
    const el = create.call(this, tag, options)
    return String(tag).toLowerCase() === 'webview' ? makeSite(el) : el
  }

  // Electron starts a tag's page once it is in the document, and ends it when it leaves.
  function placeSites () {
    for (const el of document.getElementsByTagName('webview')) {
      if (!el.site || el.site.id) continue
      el.site.id = ++count
      sites.set(el.site.id, el.site)
      grown.observe(el)
      tellApp({ site: { id: el.site.id, open: el.site.src || 'about:blank' } })
    }
    for (const [id, site] of sites) {
      if (!site.el.isConnected) {
        sites.delete(id)
        grown.unobserve(site.el)
        for (const [call, w] of waiting) if (w.id === id) { waiting.delete(call); w.reject(new Error('The page is gone')) }
        Object.assign(site, { id: 0, ready: false, place: '' })
        tellApp({ site: { id, shut: true } })
        continue
      }
      const place = placeOf(site.el)
      const text = JSON.stringify(place)
      if (text !== site.place) { site.place = text; tellApp({ site: { id, place } }) }
    }
  }
  // Where it shows, in real pixels, cut to what its parents show of it; null: nowhere.
  function placeOf (el) {
    const r = el.getBoundingClientRect()
    let [l, t, right, b] = [r.left, r.top, r.right, r.bottom]
    if (r.width < 2 || r.height < 2 || getComputedStyle(el).visibility === 'hidden') return null
    for (let p = el.parentElement; p; p = p.parentElement) {
      const style = getComputedStyle(p)
      if (Number(style.opacity) === 0) return null
      if (style.overflow === 'visible') continue
      const q = p.getBoundingClientRect()
      ;[l, t, right, b] = [Math.max(l, q.left), Math.max(t, q.top), Math.min(right, q.right), Math.min(b, q.bottom)]
    }
    if (right - l < 2 || b - t < 2) return null
    const z = devicePixelRatio
    return [l, t, right - l, b - t].map(v => Math.round(v * z))
  }

  function heard ({ site: said }) {
    if (!said) return
    if (said.call) {
      const w = waiting.get(said.call)
      waiting.delete(said.call)
      if (said.error != null) w?.reject(new Error(said.error))
      else w?.resolve(said.value ?? undefined)
      return
    }
    const site = sites.get(said.id)
    if (!site) return
    if (said.url != null) site.url = said.url
    if (said.title != null) site.title = said.title
    if (said.event === 'dom-ready') site.ready = true
    if (!said.event) return
    const e = new Event(said.event)
    dispatch.call(site.el, Object.assign(e, said.detail))
  }

  // ---- Where the page draws ----

  // Room for a window's shadow.
  const PAD = 40
  function spots () {
    const out = []
    const take = (el, deep) => {
      if (el.nodeType !== 1 || el.tagName === 'SCRIPT' || el.tagName === 'STYLE') return
      const style = getComputedStyle(el)
      if (style.display === 'none' || style.visibility === 'hidden') return
      const r = el.getBoundingClientRect()
      const none = r.width < 1 || r.height < 1
      const all = r.width >= innerWidth * 0.98 && r.height >= innerHeight * 0.98
      // A layer over everything that takes clicks (behind an open menu) counts whole.
      if (!none && !(all && (style.pointerEvents === 'none' || el.id || deep < 2))) out.push([r.left - PAD, r.top - PAD, r.width + PAD * 2, r.height + PAD * 2])
      else if (deep < 6) for (const c of el.children) take(c, deep + 1)
    }
    const overlay = document.getElementById('overlay-window')
    for (const el of document.body?.children ?? []) if (!el.contains(overlay)) take(el, 2)
    for (const el of overlay?.children ?? []) take(el, 2)
    const px = devicePixelRatio
    return out.map(r => r.map(v => Math.round(v * px)))
  }
  function shown () {
    const out = []
    for (const el of document.querySelectorAll('#overlay-window > [data-wm-type]')) if (getComputedStyle(el).display !== 'none') out.push(el.dataset.wmType)
    return out
  }
  // A window the app draws, asked for on the page ("open its rule").
  let asked = new Set()
  // One the app opened itself isn't asked for. The page draws nothing at rest, so
  // the first look after it can still see one that has been shut since, and it
  // goes from here only once the page no longer shows it.
  const opensNatively = contents => JSON.parse(contents).widgets.filter(w => w.wmWants === 'show' && native.includes(w.wmType)).map(w => w.wmType)
  function askedFor () {
    const now = new Set()
    for (const el of document.querySelectorAll('#overlay-window > [data-wm-type]')) {
      const kind = el.dataset.wmType
      if (native.includes(kind) && kind !== 'menu' && kind !== 'price-check' && el.style.display !== 'none') now.add(kind)
    }
    for (const kind of now) if (!asked.has(kind)) tellApp({ open: kind })
    asked = now
  }
  let last = ''
  let held = false
  let due = 0
  function tell () {
    due = 0
    if (!document.body) return
    placeSites()
    askedFor()
    // Held: a window being dragged moves faster than its place is told.
    const now = JSON.stringify({ shown: shown(), spots: held ? null : spots() })
    if (now !== last) { last = now; say('!' + now) }
  }
  const soon = () => { due ||= requestAnimationFrame(tell) }
  const grown = new ResizeObserver(soon)
  new MutationObserver(soon).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ['style', 'class', 'hidden'] })
  window.addEventListener('resize', soon)
  // The app forgets what shows when it hides the browser, and hidden there are
  // no frames to say it changed: said anew once it's back.
  document.addEventListener('visibilitychange', () => {
    if (due) { cancelAnimationFrame(due); due = 0 }
    last = ''
    if (!document.hidden) soon()
  })
  document.addEventListener('scroll', () => { if (sites.size) soon() }, true)
  window.addEventListener('pointerdown', () => { held = true; tell() }, true)
  for (const end of ['pointerup', 'pointercancel', 'blur']) window.addEventListener(end, () => { held = false; soon() }, true)
  for (const end of ['transitionend', 'animationend']) document.addEventListener(end, soon, true)
})()
