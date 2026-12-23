// The website editor: the site's texts and features, changed in place. `live`
// is the site's content when this page was published (content.json), `now` what
// Guy made of it. Only the difference is stored, one document per headline or
// feature, so nothing here can bring an old text back. Done sends the list.
import { GAMES, GAME_NAMES, LONGEST, changesOf, copy, editsOf, gamesOf, placeOf, putBack, read, remove, same, siblings, tooLong, withEdits } from './model.js'

const $ = (id) => document.getElementById(id)
const ICON = {
  grip: 'M9 5h.01M9 12h.01M9 19h.01M15 5h.01M15 12h.01M15 19h.01',
  bin: 'M4 7h16M10 11v6M14 11v6M6 7l1 13h10l1-13M9 7V4h6v3',
  on: 'M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6',
  off: 'M3 3l18 18M6 6.8C3.500 8.600 2 12 2 12s4 7 10 7c1.700 0 3.200-.5 4.500-1.300M10 5.200c.6-.1 1.300-.2 2-.2 6 0 10 7 10 7s-.8 1.500-2.300 3',
  move: 'M12 3v18M12 3 8 7M12 3l4 4M12 21l-4-4M12 21l4-4',
  undo: 'M9 14 4 9l5-5M4 9h10a6 6 0 0 1 0 12h-3',
  redo: 'm15 14 5-5-5-5M20 9H10a6 6 0 0 0 0 12h3'
}
function icon (name) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  svg.setAttribute('viewBox', '0 0 24 24')
  svg.setAttribute('aria-hidden', 'true')
  const path = svg.appendChild(document.createElementNS('http://www.w3.org/2000/svg', 'path'))
  path.setAttribute('d', ICON[name])
  return svg
}
function el (tag, props = {}, ...kids) {
  const e = document.createElement(tag)
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === false) continue
    if (k.startsWith('on')) e.addEventListener(k.slice(2), v)
    else if (k === 'class') e.className = v
    else e.setAttribute(k, v === true ? '' : v)
  }
  e.append(...kids.flat().filter(k => k !== undefined && k !== null && k !== false))
  return e
}

const remember = (k, v) => { try { localStorage.setItem(`site-editor.${k}`, JSON.stringify(v)) } catch {} }
const recall = (k, or) => { try { return JSON.parse(localStorage.getItem(`site-editor.${k}`)) ?? or } catch { return or } }

let live, now
let game = recall('game', 'poe1')
let open = new Set(recall('open', ['price']))
let ready = false // the saved edits are in: only then can anything change
let clashes = []
let sent = null
const past = []
const future = []

// ---- Changing ----

let typing = null // the field being typed in: its keystrokes are one undo step
function change (fn, field) {
  if (!ready) return
  if (!field || typing !== field) {
    past.push(copy(now))
    if (past.length > 200) past.shift()
  }
  typing = field ?? null
  future.length = 0
  fn(now)
  if (!field) render()
  after()
}
function step (from, to) {
  if (!from.length) return
  to.push(copy(now))
  now = from.pop()
  typing = null
  render()
  after()
}
function after () {
  $('undo').disabled = !past.length
  $('redo').disabled = !future.length
  const n = changesOf(live, now).length
  $('done').textContent = n ? `Done (${n})` : 'Done'
  $('done').disabled = !ready
  save()
}

// ---- Saving: one document per headline or feature, one write at a time ----

let db = null
const stored = new Map() // key -> { set, was } as the store has it
let saving = false
let timer
const docId = (key) => key.replace('.', '-')
const keyOf = (id) => id === 'tree' ? id : id.replace('-', '.')
const within = (p, ms = 10000) => Promise.race([p, new Promise((_, no) => setTimeout(() => no(new Error('no answer')), ms))])

function status (text, bad) { $('saved').textContent = text; $('saved').classList.toggle('bad', !!bad) }
function pending () {
  const want = editsOf(live, now)
  const keys = new Set([...Object.keys(want), ...stored.keys()])
  return [...keys].filter(k => !want[k] || !stored.has(k) || !same(want[k].set, stored.get(k).set)).map(k => [k, want[k]])
}
function save () {
  if (!ready) return
  clearTimeout(timer)
  if (pending().length) status('Saving...')
  timer = setTimeout(flush, 500)
}
async function flush () {
  if (saving || !ready) return
  saving = true
  try {
    for (let list = pending(); list.length; list = pending()) {
      status('Saving...')
      const [key, edit] = list[0]
      const ref = db.doc(`edits/${docId(key)}`)
      if (edit) { const e = copy(edit); await within(ref.set(e)); stored.set(key, e) } else { await within(ref.delete()); stored.delete(key) }
    }
    status(stored.size ? 'Saved' : '')
  } catch (e) {
    status('Not saved, trying again', true)
    console.error(e)
    timer = setTimeout(flush, 5000)
  } finally { saving = false }
}

// ---- Drawing ----

const search = () => $('find').value.trim().toLowerCase()
const hit = (id, g) => {
  const f = now.f[id]
  const text = read(f.text, g)
  return text !== undefined && `${read(f.name, g)} ${text}`.toLowerCase().includes(search())
}
const inGame = (id) => read(now.f[id].text, game) !== undefined
const shownIds = (s) => s.ids.filter(id => inGame(id) && (!search() || hit(id, game)))

let edited = {}
let placed = new Set()
const isChanged = (kind, id) => `${kind}.${id}` in edited || placed.has(`${kind}.${id}`)
function measure () {
  edited = editsOf(live, now)
  placed = new Set(changesOf(live, now).filter(c => c.type !== 'deleted' && c.kind !== 'page').map(c => `${c.kind}.${c.id}`))
}

// A text that is typed in place. `get` and `set` work on the content.
function text (tag, props, { kind, id, field, long }) {
  const holder = () => kind === 's' ? null : now[kind][id][field]
  const get = () => kind === 's' ? siblings(now.tree, 's', id).list.find(s => s.key === id).name : read(holder(), game)
  const e = el(tag, { ...props, contenteditable: ready && 'plaintext-only', role: 'textbox', 'aria-label': props.label ?? field, spellcheck: 'true', 'data-edit': `${kind}.${id}.${field}` }, get())
  if (!ready) return e
  const name = `${kind}.${id}.${field}`
  let before
  e.addEventListener('focus', () => { before = get(); hint(e, { kind, id, field, long }) })
  e.addEventListener('keydown', (ev) => {
    if (ev.key === 'Enter') { ev.preventDefault(); e.blur() }
    if (ev.key === 'Escape') { e.textContent = before; put(before); e.blur() }
  })
  const put = (value) => {
    if (value === get()) return
    change(c => {
      if (kind === 's') { siblings(c.tree, 's', id).list.find(s => s.key === id).name = value; return }
      const t = c[kind][id][field]
      if (t.both !== undefined) t.both = value
      else t[game] = value
    }, name)
    mark(e, kind, id)
  }
  e.addEventListener('input', () => {
    const value = e.textContent.replace(/\s+/g, ' ').trim()
    if (value) put(value) // an emptied text stays what it was until something is typed
    hint(e, { kind, id, field, long })
  })
  e.addEventListener('blur', () => {
    typing = null
    hint()
    if (!e.isConnected) return
    e.textContent = get()
    if (waiting) { waiting = false; setTimeout(render) }
  })
  return e
}
function mark (e, kind, id) {
  measure()
  e.closest('[data-mark]')?.classList.toggle('changed', isChanged(kind, id))
  if (kind === 'h') for (const l of document.querySelectorAll(`[data-label="${id}"]`)) l.textContent = read(now.h[id].name, game)
  counts()
}

// Under the text being typed in: whose text it is, and its length.
function hint (e, at) {
  const box = $('hint')
  box.hidden = true
  if (!e) return
  const item = at.kind === 's' ? null : now[at.kind][at.id][at.field]
  const parts = []
  const can = at.kind === 'h' || (at.kind === 'f' && at.field === 'text')
  if (can && item.both !== undefined) {
    parts.push(el('span', {}, 'Same in both games'), el('button', {
      type: 'button',
      onpointerdown: ev => ev.preventDefault(), // keeps the text focused
      onclick: () => {
        change(c => { c[at.kind][at.id][at.field] = { poe1: item.both, poe2: item.both } }, `${at.kind}.${at.id}.${at.field}`)
        hint(e, at)
      }
    }, `Change only ${GAME_NAMES[game]}`))
  } else if (can && GAMES.every(g => item[g] !== undefined)) parts.push(el('span', {}, `${GAME_NAMES[game]} only`))
  if (at.long) {
    const n = read(item, game).length
    parts.push(el('span', { class: n > LONGEST && 'bad' }, `${n} / ${LONGEST}`))
  }
  if (!parts.length) return
  box.replaceChildren(...parts)
  box.hidden = false
  const r = e.getBoundingClientRect()
  box.style.top = `${r.bottom + scrollY + 8}px`
  box.style.left = `${Math.max(8, Math.min(r.left + scrollX, innerWidth - box.offsetWidth - 8))}px`
}

function gameButtons (kind, id, off, games) {
  return el('div', { class: 'games', role: 'group', 'aria-label': 'Shown in' }, games.map(g => el('button', {
    type: 'button',
    'aria-pressed': String(!off.includes(g)),
    title: `${off.includes(g) ? 'Show' : 'Hide'} in ${GAME_NAMES[g]}`,
    'data-off': `${kind}.${id}.${g}`,
    disabled: !ready,
    onclick: () => change(c => {
      const item = kind === 's' ? siblings(c.tree, 's', id).list.find(s => s.key === id) : c[kind][id]
      item.off = GAMES.filter(x => x === g ? !item.off.includes(x) : item.off.includes(x))
    })
  }, icon(off.includes(g) ? 'off' : 'on'), GAME_NAMES[g])))
}
const nameOf = (kind, id) => kind === 's' ? siblings(now.tree, 's', id).list.find(s => s.key === id).name : read(now[kind][id].name, game)
function buttons (kind, id) {
  const name = nameOf(kind, id)
  return [
    el('button', { type: 'button', class: 'icon', 'aria-label': `Move ${name}`, title: 'Move', 'data-move': `${kind}.${id}`, disabled: !ready, onclick: e => moveMenu(e.currentTarget, kind, id) }, icon('move')),
    el('button', {
      type: 'button',
      class: 'icon',
      'aria-label': `Delete ${name}`,
      title: 'Delete',
      'data-delete': `${kind}.${id}`,
      disabled: !ready,
      onclick: () => {
        const n = kind === 'f' ? 0 : (kind === 'h' ? now.tree.find(h => h.id === id).subs.flatMap(s => s.ids) : siblings(now.tree, 's', id).list.find(s => s.key === id).ids).length
        change(c => remove(c.tree, kind, id))
        toast(`Deleted ${name}${n ? ` and its ${n} features` : ''}${kind === 'f' && gamesOf(now.f[id]).length > 1 ? ', in both games' : ''}`)
      }
    }, icon('bin'))
  ]
}
const grip = (kind, id) => el('span', { class: 'grip', draggable: ready && 'true', title: 'Drag to move', 'data-grip': `${kind}.${id}`, 'aria-hidden': 'true' }, icon('grip'))

// Each game's pictures come in one file, once that game is looked at.
const pictures = {}
function loadPictures (g) {
  if (pictures[g]) return
  pictures[g] = {}
  fetch(`pictures-${g}.json`).then(r => r.json()).then((all) => {
    for (const [id, data] of Object.entries(all)) pictures[g][id] = URL.createObjectURL(new Blob([Uint8Array.from(atob(data), c => c.charCodeAt(0))], { type: 'image/webp' }))
    if (g === game) for (const img of document.querySelectorAll('img[data-shot]')) if (pictures[g][img.dataset.shot]) img.src = pictures[g][img.dataset.shot]
  }).catch((e) => { console.error(e); delete pictures[g] })
}

function feature (id) {
  const f = now.f[id]
  const shot = pictures[game]?.[id]
  const name = read(f.name, game)
  return el('li', { class: `feature ${f.off.includes(game) ? 'is-off' : ''} ${isChanged('f', id) ? 'changed' : ''}`, 'data-mark': true, 'data-kind': 'f', 'data-id': id },
    grip('f', id),
    el('button', { type: 'button', class: 'shot', 'aria-label': `Enlarge the ${name} picture`, onclick: () => { const src = pictures[game]?.[id]; if (src) { $('viewer').querySelector('img').src = src; $('viewer').showModal() } } }, el('img', { src: shot, 'data-shot': id, alt: '', decoding: 'async' })),
    el('div', { class: 'words' },
      el('div', {}, text('b', { label: 'Name' }, { kind: 'f', id, field: 'name' }), f.keys && el('span', { class: 'keys' }, f.keys.map(k => el('kbd', {}, k)))),
      text('p', { label: 'Text' }, { kind: 'f', id, field: 'text', long: true })),
    el('div', { class: 'tools' }, gameButtons('f', id, f.off, gamesOf(f)), buttons('f', id)))
}

function headline (h) {
  const item = now.h[h.id]
  const finding = !!search()
  const subs = h.subs.filter(s => finding ? shownIds(s).length : shownIds(s).length || !s.ids.length)
  if (finding && !subs.length) return null
  const isOpen = finding || open.has(h.id)
  return el('section', { class: `row ${item.off.includes(game) ? 'is-off' : ''}`, 'data-kind': 'h', 'data-id': h.id, id: h.id },
    el('div', { class: 'head' },
      grip('h', h.id),
      el('div', { class: `what ${isChanged('h', h.id) ? 'changed' : ''}`, 'data-mark': true },
        el('h2', {}, text('span', { class: `label ${item.step}`, label: 'Headline' }, { kind: 'h', id: h.id, field: 'name' })),
        text('p', { label: 'Line' }, { kind: 'h', id: h.id, field: 'line' })),
      el('div', { class: 'tools' },
        gameButtons('h', h.id, item.off, GAMES),
        buttons('h', h.id),
        el('button', {
          type: 'button',
          class: 'open-row',
          'aria-expanded': String(isOpen),
          'data-open': h.id,
          onclick: () => { if (finding) return; open.has(h.id) ? open.delete(h.id) : open.add(h.id); remember('open', [...open]); render() }
        }, ''))),
    isOpen && el('div', { class: 'subs' }, subs.map(s => el('div', { class: `sub ${s.off.includes(game) ? 'is-off' : ''}`, 'data-kind': 's', 'data-id': s.key },
      el('div', { class: `sub-head ${isChanged('s', s.key) ? 'changed' : ''}`, 'data-mark': true },
        grip('s', s.key),
        text('h3', { label: 'Section' }, { kind: 's', id: s.key, field: 'name' }),
        el('div', { class: 'tools' }, gameButtons('s', s.key, s.off, GAMES), buttons('s', s.key))),
      el('ul', {}, shownIds(s).map(feature)),
      !s.ids.length && el('p', { class: 'empty' }, 'Empty, so the site leaves it out.')))))
}

// The number on each closed row: its features here, and how many were changed.
function counts () {
  for (const h of now.tree) {
    const b = document.querySelector(`[data-open="${h.id}"]`)
    if (!b) continue
    const ids = h.subs.flatMap(s => s.ids)
    const was = live.tree.find(x => x.id === h.id)?.subs.flatMap(s => s.ids) ?? []
    const kept = new Set(now.tree.flatMap(x => x.subs.flatMap(s => s.ids)))
    const n = ids.filter(id => isChanged('f', id)).length + h.subs.filter(s => isChanged('s', s.key)).length + was.filter(id => !kept.has(id)).length
    b.replaceChildren(...[n && el('span', { class: 'edits' }, `${n} changed · `), b.getAttribute('aria-expanded') === 'true' ? 'Close' : `${ids.filter(inGame).length} features`].filter(Boolean))
  }
}

function render () {
  hint()
  loadPictures(game)
  measure()
  for (const b of document.querySelectorAll('.picker button')) b.setAttribute('aria-pressed', String(b.dataset.game === game))
  const rows = now.tree.map(headline).filter(Boolean)
  const other = game === 'poe1' ? 'poe2' : 'poe1'
  const more = search() && now.tree.flatMap(h => h.subs.flatMap(s => s.ids)).filter(id => hit(id, other) && !hit(id, game)).length
  const line = (tag, id, props) => text(tag, { ...props, label: id, class: `${props?.class ?? ''} ${isChanged('page', id) ? 'changed' : ''}`, 'data-mark': true }, { kind: 'page', id, field: 'text' })
  const y = scrollY
  $('page').replaceChildren(...[
    !search() && el('div', { class: 'top' },
      line('h1', 'tagline'), line('p', 'lead', { class: 'lead' }), line('p', 'pcNote', { class: 'note' }), line('p', 'phoneNote', { class: 'note' }), line('p', 'how', { class: 'how' })),
    !search() && el('nav', { class: 'pile', 'aria-label': 'Headlines' }, now.tree.map(h => el('button', {
      type: 'button',
      class: `label ${now.h[h.id].step} ${now.h[h.id].off.includes(game) ? 'off' : ''}`,
      'data-label': h.id,
      onclick: () => { open.add(h.id); remember('open', [...open]); render(); $(h.id).scrollIntoView({ behavior: matchMedia('(prefers-reduced-motion: reduce)').matches ? 'instant' : 'smooth' }) }
    }, read(now.h[h.id].name, game)))),
    ...rows,
    search() && !rows.length && el('p', { class: 'none' }, `Nothing in ${GAME_NAMES[game]}.`),
    !!more && el('p', { class: 'none' }, el('button', { type: 'button', class: 'other', onclick: () => pick(other) }, `${more} more in ${GAME_NAMES[other]}`))
  ].filter(Boolean))
  scrollTo({ top: y, behavior: 'instant' })
  counts()
}
function pick (g) { game = g; remember('game', g); render() }

let toastTimer
function toast (words) {
  const at = past.length
  $('toast').replaceChildren(el('span', {}, words), el('button', { type: 'button', onclick: () => { $('toast').hidden = true; if (past.length === at) step(past, future) } }, 'Undo'))
  $('toast').hidden = false
  clearTimeout(toastTimer)
  toastTimer = setTimeout(() => { $('toast').hidden = true }, 8000)
}

// ---- Moving ----

const shownList = (kind, id) => {
  const { list } = siblings(now.tree, kind, id)
  return kind === 'f' ? list.filter(inGame) : list.map(x => x.id ?? x.key)
}
const idOf = (kind, x) => kind === 'f' ? x : kind === 's' ? x.key : x.id
// Puts it next to another of its kind.
function moveTo (kind, id, target, before) {
  if (id === target) return
  change(c => {
    const item = remove(c.tree, kind, id)
    const { list, i } = siblings(c.tree, kind, target)
    list.splice(before ? i : i + 1, 0, item)
  })
}
function moveIn (kind, id, into) { // to the end of a section (feature) or a headline (section)
  change(c => {
    const item = remove(c.tree, kind, id)
    if (kind === 'f') c.tree.flatMap(h => h.subs).find(s => s.key === into).ids.push(item)
    else c.tree.find(h => h.id === into).subs.push(item)
  })
}
function moveMenu (button, kind, id) {
  const menu = $('menu')
  const list = shownList(kind, id)
  const i = list.indexOf(id)
  const go = (fn) => () => { menu.hidePopover(); fn(); document.querySelector(`[data-move="${CSS.escape(`${kind}.${id}`)}"]`)?.focus({ preventScroll: true }) }
  const item = (label, fn, disabled) => el('button', { type: 'button', disabled, onclick: go(fn) }, label)
  const from = kind === 'f' && placeOf(now.tree, id).s.key
  const home = kind === 's' && now.tree.find(h => h.subs.some(s => s.key === id)).id
  menu.replaceChildren(...[
    kind === 'h' && el('p', {}, 'Label'),
    kind === 'h' && el('div', { class: 'sizes' }, ['tink', 'big', 'decent', 'normal'].map((s, n) => el('button', { type: 'button', class: s, 'aria-pressed': String(now.h[id].step === s), onclick: go(() => { if (now.h[id].step !== s) change(c => { c.h[id].step = s }) }) }, ['Largest', 'Large', 'Medium', 'Small'][n]))),
    item('Up', () => moveTo(kind, id, list[i - 1], true), i <= 0),
    item('Down', () => moveTo(kind, id, list[i + 1], false), i === list.length - 1),
    ...kind === 'f' ? now.tree.flatMap(h => [el('p', {}, read(now.h[h.id].name, game)), ...h.subs.map(s => item(s.name, () => { moveIn('f', id, s.key); toast(`Moved to ${s.name}`) }, s.key === from))]) : [],
    ...kind === 's' ? [el('p', {}, 'Move under'), ...now.tree.map(h => item(read(now.h[h.id].name, game), () => { moveIn('s', id, h.id); toast(`Moved to ${read(now.h[h.id].name, game)}`) }, h.id === home))] : []
  ].filter(Boolean))
  menu.showPopover()
  const r = button.getBoundingClientRect()
  menu.style.left = `${Math.max(12, Math.min(r.right - menu.offsetWidth, innerWidth - menu.offsetWidth - 12))}px`
  menu.style.top = `${Math.max(12, Math.min(r.bottom + 4, innerHeight - menu.offsetHeight - 12))}px`
}

let drag = null
const clearDrop = () => { for (const e of document.querySelectorAll('.drop-before, .drop-after, .drop-in')) e.classList.remove('drop-before', 'drop-after', 'drop-in') }
function dropAt (e) {
  if (!drag) return
  const on = e.target.closest?.(`[data-kind="${drag.kind}"]`)
  if (on) {
    const r = (drag.kind === 'h' ? on.querySelector('.head') : on).getBoundingClientRect()
    return { on, id: on.dataset.id, before: e.clientY < r.top + r.height / 2 }
  }
  const parent = drag.kind === 'f' ? 's' : drag.kind === 's' ? 'h' : null
  const into = parent && e.target.closest?.(`[data-kind="${parent}"]`)
  return into && { on: into, into: into.dataset.id }
}
$('page').addEventListener('dragstart', (e) => {
  const g = e.target.closest?.('[data-grip]')
  if (!g) return
  const row = g.closest('[data-kind]')
  drag = { kind: row.dataset.kind, id: row.dataset.id }
  e.dataTransfer.effectAllowed = 'move'
  e.dataTransfer.setData('text/plain', nameOf(drag.kind, drag.id))
  e.dataTransfer.setDragImage(row, 20, 20)
  setTimeout(() => row.classList.add('dragging'))
})
$('page').addEventListener('dragover', (e) => {
  const at = dropAt(e)
  clearDrop()
  if (!at) return
  e.preventDefault()
  if (at.id !== drag.id) at.on.classList.add(at.into ? 'drop-in' : at.before ? 'drop-before' : 'drop-after')
})
$('page').addEventListener('drop', (e) => {
  const at = dropAt(e)
  if (!at) return
  e.preventDefault()
  const { kind, id } = drag
  if (at.into) moveIn(kind, id, at.into)
  else moveTo(kind, id, at.id, at.before)
})
document.addEventListener('dragend', () => { drag = null; clearDrop(); document.querySelector('.dragging')?.classList.remove('dragging') })

// ---- The list of changes, and sending it ----

const GROUPS = [['deleted', 'Deleted'], ['off', 'Shown or hidden'], ['moved', 'Moved'], ['size', 'Label size'], ['text', 'Texts']]
const SIZES = { tink: 'Largest', big: 'Large', decent: 'Medium', normal: 'Small' }
function undoOne (c) {
  change(n => {
    if (c.type === 'deleted' || c.type === 'moved') return putBack(n.tree, live.tree, c.kind, c.id)
    if (c.kind === 's') {
      siblings(n.tree, 's', c.id).list.find(s => s.key === c.id)[c.field] = copy(siblings(live.tree, 's', c.id).list.find(s => s.key === c.id)[c.field])
      return
    }
    const was = live[c.kind][c.id][c.field]
    const t = n[c.kind][c.id][c.field]
    if (c.type !== 'text' || c.game === 'both') n[c.kind][c.id][c.field] = copy(was)
    else {
      const both = { poe1: read(t, 'poe1'), poe2: read(t, 'poe2'), [c.game]: read(was, c.game) }
      n[c.kind][c.id][c.field] = Object.fromEntries(Object.entries(both).filter(([, v]) => v !== undefined))
      if (same(both, { poe1: read(was, 'poe1'), poe2: read(was, 'poe2') })) n[c.kind][c.id][c.field] = copy(was)
    }
  })
}
function review () {
  const all = changesOf(live, now)
  const long = tooLong(now)
  const line = (c) => el('li', {},
    el('div', {},
      el('div', {}, el('b', {}, c.name), ' ', el('small', {}, [c.kind === 'h' && c.type !== 'text' ? 'headline' : c.kind === 's' ? 'section' : c.field === 'name' && c.kind === 'f' ? 'name' : c.field === 'line' ? 'line' : c.kind === 'h' ? 'headline' : '', c.type === 'text' && c.game !== 'both' ? `${GAME_NAMES[c.game]} only` : '', c.type === 'deleted' && c.kind === 'f' ? gamesOf(live.f[c.id]).map(g => GAME_NAMES[g]).join(' and ') : ''].filter(Boolean).join(', '))),
      c.type === 'deleted' && c.with?.length ? el('p', {}, `With ${c.with.length} features: ${c.with.join(', ')}`) : c.type === 'deleted' && c.where ? el('small', {}, c.where) : '',
      c.type === 'text' ? [el('p', { class: 'from' }, c.from), el('p', {}, c.to)] : '',
      c.type === 'off' ? el('p', {}, c.to) : '',
      c.type === 'moved' && c.to ? el('p', {}, c.from ? `${c.from} → ${c.to}` : `Order in ${c.to}`) : '',
      c.type === 'size' ? el('p', {}, `${SIZES[c.from]} → ${SIZES[c.to]}`) : '',
      clashes.includes(`${c.kind}.${c.id}.${c.field}`) && el('p', { class: 'clash' }, 'The site changed this too, after your edit.')),
    el('button', { type: 'button', class: 'back', 'aria-label': `Undo: ${c.name}`, onclick: () => { undoOne(c); review() } }, 'Undo'))
  const send = el('button', { type: 'button', class: 'btn', id: 'send', disabled: !all.length || !!long.length, onclick: sendAll }, 'Put it live')
  $('review').replaceChildren(
    el('h2', { id: 'review-title' }, all.length ? `${all.length} ${all.length === 1 ? 'change' : 'changes'}` : 'Nothing changed'),
    el('div', { class: 'list' }, GROUPS.map(([type, title]) => {
      const list = all.filter(c => c.type === type)
      return list.length ? el('section', { class: type }, el('h3', {}, `${title} (${list.length})`), el('ul', {}, list.map(line))) : ''
    })),
    el('footer', {},
      el('p', { id: 'send-note', class: long.length && 'bad' }, long.length ? `Too long for the site: ${long.map(l => `${read(now.f[l.id].name, l.game)} (${GAME_NAMES[l.game]}, by ${l.by})`).join(', ')}` : sentNote()),
      el('button', { type: 'button', class: 'plain', onclick: () => $('review').close() }, 'Keep editing'),
      send))
  if (!$('review').open) $('review').showModal()
}
const sentNote = () => sent && sent.state !== 'live' ? `Sent ${new Date(sent.at).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}. Not live yet.` : ''

let comments = null
async function sendAll () {
  const note = (words, bad) => { $('send-note').textContent = words; $('send-note').className = bad ? 'bad' : '' }
  $('send').disabled = true
  note('Sending...')
  const list = changesOf(live, now)
  // Asked for while the click still counts as one.
  const anchor = comments && await comments.anchorFor($('done')).catch(() => null)
  try {
    clearTimeout(timer)
    await flush()
    if (pending().length) throw new Error('edits not saved')
    const at = new Date().toISOString()
    await within(db.doc(`sent/${at.replace(/\D/g, '')}`).set({ at, state: 'sent', from: live.from, count: list.length, edits: JSON.stringify(editsOf(live, now)) }))
  } catch (e) {
    console.error(e)
    note('Not sent. Check your connection and try again.', true)
    $('send').disabled = false
    return
  }
  try {
    if (!anchor) throw new Error('comments unavailable')
    await comments.sendToClaude({ anchor, text: `Put my website edits live: ${list.length} ${list.length === 1 ? 'change' : 'changes'}, ${list.filter(c => c.type === 'deleted').length} deleted.` })
    note('Sent. You get a message once it is live.')
  } catch (e) {
    console.error(e)
    note('Saved. Write "website edits sent" in the thread to start it.', true)
  }
}

// ---- Start ----

$('undo').append(icon('undo'))
$('redo').append(icon('redo'))
$('undo').onclick = () => step(past, future)
$('redo').onclick = () => step(future, past)
$('done').onclick = review
$('find').oninput = render
$('viewer').onclick = () => $('viewer').close()
$('review').addEventListener('click', e => { if (e.target === $('review')) $('review').close() })
for (const b of document.querySelectorAll('.picker button')) b.onclick = () => pick(b.dataset.game)
addEventListener('keydown', (e) => {
  if (!(e.ctrlKey || e.metaKey) || $('review').open || e.target === $('find')) return
  const k = e.key.toLowerCase()
  if (k !== 'z' && k !== 'y') return
  e.preventDefault()
  document.activeElement?.blur?.()
  k === 'y' || e.shiftKey ? step(future, past) : step(past, future)
})
addEventListener('pagehide', flush)

let waiting = false // something arrived while a text was being typed in
function notice (words) { $('notice').textContent = words; $('notice').hidden = !words }

live = await (await fetch('content.json')).json()
now = copy(live)
render()
after()

const slow = setTimeout(() => notice('Your saved edits are taking long to load. Nothing can be changed until they are in.'), 10000)
db = await window.claude?.use('db')
if (!db) {
  clearTimeout(slow)
  notice('Edits can\'t be saved here. Open this page signed in to claude.ai.')
} else {
  window.claude.use('comments').then(c => { comments = c })
  db.collection('sent').onSnapshot((s) => { sent = s.docs.map(d => d.data()).sort((a, b) => a.at < b.at ? -1 : 1).at(-1) ?? null }, () => {})
  // This page's own saves come back as well, sometimes one behind: once it is
  // open, only what the store still says a moment later counts.
  let newest
  let settle
  const load = () => {
    if (ready && (saving || pending().length)) { settle = setTimeout(load, 1500); return }
    const docs = newest.docs.map(d => [keyOf(d.id), copy(d.data())])
    if (ready && docs.length === stored.size && docs.every(([k, e]) => stored.has(k) && same(stored.get(k).set, e.set))) return
    stored.clear()
    for (const [k, e] of docs) stored.set(k, e)
    const merged = withEdits(live, Object.fromEntries(stored))
    now = merged.content
    clashes = merged.clashes
    clearTimeout(slow)
    notice('')
    const typed = document.activeElement?.isContentEditable
    ready = true
    past.length = future.length = 0
    if (typed) waiting = true
    else render()
    after()
    status(stored.size ? 'Saved' : '')
  }
  db.collection('edits').onSnapshot((snap) => {
    if (!ready && snap.metadata?.fromCache) return // an old copy: wait for the store's own
    newest = snap
    clearTimeout(settle)
    if (ready) settle = setTimeout(load, 1500)
    else load()
  }, (e) => { console.error(e); clearTimeout(slow); if (!ready) notice('Your saved edits did not load. Reload the page to try again.') })
}
