// Runs before today's page: its line to the app goes through the browser's
// message channel, and the app hears which tool windows show, and where.
(() => {
  const own = 'wss://woke.invalid/events'
  const app = window.chrome.webview
  const say = text => { app.postMessage(text) }
  const OVERLAY_KEY = /*key*/null
  let panelKeys = new Set()

  const Real = window.WebSocket
  class Line {
    constructor () {
      app.addEventListener('message', e => { this.onmessage?.({ data: e.data }) })
      setTimeout(() => { this.onopen?.() })
    }

    send (text) {
      if (text.includes('OVERLAY->MAIN::woke-panel-keys')) {
        const { name, payload } = JSON.parse(text)
        if (name === 'OVERLAY->MAIN::woke-panel-keys') panelKeys = new Set(payload.keys)
      }
      say(text)
    }

    close () {}
  }
  window.WebSocket = new Proxy(Real, { construct: (_, args) => String(args[0]).startsWith(own) ? new Line() : new Real(...args) })

  // What is native, or the app's to do: the dock, the shade, the click beside everything.
  const css = new CSSStyleSheet()
  css.replaceSync(`#overlay-window > div:first-child, .w-backdrop, [data-dock-row], [data-woke-launch-toast], #overlay-window > .bg-blue-600,
    [data-wm-type="menu"], [data-wm-type="price-check"], [data-wm-type="woke-loot-filter"] { display: none !important }`)
  document.adoptedStyleSheets = [...document.adoptedStyleSheets, css]

  // As main reads keys before the page does. Only real ones: Escape for a box on
  // the dock is sent to that box by the page itself.
  window.addEventListener('keydown', e => {
    if (!e.isTrusted) return
    const plain = e.code.replace(/^(Key|Digit)/, '')
    const code = [[e.ctrlKey, 'Ctrl'], [e.shiftKey, 'Shift'], [e.altKey, 'Alt']].filter(k => k[0]).map(k => k[1] + ' + ').join('') + plain
    if (code === 'Escape' || code === 'Ctrl + W' || code === OVERLAY_KEY) {
      say(JSON.stringify({ name: 'OVERLAY->MAIN::focus-game' }))
    } else if (panelKeys.has(code)) {
      if (!e.repeat) say('!' + JSON.stringify({ panelKey: code }))
    } else return
    e.preventDefault()
    e.stopImmediatePropagation()
  }, true)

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
  let last = ''
  let held = false
  let due = 0
  function tell () {
    due = 0
    if (!document.body) return
    // Held: a window being dragged moves faster than its place is told.
    const now = '!' + JSON.stringify({ shown: shown(), spots: held ? null : spots() })
    if (now !== last) { last = now; say(now) }
  }
  const soon = () => { due ||= requestAnimationFrame(tell) }
  new MutationObserver(soon).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ['style', 'class', 'hidden'] })
  window.addEventListener('resize', soon)
  window.addEventListener('pointerdown', () => { held = true; tell() }, true)
  for (const end of ['pointerup', 'pointercancel', 'blur']) window.addEventListener(end, () => { held = false; soon() }, true)
  for (const end of ['transitionend', 'animationend']) document.addEventListener(end, soon, true)
})()
