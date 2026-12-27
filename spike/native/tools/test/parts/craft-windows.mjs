// Craft (both games), and Lab gems with its part of the Labyrinth's card (PoE 1), drawn by the app itself. Every
// place comes from what the app says of itself (`dock where`, `overlay where`). How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { card, inBox, kept, keptOf, must, names, press, shut, spot, to, wordsIn, write } from './market-windows.mjs'
import { gemPrices, price } from './made-prices.mjs'
import { wants } from './windows.mjs'

const show = v => JSON.stringify(v), O = 'overlay'
export const CRAFT = 'woke-craft', GEMS = 'woke-lab-gems'
/** Two rares of each game that can be crafted on. */
const HOLDS = { 1: ['items/rare-ring.txt', 'items/rare-body-armour-tiers.txt'], 2: ['poe2/RareRingResLife.txt', 'poe2/RareFocus.txt'] }
/** Its own name, in the text the game copies. */
const nameOf = (ctx, file) => fs.readFileSync(path.join(ctx.repo, 'testing/fixtures', file), 'utf8').split(/\r?\n/).filter(Boolean)[2]

const win = p => p.place(O, CRAFT)
const within = (p, name) => { const w = win(p); return w && p.inside(O, w, name) }
/** The item's words: its name, its base and its mods. */
const says = p => { const c = within(p, 'card'); return c ? wordsIn(p, c) : [] }
/** The mods it has. One the last step took off stands there struck through, without words of its own. */
const mods = p => { const c = within(p, 'card'); return c ? inBox(p, c).filter(a => /^mod-\d+$/.test(a[0])).map(a => wordsIn(p, a[1]).join(' / ')).filter(Boolean) : [] }
/** Every step so far, and the one you're at. */
const steps = p => (win(p) ? inBox(p, win(p)).filter(a => /^step-\d+$/.test(a[0])).length : 0)
const now = p => (win(p) ? inBox(p, win(p)).find(a => /^step-\d+$/.test(a[0]) && p.inside(O, a[1], 'step-now'))?.[0] ?? null : null)
const count = (p, word) => p.places(O, 'words').filter(a => a[0] === word).length
const inHand = q => { const b = within(q, 'picked'); return !!b && wordsIn(q, b).includes('Chaos Orb') }
const holds = (p, name) => p.wait(() => says(p).includes(name), 8000)
/** A click on the item itself, at its name: with a currency in hand it uses it. */
const use = async p => { const at = await spot(p, () => within(p, 'card'), 'item-name'); if (!at) throw new NotReached(`no item in Craft: ${names(p, win(p))}`); await p.click(middle(at)); await sleep(400) }

const item = part('craft-item', 180, "Craft opens from the price check with that item, and by Alt + C with another. A Chaos Orb picked up is used by a click on the item, twice; Undo and Ctrl + Z go back to the item as it was and Redo forward. The currency in hand is there after a restart.", 'The odds: they are compared with today\'s in the unit tests.', async (p, finds, ctx, s) => {
  const [one, two] = HOLDS[ctx.game], [first, second] = HOLDS[ctx.game].map(f => nameOf(ctx, f))
  await p.overlay(false)
  await p.item(one)
  await p.key('Ctrl+D')
  await p.tap(O, 'craft', 8000)
  if (!finds.check('it opens from the price check', await p.at(O, CRAFT, 8000), names(p))) return
  if (!finds.check('with the item', await holds(p, first), `${first}; it says ${show(says(p))}`)) return
  const was = mods(p)
  finds.check('and its mods', was.length > 2 && was.every(Boolean), show(was))
  finds.check('nothing is done to it yet', steps(p) === 1 && now(p) === 'step-0', `${steps(p)} steps, at ${now(p)}`)

  const had = count(p, 'Chaos Orb')
  const orb = await spot(p, () => win(p), 'orb-chaos')
  if (!orb) throw new NotReached(`no Chaos Orb there: ${names(p, win(p))}`)
  await to(p, orb)
  finds.check("the Chaos Orb's tooltip has its name", await p.wait(() => count(p, 'Chaos Orb') > had, 3000), `${had}, then ${count(p, 'Chaos Orb')}`)
  await p.click(middle(orb))
  if (!finds.check('a click puts it in your hand', await p.wait(() => inHand(p), 3000), names(p, within(p, 'picked')))) return
  finds.check('which is kept', await kept(p, s, CRAFT, w => w.action === 'chaos'), show(keptOf(s, CRAFT)?.action))
  await use(p)
  const step = n => p.wait(() => now(p) === `step-${n}`, 4000)
  if (!finds.check('a click on the item uses it', await step(1), `${steps(p)} steps, at ${now(p)}`)) return
  finds.check('and the item has other mods', await p.wait(() => mods(p).length > 0 && show(mods(p)) !== show(was), 3000), show(mods(p)))
  await p.act('move 5 5')
  await p.keep('craft-used')
  const once = show(mods(p))
  await use(p)
  finds.check('another click uses it again', await step(2), `${steps(p)} steps, at ${now(p)}`)
  await press(p, CRAFT, 'undo')
  finds.check('Undo goes one back, to what it was', await step(1) && await p.wait(() => show(mods(p)) === once, 3000), `at ${now(p)}: ${show(mods(p))}, not ${once}`)
  await p.key('Ctrl+Z')
  finds.check('Ctrl + Z goes back to your item', await step(0) && await p.wait(() => show(mods(p)) === show(was), 3000), `at ${now(p)}: ${show(mods(p))}`)
  await press(p, CRAFT, 'redo')
  finds.check('Redo goes forward', await step(1) && await p.wait(() => show(mods(p)) === once, 3000), `at ${now(p)}: ${show(mods(p))}`)
  finds.check('its cross shuts it', await shut(p, CRAFT))

  await p.overlay(false)
  await p.item(two)
  await p.key('Alt+C')
  finds.check('Alt + C on another item opens it with that one', await p.at(O, CRAFT, 8000) && await holds(p, second), `${second}; it says ${show(says(p))}`)
  finds.check('from its start', await step(0) && steps(p) === 1, `${steps(p)} steps, at ${now(p)}`)
  await p.keep('craft-other')
  await p.overlay(false)
  finds.check('not pinned it goes with the overlay', await p.gone(O, CRAFT))

  const p2 = await ctx.again()
  await p2.overlay(false)
  await p2.item(one)
  await p2.key('Alt+C')
  finds.check('after a restart Alt + C opens it', await p2.at(O, CRAFT, 10000) && await holds(p2, first), show(says(p2)))
  finds.check('with the Chaos Orb still in your hand', await p2.wait(() => inHand(p2), 3000), names(p2, within(p2, 'picked')))
  await shut(p2, CRAFT)
}, { covers: [] })

const scratch = part('craft-scratch', 150, 'With no item Craft starts from a base: the kind, a base found by typing, its level, Start. Made rare, a mod from the list goes on by a click on its tier and comes off by its menu.', '', async (p, finds) => {
  await must(p, CRAFT, 'craft')
  await press(p, CRAFT, 'craft-type')
  // A menu's lines go by their words.
  const anywhere = name => p.wait(() => p.place(O, name) ?? p.places(O, 'words').findLast(a => a[0] === name)?.[1], 4000)
  const tap = async name => { const at = await anywhere(name); if (!at) throw new NotReached(`no ${name}: ${names(p)}`); await p.click(middle(at)); await sleep(350) }
  await tap('type-Ring')
  if (!finds.check('Ring has its bases', await p.wait(() => p.place(O, 'base-0') && p.place(O, 'base-1'), 4000), names(p))) return
  await p.act('type sapp')
  finds.check('typing leaves the one with those letters', await p.wait(() => p.place(O, 'base-0') && !p.place(O, 'base-1'), 3000), names(p))
  await tap('base-0')
  await tap('quick-86')
  await tap('start')
  if (!finds.check('Start gives a white one', await holds(p, 'Sapphire Ring') && !mods(p).length, show(says(p)))) return
  await press(p, CRAFT, 'rarity-rare')
  finds.check('it can be made rare', await p.wait(() => now(p) === 'step-1', 3000), `at ${now(p)}`)

  await press(p, CRAFT, 'mod-search')
  await p.act('type maximum life')
  await sleep(500)
  const rows = () => { const l = within(p, 'prefixes'); return l ? inBox(p, l).filter(a => a[0] === 'row').map(a => ({ at: a[1], words: wordsIn(p, a[1]).join(' ') })) : [] }
  if (!finds.check('the search leaves the mods with those words', await p.wait(() => rows().length > 0 && rows().every(r => /life/i.test(r.words)), 4000), show(rows().map(r => r.words)))) return
  const life = rows().find(r => /to maximum Life$/.test(r.words)) ?? rows()[0]
  await p.click(middle(life.at))
  const tiers = () => { const l = within(p, 'prefixes'); return l ? inBox(p, l).filter(a => a[0].startsWith('tier-')) : [] }
  if (!finds.check('a click on one shows its tiers', await p.wait(() => tiers().length > 2, 3000), names(p, within(p, 'prefixes')))) return
  await p.keep('craft-tiers')
  await p.click(middle(tiers()[0][1]))
  if (!finds.check('a click on a tier puts it on the item', await p.wait(() => mods(p).length === 1 && /maximum Life/.test(mods(p)[0]), 4000), show(mods(p)))) return
  await to(p, within(p, 'mod-0'), 'right')
  await tap('Remove it')
  finds.check('and Remove it in its menu takes it off', await p.wait(() => now(p) === 'step-3' && !mods(p).length, 4000), `at ${now(p)}: ${show(mods(p))}`)
  await shut(p, CRAFT)
}, { covers: [] })

const pin = part('craft-pin', 120, 'Pinned, Craft stays on the screen when you go back to the game: a click on it reaches the game and does nothing in it, and neither a tooltip nor the currency in your hand is left. The pin is kept. Taken off, it goes with the overlay again.', 'How it looks over the game: that is in the picture.', async (p, finds, ctx, s) => {
  const [one] = HOLDS[ctx.game], name = nameOf(ctx, one)
  await p.overlay(false)
  await p.act('move 5 5')
  const bare = await p.shot('pin-none')
  await p.item(one)
  await p.key('Alt+C')
  if (!await p.at(O, CRAFT, 8000) || !await holds(p, name)) throw new NotReached(`Craft didn't open with ${name}: ${names(p)}`)
  // In your hand: used once.
  // Still picked from the part before, it isn't on the mouse any more, so a click on the item does nothing. A click on
  // the orb then puts it down, as in today's app, and another takes it up.
  if (await p.wait(() => inHand(p), 1000)) { await press(p, CRAFT, 'orb-chaos'); await p.wait(() => !inHand(p), 2000) }
  await press(p, CRAFT, 'orb-chaos')
  if (!await p.wait(() => inHand(p), 2000)) throw new NotReached(`the Chaos Orb wasn't taken up: ${names(p, within(p, 'picked'))}`)
  await use(p)
  if (!await p.wait(() => now(p) === 'step-1', 4000)) throw new NotReached(`the Chaos Orb was not used: at ${now(p)}`)
  await press(p, CRAFT, 'pin')
  finds.check('the pin is kept', await kept(p, s, CRAFT, w => w.pinned === true && !(w.wmFlags ?? []).includes('hide-on-blur')), show([keptOf(s, CRAFT)?.pinned, keptOf(s, CRAFT)?.wmFlags]))

  // A tooltip is up when you go.
  await p.act('move 5 5')
  await sleep(500)
  const had = count(p, 'Chaos Orb')
  await to(p, await spot(p, () => win(p), 'orb-chaos'))
  if (!await p.wait(() => count(p, 'Chaos Orb') > had, 3000)) throw new NotReached('no tooltip of the Chaos Orb')
  await p.overlay(false)
  if (!await p.wait(() => p.front(), 3000)) throw new NotReached('the game is not in front')
  await sleep(1200)
  const box = win(p)
  if (!finds.check('back in the game it stays', box && says(p).includes(name), names(p))) return
  const seen = (await p.shot('pin-play')).changed(bare, box.map(Math.round))
  finds.check('and is on the screen', seen.share > 0.4, `${Math.round(seen.share * 100)} % of its place changed`)
  finds.check('no tooltip is left', count(p, 'Chaos Orb') === had, `${count(p, 'Chaos Orb')} times Chaos Orb, ${had} without one`)
  await p.keep('craft-pinned')

  // A button that would do something at once.
  const at = steps(p), here = now(p), magic = within(p, 'rarity-magic')
  if (!magic) throw new NotReached(`no Magic to click: ${names(p, box)}`)
  await p.got()
  await p.click(middle(magic))
  await sleep(800)
  const got = await p.got()
  finds.check('a click on it reaches the game', got.split(' ').includes('click'), got || 'nothing')
  finds.check('and does nothing in it', steps(p) === at && now(p) === here, `${at} steps, then ${steps(p)}`)
  finds.check('the game is still in front', await p.front())
  await to(p, within(p, 'orb-chaos'))
  await sleep(1200)
  finds.check('nor does the mouse on it bring a tooltip', count(p, 'Chaos Orb') === had, `${count(p, 'Chaos Orb')} times Chaos Orb`)

  await p.overlay(true)
  await sleep(500)
  finds.check('with the overlay it is still there', win(p) && says(p).includes(name), names(p))
  await use(p)
  await sleep(600)
  finds.check('and the Chaos Orb is out of your hand', now(p) === here, `at ${now(p)}, not ${here}`)
  await press(p, CRAFT, 'pin')
  finds.check('the pin can be taken off', await kept(p, s, CRAFT, w => w.pinned === false && w.wmFlags.includes('hide-on-blur')), show([keptOf(s, CRAFT)?.pinned, keptOf(s, CRAFT)?.wmFlags]))
  await p.overlay(false)
  finds.check('then it goes with the overlay', await p.gone(O, CRAFT))
  await p.act('move 5 5')
}, { covers: [] })

// ---- Lab gems ----

const gemRows = p => { const w = p.place(O, GEMS); return w ? inBox(p, w).filter(a => a[0].startsWith('gem-') && !['gem-state', 'gem-mode'].includes(a[0])) : [] }
const lab = part('lab-gems', 120, "Lab gems has the dearest gems of each colour from the saved prices, with the gem's tooltip. Another gem to bring, thin prices left out, the other tab and a least profit are all kept, and there after a restart. A base opens its versions.", 'What the numbers say: the same sums are compared with today\'s in the unit tests.', async (p, finds, ctx, s) => {
  await must(p, GEMS, 'lab gems')
  const box = q => q.place(O, GEMS)
  if (!finds.check('each colour has its gems', await p.wait(() => ['Red', 'Green', 'Blue'].some(c => p.inside(O, box(p), `pool-${c}`)) && gemRows(p).length > 2, 9000), names(p, box(p)))) return
  finds.check('and its worth', p.inside(O, box(p), 'ev-Red'), names(p, box(p)))
  await p.keep('lab-gems')
  const [row, at] = gemRows(p)[0], gem = row.slice(4), had = count(p, gem)
  await to(p, at)
  finds.check("its tooltip is the gem's", await p.wait(() => count(p, gem) > had, 3000), gem)
  await press(p, GEMS, 'state-1')
  finds.check('a click on another gem to bring is kept', await kept(p, s, GEMS, w => w.gemState === '1'), show(keptOf(s, GEMS)?.gemState))
  await press(p, GEMS, 'skip-thin')
  finds.check('so is leaving thin prices out', await kept(p, s, GEMS, w => w.skipThin === true), show(keptOf(s, GEMS)?.skipThin))
  await press(p, GEMS, 'skip-thin')
  await press(p, GEMS, 'state-20/20')

  const bases = q => { const w = box(q); return w ? inBox(q, w).filter(a => a[0].startsWith('base-')) : [] }
  await press(p, GEMS, 'tab-Specific gem')
  if (!finds.check('the other tab lists the bases', await p.wait(() => bases(p).length > 2, 4000), names(p, box(p)))) return
  await p.click(middle(bases(p)[0][1]))
  finds.check('a click on one opens its versions', await p.wait(() => p.inside(O, box(p), 'versions') && gemRows(p).length > 0, 3000), names(p, box(p)))
  const many = bases(p).length
  await write(p, GEMS, 'min-profit', '999999')
  await p.key('Enter')
  finds.check('a least profit leaves out what is under it', await p.wait(() => !!box(p) && !bases(p).length, 4000), `${many}, then ${bases(p).length}`)
  finds.check('and is kept', await kept(p, s, GEMS, w => w.minProfit === 999999 && w.view === 'specific'), show([keptOf(s, GEMS)?.minProfit, keptOf(s, GEMS)?.view]))
  await write(p, GEMS, 'min-profit', '1')
  await p.key('Enter')
  finds.check('one smaller brings them back', await p.wait(() => bases(p).length > 2, 4000), String(bases(p).length))
  finds.check('the window shuts', await shut(p, GEMS))
  await p.overlay(false)
  await sleep(1000)
  const p2 = await ctx.again()
  await must(p2, GEMS, 'lab gems')
  finds.check('after a restart it is on that tab', await p2.wait(() => bases(p2).length > 2, 9000), names(p2, box(p2)))
  await shut(p2, GEMS)
}, { covers: [] })

const PLACES = { room: ['3_Labyrinth_OH_straight', 'Estate Path', 68], home: ['HideoutLuxurious', 'Luxurious Hideout', 60] }
let seeds = 71000
const onCard = part('lab-gems-card', 75, "In the lab, with no tool opened since the start, the Labyrinth's card has the dearest gem of each colour with its price; at home there is no such card.", '', async (p, finds, ctx, s) => {
  const enter = ([id, name, level]) => ctx.logged(s.kept, ctx.game, [`Generating level ${level} area "${id}" with seed ${++seeds}`, `: You have entered ${name}.`])
  enter(PLACES.home)
  await sleep(1500)
  finds.check('no icon at home', !p.place('dock', 'icon lab') && !p.place('dock', 'icon lab-gems'), names(p))
  enter(PLACES.room)
  const box = await card(p, 'lab')
  if (!finds.check("in the lab its icon opens the card", box)) return
  const line = c => p.inside(O, box, `lab-top-${c}`) ?? p.inside('dock', box, `lab-top-${c}`)
  finds.check('with the dearest gem of a colour', await p.wait(() => ['Red', 'Green', 'Blue'].filter(line).length > 0, 6000), names(p))
  finds.check('and no icon of its own beside it', !p.place('dock', 'icon lab-gems'))
  finds.check('the game is still in front', await p.front())
  await p.keep('lab-gems-card')
  await p.act('move 5 5')
  enter(PLACES.home)
  finds.check('at home it goes', await p.gone('dock', 'icon lab', 8000))
}, { covers: [] })

// ---- the starts ----

/** Both as a player has had them a while. */
const settings = (c, game) => {
  wants(c, CRAFT, { wmTitle: 'Craft', wmFlags: ['hide-on-blur'], pinned: false, anchor: { pos: 'cc', x: 50, y: 50 }, moved: true, hotkey: 'Alt + C', action: null, omens: [], lastBase: null, lastLevel: null })
  if (game === 1) { wants(c, GEMS, { wmTitle: 'Lab gems', view: 'color', gemState: '20/20', specificMode: 'random', topN: 5, minProfit: 0 }); wants(c, 'woke-lab', { wmTitle: 'Labyrinth' }) }
}
const open = saved => start(ctx => ({ run: 'tools', title: `Woke craft ${ctx.game}`, saved, page: false, change: c => settings(c, ctx.game) }))
export default [
  { name: 'craft-window', page: true, start: 60000, open: open(true), parts: [scratch, item, pin] },
  { name: 'lab-gems', page: true, games: [1], start: 60000, open: open(web => price(web, gemPrices())), parts: [onCard, lab] }
]
