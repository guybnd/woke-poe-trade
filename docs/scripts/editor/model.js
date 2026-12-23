// The website's content as the editor page sees it, and what an edit is.
// Shared by the page (editor.js) and the scripts that load it (build.mjs) and
// put its edits into the site (apply.mjs), so all three agree. No imports.
//
// content = {
//   page: { tagline: { both }, ... }                 texts at the top of the page
//   h: { <headline>: { name, line, step, off } }
//   f: { <feature>: { name, text, off, keys } }
//   tree: [{ id, subs: [{ key, name, off, ids }] }]  what is where, in order
// }
// A text is { both } or one for each game ({ poe1, poe2 }, or the one game that
// has it). `off` lists the games it is not shown in. Deleted = not in the tree.

export const GAMES = ['poe1', 'poe2']
export const GAME_NAMES = { poe1: 'PoE 1', poe2: 'PoE 2' }
export const LONGEST = 185
const FIELDS = { page: ['text'], h: ['name', 'line', 'step', 'off'], f: ['name', 'text', 'off'] }

export const same = (a, b) => stable(a) === stable(b)
// Key order is not kept by the page's store.
const stable = (v) => JSON.stringify(v, (_, x) => x && typeof x === 'object' && !Array.isArray(x)
  ? Object.fromEntries(Object.entries(x).sort(([a], [b]) => a < b ? -1 : 1))
  : x)
export const copy = (v) => JSON.parse(JSON.stringify(v))
const tidy = (t) => t && t.poe1 !== undefined && t.poe1 === t.poe2 ? { both: t.poe1 } : t
export const read = (t, game) => t[game] ?? t.both

// ---- From the site's files ----

export function contentOf ({ HEADLINES, FEATURES, page }) {
  const split = (h, field) => tidy(h.poe2?.[field] ? { poe1: h[field], poe2: h.poe2[field] } : { both: h[field] })
  return {
    page: Object.fromEntries(Object.entries(page).map(([k, text]) => [k, { text: { both: text } }])),
    h: Object.fromEntries(HEADLINES.map(h => [h.id, { name: split(h, 'name'), line: split(h, 'line'), step: h.step, off: h.off ?? [] }])),
    f: Object.fromEntries(FEATURES.map(f => [f.id, {
      name: { both: f.name },
      text: tidy(f.both !== undefined ? { both: f.both } : Object.fromEntries(GAMES.filter(g => f[g]).map(g => [g, f[g]]))),
      off: f.off ?? [],
      ...f.keys && { keys: f.keys }
    }])),
    tree: HEADLINES.map(h => ({ id: h.id, subs: h.subs.map(([name, ids, off]) => ({ key: `${h.id}/${name}`, name, off: off ?? [], ids: [...ids] })) }))
  }
}

// The games a feature has a text for.
export const gamesOf = (f) => GAMES.filter(g => read(f.text, g) !== undefined)

// ---- Edits: one per headline, feature or page text, and one for the tree ----

const idsIn = (tree) => tree.flatMap(h => h.subs.flatMap(s => s.ids))

// What was changed from `live`: { '<kind>.<id>': { set, was } }, by field.
export function editsOf (live, now) {
  const out = {}
  const kept = new Set([...now.tree.map(h => `h.${h.id}`), ...idsIn(now.tree).map(id => `f.${id}`), ...Object.keys(now.page).map(k => `page.${k}`)])
  for (const kind of Object.keys(FIELDS)) {
    for (const [id, item] of Object.entries(now[kind])) {
      if (!kept.has(`${kind}.${id}`) || !live[kind][id]) continue
      for (const field of FIELDS[kind]) {
        const [a, b] = [live[kind][id][field], item[field]].map(v => field === 'step' || field === 'off' ? v : tidy(v))
        if (same(a, b)) continue
        const e = out[`${kind}.${id}`] ??= { set: {}, was: {} }
        e.set[field] = b
        e.was[field] = a
      }
    }
  }
  if (!same(live.tree, now.tree)) out.tree = { set: now.tree, was: live.tree }
  return out
}

// The live content with the edits on it. `clashes`: what the site changed too
// since the edit was made ("<kind>.<id>.<field>").
export function withEdits (live, edits) {
  const now = copy(live)
  const clashes = []
  for (const [key, { set, was }] of Object.entries(edits)) {
    if (key === 'tree') { now.tree = mergeTree(live.tree, copy(set), was); continue }
    const dot = key.indexOf('.')
    const item = now[key.slice(0, dot)]?.[key.slice(dot + 1)]
    if (!item) continue
    for (const [field, value] of Object.entries(set)) {
      if (!same(item[field], was[field]) && !same(item[field], value)) clashes.push(`${key}.${field}`)
      item[field] = copy(value)
    }
  }
  return { content: now, clashes }
}

// Guy's arrangement, plus what the site gained since and minus what it lost.
function mergeTree (live, set, was) {
  if (same(live, was)) return set
  const had = new Set([...was.map(h => h.id), ...idsIn(was)])
  const has = new Set([...live.map(h => h.id), ...idsIn(live)])
  const names = new Map(was.flatMap(h => h.subs.map(s => [s.key, s])))
  const tree = set.filter(h => has.has(h.id))
  for (const h of tree) for (const s of h.subs) s.ids = s.ids.filter(id => has.has(id))
  live.forEach((h, i) => {
    let mine = tree.find(x => x.id === h.id)
    if (!mine) {
      if (had.has(h.id)) return // deleted here
      mine = { id: h.id, subs: [] }
      tree.splice(after(tree, live, i, x => x.id), 0, mine)
    }
    h.subs.forEach((s, j) => {
      const fresh = s.ids.filter(id => !had.has(id))
      let sub = tree.flatMap(x => x.subs).find(x => x.key === s.key)
      if (sub && names.has(s.key) && same(sub.off, names.get(s.key).off)) sub.off = [...s.off]
      if (!sub) {
        if (!fresh.length) return
        sub = { ...copy(s), ids: [] }
        mine.subs.splice(after(mine.subs, h.subs, j, x => x.key), 0, sub)
      }
      for (const id of fresh) sub.ids.splice(after(sub.ids, s.ids, s.ids.indexOf(id), x => x), 0, id)
    })
  })
  return tree
}
// Where item `i` of `from` goes in `list`: after the nearest one before it that is there.
function after (list, from, i, name) {
  for (let k = i - 1; k >= 0; k--) {
    const at = list.findIndex(x => name(x) === name(from[k]))
    if (at >= 0) return at + 1
  }
  return 0
}

// ---- The tree ----

export function placeOf (tree, id) {
  for (const h of tree) for (const s of h.subs) if (s.ids.includes(id)) return { h, s, i: s.ids.indexOf(id) }
}
// The list a headline ("h"), a subsection ("s") or a feature ("f") is in.
export function siblings (tree, kind, id) {
  if (kind === 'h') return { list: tree, i: tree.findIndex(h => h.id === id) }
  if (kind === 's') { const h = tree.find(h => h.subs.some(s => s.key === id)); return h && { list: h.subs, i: h.subs.findIndex(s => s.key === id) } }
  const at = placeOf(tree, id)
  return at && { list: at.s.ids, i: at.i }
}
export function remove (tree, kind, id) {
  const at = siblings(tree, kind, id)
  if (at && at.i >= 0) return at.list.splice(at.i, 1)[0]
}
// Puts one back where the site has it: deleted or moved.
export function putBack (tree, live, kind, id) {
  const from = siblings(live, kind, id)
  const name = (x) => kind === 'f' ? x : kind === 's' ? x.key : x.id
  const mine = remove(tree, kind, id)
  let list = tree
  if (kind === 's') {
    const h = live.find(h => h.subs.some(s => s.key === id)).id
    if (!tree.some(x => x.id === h)) putBack(tree, live, 'h', h)
    list = tree.find(x => x.id === h).subs
    if (list.some(s => s.key === id)) return
  }
  if (kind === 'f') {
    const { s } = placeOf(live, id)
    if (!tree.some(h => h.subs.some(x => x.key === s.key))) putBack(tree, live, 's', s.key)
    list = tree.flatMap(h => h.subs).find(x => x.key === s.key).ids
    if (list.includes(id)) return
  }
  const item = mine ?? copy(from.list[from.i])
  // What moved elsewhere since stays there.
  if (!mine && kind !== 'f') {
    const elsewhere = new Set(idsIn(tree))
    for (const s of kind === 's' ? [item] : item.subs) s.ids = s.ids.filter(x => !elsewhere.has(x))
    if (kind === 'h') item.subs = item.subs.filter(s => !tree.some(h => h.subs.some(x => x.key === s.key)))
  }
  list.splice(after(list, from.list, from.i, name), 0, item)
}

// ---- What changed, for people ----

// The fewest that moved to turn the order `a` into `b` (both the same items).
function moved (a, b) {
  const at = b.map(x => a.indexOf(x))
  const best = at.map(() => 1)
  const prev = at.map(() => -1)
  for (let i = 0; i < at.length; i++) for (let j = 0; j < i; j++) if (at[j] < at[i] && best[j] + 1 > best[i]) { best[i] = best[j] + 1; prev[i] = j }
  const still = new Set()
  for (let i = best.indexOf(Math.max(...best)); i >= 0 && b.length; i = prev[i]) still.add(b[i])
  return b.filter(x => !still.has(x))
}

const offText = (off, games) => games.every(g => off.includes(g)) ? 'Off' : off.length ? `Off in ${off.map(g => GAME_NAMES[g]).join(' and ')}` : 'On'

// [{ type: 'deleted' | 'off' | 'moved' | 'text' | 'size', kind, id, field, game, name, from, to }]
export function changesOf (live, now) {
  const out = []
  const nameOf = (c, kind, id) => kind === 'f' ? c.f[id].name.both : kind === 'h' ? read(c.h[id].name, 'poe1') : c.tree.flatMap(h => h.subs).find(s => s.key === id)?.name
  const where = (c, id) => { const p = placeOf(c.tree, id); return `${nameOf(c, 'h', p.h.id)} › ${p.s.name}` }
  const add = (type, kind, id, rest) => out.push({ type, kind, id, name: nameOf(type === 'deleted' ? live : now, kind, id), ...rest })

  const nowIds = new Set(idsIn(now.tree))
  const nowSubs = new Map(now.tree.flatMap(h => h.subs.map(s => [s.key, { s, h }])))
  for (const h of live.tree) {
    const goneHead = !now.tree.some(x => x.id === h.id)
    if (goneHead) add('deleted', 'h', h.id, { with: h.subs.flatMap(s => s.ids).filter(id => !nowIds.has(id)).map(id => nameOf(live, 'f', id)) })
    for (const s of h.subs) {
      const goneSub = !nowSubs.has(s.key)
      if (goneSub && !goneHead) add('deleted', 's', s.key, { where: nameOf(live, 'h', h.id), with: s.ids.filter(id => !nowIds.has(id)).map(id => nameOf(live, 'f', id)) })
      if (!goneSub) for (const id of s.ids) if (!nowIds.has(id)) add('deleted', 'f', id, { where: where(live, id) })
    }
  }

  for (const [key, { set, was }] of Object.entries(editsOf(live, now))) {
    if (key === 'tree') continue
    const [kind, id] = [key.slice(0, key.indexOf('.')), key.slice(key.indexOf('.') + 1)]
    for (const field of Object.keys(set)) {
      if (field === 'off') add('off', kind, id, { field, to: offText(set.off, kind === 'f' ? gamesOf(now.f[id]) : GAMES) })
      else if (field === 'step') add('size', kind, id, { field, from: was.step, to: set.step })
      else {
        const games = GAMES.filter(g => read(set[field], g) !== undefined && read(set[field], g) !== read(was[field], g))
        const one = games.length === 2 && read(set[field], 'poe1') === read(set[field], 'poe2') && read(was[field], 'poe1') === read(was[field], 'poe2')
        for (const g of one ? ['both'] : games) {
          const r = (t) => g === 'both' ? read(t, 'poe1') : read(t, g)
          out.push({ type: 'text', kind, id, field, game: g, name: kind === 'page' ? 'Top of the page' : nameOf(live, kind, id), from: r(was[field]), to: r(set[field]) })
        }
      }
    }
  }
  for (const s of live.tree.flatMap(h => h.subs)) {
    const mine = nowSubs.get(s.key)?.s
    if (mine && mine.name !== s.name) out.push({ type: 'text', kind: 's', id: s.key, field: 'name', game: 'both', name: s.name, from: s.name, to: mine.name })
    if (mine && !same(mine.off, s.off)) add('off', 's', s.key, { field: 'off', to: offText(mine.off, GAMES) })
  }

  // Order: only what is in both lists, so a delete next to it is no move.
  const order = (kind, a, b, rest) => { const both = a.filter(x => b.includes(x)); for (const id of moved(both, b.filter(x => a.includes(x)))) add('moved', kind, id, rest?.(id)) }
  order('h', live.tree.map(h => h.id), now.tree.map(h => h.id))
  for (const h of now.tree) {
    const was = live.tree.find(x => x.id === h.id)
    if (was) order('s', was.subs.map(s => s.key), h.subs.map(s => s.key), () => ({ to: nameOf(now, 'h', h.id) }))
    for (const s of h.subs) {
      const old = live.tree.flatMap(x => x.subs).find(x => x.key === s.key)
      if (old) order('f', old.ids, s.ids, id => ({ to: where(now, id) }))
      for (const id of s.ids) if (placeOf(live.tree, id)?.s.key !== s.key) add('moved', 'f', id, { from: where(live, id), to: where(now, id) })
    }
  }
  return out
}

// Texts that don't fit the page.
export const tooLong = (c) => idsIn(c.tree).flatMap(id => GAMES.filter(g => (read(c.f[id].text, g) ?? '').length > LONGEST).slice(0, c.f[id].text.both ? 1 : 2).map(game => ({ id, game, by: read(c.f[id].text, game).length - LONGEST })))
