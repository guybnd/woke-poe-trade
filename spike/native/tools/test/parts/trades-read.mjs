// Trades and Trade searches as the app says of them itself (`overlay where`): both are drawn natively, so
// the tools' page has nothing of them. For every part that opens one, or reads an offer on Trades' card.
import { NotReached } from '../runner.mjs'
import { middle } from '../player.mjs'
import { sleep } from '../session.mjs'

export const O = 'overlay', TRADES = 'woke-trade', SEARCHES = 'woke-trade-searches'
/** In a box, or none for a missing one. */
const within = ([x, y], b) => !!b && x >= b[0] && x < b[0] + b[2] && y >= b[1] && y < b[1] + b[3]
/** Areas, or words, whose middle is in a box, from the top down. */
export const inBox = (p, box, kind = 'areas') => p.places(O, kind).filter(a => within(middle(a[1]), box)).toSorted((a, b) => a[1][1] - b[1][1] || a[1][0] - b[1][0])
export const wordsIn = (p, box) => inBox(p, box, 'words').map(a => a[0])
export const names = p => [...new Set(p.places(O).map(a => a[0]))].slice(0, 60).join(', ') || 'nothing'

// ---- a window ----

export const windowOf = (p, type) => p.place(O, type)
/** As a player does: All tools, its name, Enter. Answers whether it's there. */
export async function openWindow (p, type, name) {
  await p.overlay(true)
  // One that was left open comes a moment after the overlay.
  if (!await p.wait(() => windowOf(p, type), 700)) {
    await p.tap(O, 'all-tools')
    if (!await p.at(O, 'popup')) throw new NotReached(`All tools didn't open. There: ${names(p)}`)
    await p.act(`type ${name}`)
    await sleep(350)
    await p.key('Enter')
  }
  // All tools' own row of a tool that was never there goes by the same name, and has no cross.
  const up = await spot(p, type, 'close', 10000)
  await sleep(400)
  return !!up
}
export async function mustWindow (p, type, name) { if (!await openWindow(p, type, name)) throw new NotReached(`${name} didn't open. There: ${names(p)}`) }
/** Something in a window by its name; waits for it. */
export const spot = (p, type, name, ms = 3000) => p.wait(() => { const w = windowOf(p, type); return w && p.inside(O, w, name) }, ms)
export async function tapIn (p, type, name, how = 'click') {
  const b = await spot(p, type, name)
  if (!b) throw new NotReached(`no ${name} in ${type}. There: ${inBox(p, windowOf(p, type)).map(a => a[0]).join(', ') || 'nothing'}`)
  await p.act(`${how} ${middle(b).map(Math.round).join(' ')}`)
  await sleep(250)
  return b
}
/** By the button of its title bar. */
export async function shutWindow (p, type) {
  await tapIn(p, type, 'close')
  await p.act('move 5 5')
  return p.gone(O, type)
}
export const says = (p, type, word) => { const w = windowOf(p, type); return !!w && wordsIn(p, w).some(t => t.includes(word)) }

/** What a tool's note at its foot says: below a short window it stands outside of it. */
export const noted = p => p.places(O).filter(a => a[0] === 'note').flatMap(a => wordsIn(p, a[1]))

/** A line of a menu, by its words. */
export async function menuLine (p, box, words) {
  const at = await p.wait(() => inBox(p, box(), 'words').find(a => a[0] === words)?.[1], 3000)
  if (!at) throw new NotReached(`no "${words}" in the menu: ${wordsIn(p, box()).join(', ') || 'nothing'}`)
  await p.click(middle(at))
  await sleep(300)
}

// ---- an offer ----

const STEPS = ['Invite', 'Trade', 'Thanks']
/** Trades' card over the game. */
export const cardOf = p => p.place('dock', 'card trade')
/** Every offer in a box: who, where it is, its steps if they show, and what stands beside it. */
export function offersIn (p, box) {
  return inBox(p, box).filter(a => a[0].startsWith('offer-')).map(([, at]) => {
    const all = inBox(p, at).map(a => a[0]), steps = {}
    for (const n of all) { const m = /^(done|now|missed|later) (.*)$/.exec(n); if (m) steps[m[2].toLowerCase()] = m[1] }
    return { at, words: wordsIn(p, at), steps, /* Traded, it may still wait for its Thanks. */ closed: !Object.keys(steps).length && ['traded', 'dismissed', 'expired'].some(n => all.includes(`is ${n}`)), here: all.includes('is in your hideout') || all.includes('is with you'), again: all.some(n => n.startsWith('whispered-')) }
  })
}
/** The offer of a buyer, or null; `listed`: how often it's there. */
export function offerOf (p, who, box = cardOf(p)) {
  const mine = offersIn(p, box).filter(o => o.words.includes(who))
  return mine.length ? { ...(mine.find(o => Object.keys(o.steps).length) ?? mine[0]), listed: mine.length } : null
}
/** The step that is next, of one whose steps show. */
export const nextOf = o => Object.entries(o?.steps ?? {}).find(e => e[1] === 'now')?.[0] ?? null
export async function pressStep (p, step, box) {
  if (!STEPS.includes(step)) throw new Error(`no step ${step}`)
  const at = p.inside(O, box, `now ${step}`) ?? p.inside(O, box, step)
  if (!at) throw new NotReached(`no ${step} to press. There: ${inBox(p, box).map(a => a[0]).join(', ') || 'nothing'}`)
  await p.click(middle(at))
}
/** The open offers among these buyers, each with its next step, or null where the steps don't show. The mouse goes on Trades' icon for it. */
export async function openOffers (p, buyers) {
  if (!cardOf(p)) {
    const icon = p.place('dock', 'icon trade')
    if (!icon) return {}
    await p.act(`move ${middle(icon).map(Math.round).join(' ')}`)
    if (!await p.wait(() => cardOf(p), 1500)) return {}
    await sleep(250)
  }
  return Object.fromEntries(buyers.map(b => [b, offerOf(p, b)]).filter(([, o]) => o && !o.closed).map(([b, o]) => [b, nextOf(o)]))
}
/** Trades' card, with the mouse on its icon. */
export async function openCard (p, id = 'trade') {
  const icon = () => p.place('dock', `icon ${id}`)
  if (!await p.wait(icon, 5000)) throw new NotReached(`no ${id} icon. There: ${p.places('dock').map(a => a[0]).join(', ') || 'nothing'}`)
  // The row is in the middle: each icon that comes moves the others.
  await sleep(400)
  await p.act(`move ${middle(icon()).map(Math.round).join(' ')}`)
  if (!await p.wait(() => p.place('dock', `card ${id}`), 3000)) throw new NotReached(`the ${id} card didn't open under the mouse`)
  await sleep(400)
  return p.place('dock', `card ${id}`)
}

// ---- lines of the game's log ----

/** An item of each game, its price as asked and as shown. */
export const SOLD = { 1: { item: 'Tabula Rasa Simple Robe', name: 'Tabula Rasa', price: '5 chaos' }, 2: { item: 'Tabula Rasa Garment', name: 'Tabula Rasa', price: '5 exalted' } }
export const whisper = (game, who, sold = SOLD[game]) => `@From ${who}: Hi, I would like to buy your ${sold.item} listed for ${sold.price} in Standard (stash tab "Sale"; position: left 1, top 2)`
/** The chat lines the game was given since last time, and whether a click got to it. */
export async function chat (p) {
  const got = await p.got()
  return { lines: [...got.matchAll(/paste\[(.*?)\](?= |$)/g)].map(m => m[1]), clicks: /\b(click|right|wheel)\b/.test(got.replace(/paste\[.*?\](?= |$)/g, '')), got }
}
