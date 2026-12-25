// A made-up Item info, for the parts of parts/item-info.mjs. `how` has it do one thing wrong.
import fs from 'node:fs'
import path from 'node:path'

const kept = process.env.WOKE_NATIVE_KEPT
const inside = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
export default ({ game, how, say, where, gets }) => {
  const file = path.join(kept, 'apt-data/config.json'), config = JSON.parse(fs.readFileSync(file, 'utf8'))
  const own = config.widgets.find(w => w.wmType === 'item-check')
  own.bookmarks ??= []
  const save = () => { if (how !== 'not-saved') fs.writeFileSync(file, JSON.stringify(config)) }
  const name = game === 1 ? 'Reaver_Sword' : 'Spiked_Spear', of = how === 'other-item' ? 'Mirror' : name
  const URL = game === 1 ? { wiki: `https://www.poewiki.net/wiki/${of}`, poedb: `https://poedb.tw/us/${of}` } : { wiki: `https://www.poe2wiki.net/wiki/${of}`, poedb: `https://poe2db.tw/us/${of}` }
  let front = true, mouse = [200, 500], view = how === 'opens-by-itself' && own.bookmarks.length ? 'bookmarks' : null, right = false, url = null, gone = null, places = {}
  const on = n => inside(mouse, places[n])
  function draw () {
    const a = {}, w = {}
    if (view && !front) {
      const page = view !== 'card', x = page && how === 'page-moves' ? 700 : right && how !== 'wrong-side' ? 1800 : 100, wide = page && how !== 'stays-small' ? 1534 : 360
      a['item-check'] = [x, 60, wide, 700]; a.close = [x + wide - 24, 62, 20, 20]
      if (view === 'card') {
        a.card = [x, 90, wide, 200]
        ;['open-wiki', 'find-in-stash'].forEach((n, i) => { a[n] = [x + 10 + i * 100, 100, 90, 24] })
        ;[['dps-physical', 300], ['dps-elemental', 50], ['dps', how === 'wrong-sum' ? 400 : 350]].forEach(([n, v], i) => { a[n] = [x + 10, 140 + i * 24, 300, 20]; w[`${v}`] = [x + 250, 140 + i * 24, 40, 20] })
      } else if (view === 'page') { a.star = [x + wide - 60, 62, 20, 20]; a.page = [x, 120, wide, 600]; w[url] = a.page } else {
        own.bookmarks.forEach((b, i) => { a[`bookmark-remove-${b.id}`] = [x + wide - 40, 150 + i * 30, 20, 20]; a[`bookmark-${b.id}`] = [x, 150 + i * 30, wide - 50, 24]; w[b.name] = a[`bookmark-${b.id}`] })
        if (gone) a['note-undo'] = [x + 100, 700, 60, 20]
      }
    }
    places = a; where(a, w)
  }
  const goes = () => { front = true; if (view === 'card' || how === 'page-goes') view = null }
  const page = (which, held) => {
    if (held && url === URL[which]) { say(`not opened, this start calls no real site: ${url}`); if (how !== 'stays-open') view = null; return }
    if (!(held && how === 'deaf')) url = URL[which]
    view = 'page'; front = false
  }
  function click () {
    if (!view || front) return
    if (on('close')) { if (how !== 'comes-back') view = null; if (how !== 'keeps-overlay') front = true } else if (on('open-wiki')) page('wiki')
    else if (on('find-in-stash')) { front = true; view = null; for (let i = 0; i < (how === 'pastes-twice' ? 2 : 1); i++) gets(`Ctrl+F paste["${name}"] Enter`) } else if (on('star')) { own.bookmarks.push({ id: 1, name: 'Saved', url }); save() } else if (on('note-undo')) { if (how !== 'no-undo') own.bookmarks.push(gone); gone = null; save() } else {
      const b = own.bookmarks.find(b => on(`bookmark-remove-${b.id}`))
      if (b) { gone = b; own.bookmarks.splice(own.bookmarks.indexOf(b), 1); return save() }
      const open = own.bookmarks.find(b => on(`bookmark-${b.id}`))
      if (open) { view = 'page'; url = open.url }
    }
  }
  const app = {
    get front () { return front },
    set front (v) { if (v) goes(); else front = false; setImmediate(draw) },
    heard (what, rest) {
      if (['move', 'click'].includes(what)) mouse = rest.split(' ').map(Number)
      if (what === 'click') click()
      if (what === 'key') {
        if (rest === 'Escape' && !front) goes()
        const which = { 'Ctrl+Alt+W': 'wiki', 'Ctrl+Alt+P': 'poedb' }[rest]
        if (front && (which || rest === 'Alt+I')) {
          right = mouse[0] > 960
          for (let i = 0; i < (how === 'copies-twice' ? 2 : 1); i++) gets('Ctrl+C')
          if (which) page(which); else { view = 'card'; front = false }
        } else if (which && view === 'page') page(which, true)
        else if (front && rest === 'Ctrl+Alt+B') { view = 'bookmarks'; front = false }
      }
      setImmediate(draw)
      if (what === 'enter' || what === 'leave') return 'true'
    }
  }
  setTimeout(draw, 50)
  return app
}
