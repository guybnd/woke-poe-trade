// The app's settings replace the page's whole. What the page changed and hasn't
// told yet (a tool it just opened) is put back on top, and told. Read by
// shim.js; tested in renderer/test/woke/native-unsaved.test.ts.
function unsavedKept ({ hear, tell }) {
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b)
  const isObj = v => typeof v === 'object' && v !== null && !Array.isArray(v)
  // Tools, and what a tool keeps a list of by id, such as Map mods' profiles.
  const idOf = v => !isObj(v) ? undefined : Number.isInteger(v.wmId) ? v.wmId : Number.isInteger(v.id) || typeof v.id === 'string' ? v.id : undefined
  const byId = l => Array.isArray(l) && l.every(v => idOf(v) !== undefined) && new Set(l.map(idOf)).size === l.length
  const bare = w => Array.isArray(w.wmFlags) && w.wmFlags.includes('uninitialized')
  // As settings/src/merge.rs, the app's word first.
  const one = (b, app, page) => {
    if (same(page, b) || same(page, app)) return app
    if (same(app, b)) return page
    // A tool one side has bare: the filled in one, whole (merge.rs says why).
    if (isObj(app) && isObj(page) && Number.isInteger(app.wmId) && app.wmType === page.wmType && bare(app) !== bare(page) && !(b && bare(b))) {
      return { ...(bare(app) ? page : app), wmWants: b ? one(b.wmWants, app.wmWants, page.wmWants) : app.wmWants }
    }
    if (isObj(b) && isObj(app) && isObj(page)) {
      const out = {}
      for (const k of new Set([...Object.keys(app), ...Object.keys(page)])) {
        const v = one(b[k], app[k], page[k])
        if (v !== undefined) out[k] = v
      }
      return out
    }
    if (byId(b) && byId(app) && byId(page)) {
      const at = (l, id) => l.find(v => idOf(v) === id)
      // Whoever put them in another order has it their way.
      const moved = !same(app.map(idOf), b.map(idOf))
      return [...new Set((moved ? [...app, ...page] : [...page, ...app]).map(idOf))]
        .map(id => one(at(b, id), at(app, id), at(page, id))).filter(w => w !== undefined)
    }
    return app === undefined ? page : app
  }

  // What the app and the page both had when they went their own ways: the app's last
  // settings, or the last save of the page that the app had heard by then. Null: not known yet.
  let base = null
  // Saves the app may not have heard yet, by their number since the page loaded.
  let sent = 0
  let waiting = []
  const KEEPS = 64
  let echoes = []
  let asking = false
  let mine = null
  const saves = (contents) => {
    sent++
    // The same again: heard with the first of them.
    if (waiting.at(-1)?.contents === contents) return
    waiting.push({ nth: sent, contents })
    // The app answers each save, so this many wait only when it no longer listens.
    if (waiting.length > KEEPS) waiting.splice(-2, 1)
  }
  const heard = (test) => {
    const n = waiting.findLastIndex(test)
    if (n !== -1) base = waiting.splice(0, n + 1).at(-1).contents
  }
  return {
    // The app has this many of the page's saves, and nothing new for it.
    has (nth) { heard(w => w.nth <= nth) },
    // The page's words to the app. True: they were only an answer to this.
    said (name, payload) {
      if (name === 'CLIENT->MAIN::save-config' && !payload.isTemporary) {
        if (asking) mine = payload.contents
        else {
          saves(payload.contents)
          if (!payload.quiet) echoes = [...echoes, payload.contents].slice(-8)
        }
      }
      return asking && (name === 'CLIENT->MAIN::save-config' || name === 'CLIENT->MAIN::config-flushed')
    },
    // The app's settings, on their way to the page. `had`: how many of the page's saves
    // are in them (app/src/held.rs); all, from one that doesn't count. `from`:
    // what the page loaded with, the first time.
    came (contents, { had = Infinity, from = null } = {}) {
      const echo = echoes.indexOf(contents)
      if (echo !== -1) {
        // The page knows its own save by its text.
        echoes = echoes.slice(echo + 1)
        heard(w => w.contents === contents)
        hear(contents)
        return
      }
      base ??= from
      heard(w => w.nth <= had)
      tell.theirs?.(contents)
      asking = true
      mine = null
      try { tell.ask() } finally { asking = false }
      let whole = contents
      if (base !== null && mine !== null && mine !== base && mine !== contents) {
        const app = JSON.parse(contents)
        const kept = one(JSON.parse(base), app, JSON.parse(mine))
        if (!same(kept, app)) whole = JSON.stringify(kept)
      }
      // The app puts a save it hears only now together with these, so that is what both have then.
      if (base !== null) waiting = waiting.map(w => ({ nth: w.nth, contents: JSON.stringify(one(JSON.parse(base), JSON.parse(contents), JSON.parse(w.contents))) }))
      echoes = []
      base = contents
      hear(whole)
      if (whole !== contents) { saves(whole); tell.save(whole) }
    }
  }
}
