// The app's settings replace the page's whole. What the page changed and hasn't
// told yet (a tool it just opened) is put back on top, and told. Read by
// shim.js; tested in renderer/test/woke/native-unsaved.test.ts.
function unsavedKept ({ hear, tell }) {
  const same = (a, b) => JSON.stringify(a) === JSON.stringify(b)
  const isObj = v => typeof v === 'object' && v !== null && !Array.isArray(v)
  const byId = l => Array.isArray(l) && l.every(v => isObj(v) && Number.isInteger(v.wmId))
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
      const at = (l, id) => l.find(w => w.wmId === id)
      return [...new Set([...app, ...page].map(w => w.wmId))]
        .map(id => one(at(b, id), at(app, id), at(page, id))).filter(w => w !== undefined)
    }
    return app === undefined ? page : app
  }

  let last = null
  let echoes = []
  let asking = false
  let mine = null
  return {
    // The page's words to the app. True: they were only an answer to this.
    said (name, payload) {
      if (name === 'CLIENT->MAIN::save-config' && !payload.isTemporary) {
        if (asking) mine = payload.contents
        else {
          last = payload.contents
          if (!payload.quiet) echoes = [...echoes, last].slice(-8)
        }
      }
      return asking && (name === 'CLIENT->MAIN::save-config' || name === 'CLIENT->MAIN::config-flushed')
    },
    // The app's settings, on their way to the page.
    came (contents) {
      const echo = echoes.indexOf(contents)
      const base = last
      if (echo !== -1) {
        // The page knows its own save by its text.
        echoes = echoes.slice(echo + 1)
        hear(contents)
        return
      }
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
      echoes = []
      last = whole
      hear(whole)
      if (whole !== contents) tell.save(whole)
    }
  }
}
