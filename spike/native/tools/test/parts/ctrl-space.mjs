// The Ctrl + Space search: opened from the game, the toolbar and by typing; what it
// finds, what Enter and a row's buttons do, and that the keyboard goes back to the game.
// Its other parts read it with the functions here. How to write one: ../WRITING-PARTS.md.
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { withFilter } from './loot-filter.mjs'

const O = 'overlay'
// ---- reading it, for any part ----

const within = ([x, y, w, h], b) => { const [a, c] = middle(b); return a >= x && a < x + w && c >= y && c < y + h }
/** Where the box is, or null. */
export const searchUp = p => p.place(O, 'search-box')
const inIt = (p, kind) => { const b = searchUp(p); return b ? p.places(O, kind).filter(a => within(b, a[1])) : [] }
export const searchNames = p => inIt(p, 'areas').map(a => a[0])
/** All it says, the typed words too. */
export const searchSays = p => inIt(p, 'words').map(a => a[0]).join(' | ')
/** What is typed in it; null while it's shut. */
export const searchTyped = p => { const at = p.place(O, 'words'); return at && searchUp(p) ? inIt(p, 'words').find(a => within(at, a[1]))?.[0] ?? '' : null }
/** Its rows, top to bottom: `{ id, at, name, sub }`. */
export const searchRows = p => inIt(p, 'areas').filter(a => a[0].startsWith('row ') && !/^row \d+ \d+$/.test(a[0])).map(([id, at]) => {
  const says = inIt(p, 'words').filter(w => within(at, w[1])), half = middle(at)[1]
  return { id: id.slice(4), at, name: says[0]?.[0] ?? '', sub: says.slice(1).filter(w => middle(w[1])[1] > half).map(w => w[0]).join(' ') }
})
export const searchRow = (p, name) => searchRows(p).find(r => (name instanceof RegExp ? name.test(r.name) : r.name === name)) ?? null
/** From the game, by its key. */
export async function openSearch (p, what = '') {
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  await p.key('Ctrl+Space')
  if (!await p.wait(() => searchUp(p), 6000)) throw new NotReached(`Ctrl + Space didn't open the search. The game is ${await p.front() ? '' : 'not '}in front`)
  return !what || searchFor(p, what)
}
/** Other words in the open box. */
export async function searchFor (p, what) {
  await sleep(150)
  await p.key('Ctrl+A')
  await p.act(`type ${what}`)
  return p.wait(() => searchTyped(p)?.toLowerCase() === what.toLowerCase(), 4000)
}
export async function searchGone (p, ms = 4000) { return await p.wait(() => !searchUp(p), ms) === true }
/** A click on a row. */
export async function pickRow (p, name) {
  const r = await p.wait(() => searchRow(p, name), 6000)
  if (!r) throw new NotReached(`the search has no row ${name}: ${searchRows(p).map(x => x.name).join(', ')}`)
  await p.click(middle(r.at))
  await sleep(250)
  return r
}
/** A named button of the side; one below the fold is scrolled to. */
export async function pressIn (p, name) {
  const at = () => inIt(p, 'areas').find(a => a[0] === name)?.[1]
  let b = await p.wait(at, 1500)
  for (let i = 0; !b && i < 12; i++) {
    const [x, y, w, h] = searchUp(p) ?? [0, 0, 0, 0]
    await p.act(`move ${Math.round(x + w * 0.7)} ${Math.round(y + h * 0.5)}`)
    await p.act('wheel -240')
    b = await p.wait(at, 300)
  }
  if (!b) throw new NotReached(`the search has no ${name}: ${searchNames(p).join(', ')}`)
  await p.click(middle(b))
  return b
}

// ---- its own parts ----

const UNIQUE = { 1: 'Headhunter', 2: 'Andvarius' }
/** The price check's window, by its own close button. */
const checking = p => p.place(O, 'close')
/** A key goes to the game again. */
async function givesBack (p, finds, when) {
  finds.check(`${when} the game is in front`, await p.wait(() => p.front(), 3000))
  await p.got()
  await p.key('K')
  await sleep(300)
  const got = await p.got()
  finds.check(`${when} a key goes to the game`, /K/i.test(got), got || 'nothing')
}
const drawn = p => { const l = p.session.log.findLast(l => /app: search: first drawn after /.test(l)); return l ? Number(/after ([\d.]+) ms/.exec(l)[1]) : null }

const all = [
  part('ctrl-space-search', 90, 'Ctrl + Space over the game opens the search with the keyboard in it, on the first press after a start too. Escape and the same key shut it, the keyboard is the game\'s again, and the game never got what was typed.', '', async (p, finds) => {
    await openSearch(p)
    await p.keep('empty')
    await p.got()
    await p.act('type divine')
    finds.check('what is typed is in the box', await p.wait(() => searchTyped(p) === 'divine', 3000), searchTyped(p))
    finds.check('it finds the Divine Orb', await p.wait(() => searchRow(p, 'Divine Orb'), 6000), searchRows(p).map(r => r.name).join(', '))
    const got = await p.got()
    finds.check('the game got none of it', !/[divne]/i.test(got.replace(/Ctrl|Space/g, '')), got)
    await p.keep('divine')
    await p.key('Escape')
    finds.check('Escape shuts it', await searchGone(p))
    await givesBack(p, finds, 'after Escape')
    await openSearch(p)
    finds.check('opened again it is empty', searchTyped(p) === '', searchTyped(p))
    await sleep(300)
    await p.key('Ctrl+Space')
    finds.check('the same key shuts it', await searchGone(p))
    await givesBack(p, finds, 'after its key')
  }, { covers: [] }),
  part('ctrl-space-search/keys', 90, 'Down and Up pick another row and the side follows; Ctrl + Right shows one kind; a click on a row picks it.', '', async (p, finds) => {
    await openSearch(p, 'orb')
    // Not the things to try, which stand there until what is typed was looked up.
    if (!finds.check('there are rows', await p.wait(() => { const r = searchRows(p); return r.length > 2 && /orb/i.test(r[0].name) }, 6000), searchSays(p))) return
    const side = () => { const b = p.place(O, 'title'); return b ? inIt(p, 'words').filter(a => within(b, a[1])).map(a => a[0]).join(' ') : searchSays(p) }
    const first = await p.shot('first')
    const was = searchSays(p)
    await p.key('Down')
    finds.check('Down shows the next one', await p.wait(() => searchSays(p) !== was, 3000), side())
    const list = searchRows(p), second = await p.shot('second')
    finds.check('its row is lit instead', second.changed(first, list[0].at).share > 0.02 && second.changed(first, list[1].at).share > 0.02)
    await p.key('Up')
    finds.check('Up goes back', await p.wait(() => searchSays(p) === was, 3000), side())
    const chips = () => searchNames(p).filter(n => n.startsWith('chip '))
    if (finds.check('there are kinds to pick', chips().length > 1, searchNames(p).join(', '))) {
      const n = searchRows(p).map(r => r.id).join()
      await p.key('Ctrl+Right')
      finds.check('Ctrl + Right shows one kind', await p.wait(() => searchRows(p).map(r => r.id).join() !== n, 3000))
      await p.keep('one-kind')
      await p.key('Ctrl+Left')
      finds.check('Ctrl + Left shows all again', await p.wait(() => searchRows(p).map(r => r.id).join() === n, 3000))
    }
    const now = searchSays(p)
    await p.click(middle(searchRows(p)[2].at))
    finds.check('a click picks a row', await p.wait(() => searchSays(p) !== now, 3000))
    await p.act('type s')
    finds.check('and the keyboard is still in the box', await p.wait(() => searchTyped(p) === 'orbs', 3000), searchTyped(p))
    await p.key('Escape')
  }, { covers: [] }),
  part('ctrl-space-search/answers', 90, 'A sum and a currency amount are answered.', 'That every answer is right: the devbox compares those with today\'s.', async (p, finds) => {
    await openSearch(p, '12 * 12')
    finds.check('a sum has its answer', await p.wait(() => searchSays(p).includes('144'), 4000), searchSays(p).slice(0, 300))
    await searchFor(p, '2 div in chaos')
    finds.check('2 div in chaos has a number', await p.wait(() => searchRows(p).some(r => /=\s*[\d.,]+/.test(r.name + r.sub)), 5000), searchSays(p).slice(0, 300))
    await p.keep('sum')
  }, { covers: [] }),
  part('ctrl-space-search/over', 120, 'Opened while a price check is up, that goes; a pinned one is there again after. With the overlay open its first letters go in the box, all of them.', '', async (p, finds, ctx) => {
    const item = ctx.game === 1 ? 'items/rare-ring.txt' : 'poe2/RareRingResLife.txt'
    const check = async () => { await p.overlay(false); await p.item(item); await p.key('Ctrl+D'); if (!await p.wait(() => checking(p), 6000)) throw new NotReached('no price check'); await sleep(400) }
    await check()
    await p.key('Ctrl+P')
    await sleep(300)
    await openSearch(p)
    finds.check('only the search is seen over a pinned check', await p.wait(() => !checking(p), 1500), p.places(O).map(a => a[0]).slice(0, 30).join(', '))
    await p.keep('over-pinned')
    await p.key('Escape')
    finds.check('it shuts', await searchGone(p))
    finds.check('the pinned check is there again', await p.wait(() => checking(p), 3000))
    await p.overlay(true)
    await p.key('Ctrl+P')
    await p.key('Escape')
    if (!await p.wait(() => !checking(p), 3000)) throw new NotReached("the check doesn't go")
    await p.overlay(true)
    await sleep(400)
    await p.act('type head')
    finds.check('typed on the open overlay, all four letters are in the box', await p.wait(() => searchTyped(p) === 'head', 4000), searchTyped(p))
    await p.keep('typed')
    await p.key('Escape')
    finds.check('Escape goes back to the game', await searchGone(p) && await p.wait(() => p.front(), 3000))
  }, { covers: [] }),
  part('ctrl-space-search/recent', 120, 'What was opened from it is under Recent in the empty box, also after a restart; Delete takes it out.', '', async (p, finds, ctx) => {
    const name = UNIQUE[ctx.game]
    await openSearch(p, name)
    await p.wait(() => searchRow(p, name), 6000)
    await p.key('Enter')
    finds.check('Enter price checks it', await searchGone(p) && await p.wait(() => checking(p), 8000))
    await p.tidy()
    await openSearch(p)
    finds.check('it is under Recent', await p.wait(() => /recent/i.test(searchSays(p)) && searchRow(p, name), 4000), searchSays(p).slice(0, 300))
    await p.keep('recent')
    await p.key('Escape')
    const q = await ctx.again()
    await openSearch(q)
    // What was typed is there too, a row above with the same words: a click on that one searches again.
    const item = () => searchRows(q).find(r => r.name === name && !r.id.startsWith('q:'))
    if (!finds.check('after a restart too', await q.wait(item, 6000), searchSays(q).slice(0, 300))) return
    await q.click(middle(item().at))
    await sleep(200)
    if (!finds.check('a click on the item picks it and leaves the box empty', searchTyped(q) === '', searchTyped(q))) return
    await q.key('Delete')
    finds.check('Delete takes it out', await q.wait(() => searchUp(q) && !item(), 3000), searchSays(q).slice(0, 300))
  }, { covers: [] }),
  part('ctrl-space-search/quick', 90, 'How long it takes from the key to its first picture, by the app\'s own clock, ten times. Each is under 100 ms but the first.', 'Today\'s app, for which there is no such line.', async (p, finds) => {
    const took = []
    for (let i = 0; i < 10; i++) {
      p.mark()
      await openSearch(p)
      if (!await p.wait(() => p.said('search: first drawn after'), 3000)) { finds.check('the log says how long it took', false); return }
      took.push(drawn(p))
      await p.key('Escape')
      if (!await searchGone(p)) throw new NotReached("Escape doesn't shut it")
      await sleep(500)
    }
    finds.check(`under 100 ms after the first: ${took.join(', ')} ms`, took.slice(1).every(t => t < 100), took.join(', '))
  }, { covers: [] }),
  part('ctrl-space-search/setting', 90, 'A setting is found by its name, and Enter opens Settings on it.', '', async (p, finds) => {
    await openSearch(p, 'ui size')
    const r = await p.wait(() => searchRows(p).find(r => /^Setting/.test(r.sub)), 5000)
    if (!finds.check('a setting is found', r, searchSays(p).slice(0, 300))) return
    await p.click(middle(r.at))
    await p.key('Enter')
    finds.check('Enter opens Settings in its place', await searchGone(p) && await p.at(O, 'settings', 8000), p.places(O).map(a => a[0]).slice(0, 30).join(', '))
    finds.check('on that row', await p.at(O, 'row UI size', 3000), p.places(O).map(a => a[0]).filter(n => n.startsWith('row ')).slice(0, 30).join(', '))
    await p.keep('setting')
  }, { covers: [] })
]

const area = (name, parts) => ({
  name, page: true, start: 60000, parts,
  open: start(ctx => ({ run: 'dock', title: `Woke search ${ctx.game}`, saved: true, page: false, change: c => { withFilter(c); c.widgets.find(w => w.wmType === 'price-check').wokePinKey = 'Ctrl + P' } }))
})
export default [area('ctrl-space', all)]
