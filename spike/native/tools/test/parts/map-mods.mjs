// Map mods and the card of a copied map, waystone or tablet, both drawn by the app itself. Every place comes from
// what the app says of itself, every rating from the settings file. All parts are also played on a made-up app,
// fake/map-mods.mjs. How to write one: ../WRITING-PARTS.md.
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { cross } from '../png.mjs'
import { sleep } from '../session.mjs'
import { must, shutOwn } from './campaign.mjs'
import { config, widget, without } from './settings-page.mjs'
import { wants } from './windows.mjs'

const show = v => JSON.stringify(v)
export const MAP = 'woke-map-mods', CARD = 'woke-map-check'
const LIB = 'woke-regex-library', KEYS = { card: 'Alt+M', paste: 'Ctrl+Alt+J' }
/** A mod that a new player has not rated, and that the item of `ITEM` has: what is typed for it, and its row. */
export const MOD = { 1: { type: 'temporal chains', words: /Cursed with Temporal Chains/i }, 2: { type: 'penetrates', words: /Damage Penetrates/i } }
const ITEM = { 1: 'items/map-rare-t16.txt', 2: 'poe2/RareWaystoneT15Corrupted.txt' }, OTHER = { 1: 'items/rare-belt-catalysed.txt', 2: 'poe2/TabletRareRemnant.txt' }
const TABS = { 1: ['Maps', 'Heist', 'Charts', 'Planner'], 2: ['Waystones', 'Tablets', 'Planner', 'Juice', 'Trials', 'Expedition'] }

// ---- where things are ----

const names = p => [...new Set(p.places('overlay').map(a => a[0]))].slice(0, 60).join(', ') || 'nothing'
const meet = (a, b) => { const c = cross(a, b); return c[2] > 0 && c[3] > 0 }
// The map card's buttons stand under its frame.
const within = (p, of, name, kind = 'areas') => { const box = p.place('overlay', of)?.with(3, p.place('overlay', of)[3] + (of === CARD ? 30 : 0)); return box ? p.places('overlay', kind).filter(a => (name instanceof RegExp ? name.test(a[0]) : a[0] === name) && meet(a[1], box)) : [] }
const words = (p, of) => within(p, of, /./, 'words').map(a => a[0])
async function press (p, name, of = MAP) {
  const b = await p.wait(() => within(p, of, name)[0]?.[1], 3000)
  if (!b) throw new NotReached(`no ${name} in ${of}: ${names(p)}`)
  await p.click(middle(b))
  await sleep(300)
}
/** Its words typed into a field, in place of what stood there. */
async function write (p, name, what) { await press(p, name); await p.key('Ctrl+A'); await p.act(`type ${what}`); await sleep(500) }
/** Typed into the box over the list. */
export const find = (p, what) => write(p, 'find', what)
/** The number of the row that has these words, or null. */
export function rowOf (p, re, of = MAP) {
  const said = within(p, of, re, 'words')[0]
  if (!said) return null
  // The chip that stands at the height of the words.
  const y = said[1][1] + said[1][3] / 2, chip = within(p, of, /^rate-\d+$/).find(a => y >= a[1][1] - 6 && y < a[1][1] + a[1][3] + 6)
  return chip ? +chip[0].slice(5) : null
}
/** A click on the chip of that row. */
export async function rate (p, re, of = MAP) {
  const n = await p.wait(() => rowOf(p, re, of) ?? '', 4000)
  if (n === '' || n === false || n === null) throw new NotReached(`no row says ${re}: ${words(p, of).slice(0, 12).join(' | ') || names(p)}`)
  await press(p, `rate-${n}`, of)
}
/** The ratings of maps, or of waystones, in the settings file. */
export function ratingsOf (s, game) {
  const w = widget(config(s), MAP)
  return (game === 2 ? w?.poe2?.waystone?.ratings : (w?.profiles?.find(x => x.id === w.activeProfile) ?? w?.profiles?.[0])?.ratings) ?? {}
}
/** How the mod is rated there: deadly is Bad, warn Care, good Want, and ok none. */
export const ratingOf = (s, game, mod = MOD[game]) => Object.entries(ratingsOf(s, game)).find(([k]) => mod.words.test(k))?.[1] ?? 'ok'
/** The search as the window has it, for the game's box. */
const search = p => words(p, 'stash-search').find(w => w.startsWith('"')) ?? ''
const lines = got => [...got.matchAll(/paste\[(.*?)\](?= |$)/g)].map(m => m[1])

/** The game's item copied with the card's key. */
async function copy (p, file) {
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  await p.act('move 900 500')
  await p.item(file)
  await p.key(KEYS.card)
}
const verdict = p => words(p, 'verdict')[0] ?? null

// ---- the window ----

const window = [
  part('map-mods-window', 150, 'Map mods opens from All tools with its list. A mod found by its words and clicked is Bad, goes into the search at once and into the settings; Copy puts the search on the clipboard, Paste and its key type it into the game\'s box once; all of it is there after a restart.', 'That the search finds the right maps in the real stash: the tests hold it against today\'s app.', async (p, finds, ctx, s) => {
    const mod = MOD[ctx.game], now = () => ratingOf(s, ctx.game)
    if (now() !== 'ok') throw new NotReached(`the mod is rated ${now()} already on a new player's`)
    await must(p, MAP, 'map mods')
    if (!finds.check('it lists mods', await p.wait(() => within(p, MAP, /^rate-\d+$/).length > 5, 8000), names(p))) return
    await p.act('move 5 5'); await sleep(400)
    await p.keep('window')
    const was = search(p)
    await find(p, mod.type)
    finds.check('the box over the list finds the mod', await p.wait(() => rowOf(p, mod.words) !== null, 3000), words(p, MAP).slice(0, 14).join(' | '))
    await rate(p, mod.words)
    finds.check('a click rates it Bad', await p.wait(() => now() === 'deadly', 6000, 150), now())
    finds.check('and the search leaves it out', await p.wait(() => search(p) !== was && search(p).length > 3, 3000), `${was}, then ${search(p)}`)
    await press(p, 'clear')
    await p.act('move 5 5'); await sleep(400)
    await p.keep('rated')

    const text = search(p)
    await p.act('clip something else')
    await press(p, 'copy')
    finds.check('Copy puts that search on the clipboard', await p.wait(async () => await p.act('clip') === text, 3000), `the window says ${text}, the clipboard ${await p.act('clip')}`)
    await p.got()
    await press(p, 'paste')
    await p.wait(() => p.front(), 3000)
    await sleep(900)
    let got = await p.got()
    finds.check("Paste types it into the game's box, once", show(lines(got)) === show([text]) && /Ctrl\+F/.test(got), `the game got "${got}"`)
    if (!await p.overlay(false)) throw new NotReached('the game is not in front')
    await p.got()
    await p.key(KEYS.paste)
    await sleep(1100)
    got = await p.got()
    finds.check('and so does its key, with the window shut', show(lines(got)) === show([text]) && await p.front(), `the game got "${got}"`)

    await sleep(1200)
    const q = await ctx.again()
    finds.check('after a restart the rating is kept', now() === 'deadly', now())
    await must(q, MAP, 'map mods')
    finds.check('and the window has the same search', await q.wait(() => search(q) === text, 6000), `${text}, then ${search(q)}`)
    await shutOwn(q, MAP)
    await q.overlay(false)
  }, { covers: [] }),
  part('map-mods-tabs', 120, 'Each tab opens with its own contents, and a minimum counts as it is typed.', 'How they look: the pictures.', async (p, finds, ctx, s) => {
    await must(p, MAP, 'map mods')
    const seen = new Set()
    for (const t of TABS[ctx.game]) {
      await press(p, `tab-${t}`)
      await p.act('move 5 5')
      // Its words, without the tabs' own: another tab's would be seen again.
      const own = await p.wait(() => { const w = words(p, MAP).filter(w => w && !TABS[ctx.game].includes(w)); return w.length > 4 && !seen.has(show(w)) && w }, 6000)
      finds.check(`${t} has contents of its own`, own, words(p, MAP).slice(0, 10).join(' | ') || names(p))
      if (own) seen.add(show(own))
      await sleep(500)
      await p.keep(t.toLowerCase())
    }
    await press(p, `tab-${TABS[ctx.game][0]}`)
    const field = ctx.game === 1 ? 'min-quantity' : 'min-rarity', was = search(p)
    const min = () => { const w = widget(config(s), MAP); return ctx.game === 1 ? w?.profiles?.[0]?.mins?.quantity : w?.poe2?.waystone?.mins?.rarity }
    await write(p, field, '80')
    finds.check('a minimum typed, with no Enter, is in the search', await p.wait(() => search(p) !== was, 3000), `${was}, then ${search(p)}`)
    finds.check('and in the settings', await p.wait(() => min() === 80, 6000, 150), String(min()))
    await p.keep('minimum')
    await p.key('Ctrl+A'); await p.key('Delete')
    finds.check('emptied, it is out of the search again', await p.wait(() => search(p) === was, 3000), `${was}, then ${search(p)}`)
    finds.check('its cross shuts the window', await shutOwn(p, MAP), names(p))
    await p.overlay(false)
  }, { covers: [] }),
  part('map-mods-saved', 60, 'A search is saved to the Regex library under a name, and saved again it is only renamed.', 'The Regex library itself.', async (p, finds, ctx, s) => {
    const list = () => { const w = widget(config(s), LIB); return (ctx.game === 2 ? w?.poe2?.entries : w?.entries) ?? [] }
    await must(p, MAP, 'map mods')
    await find(p, MOD[ctx.game].type)
    if (ratingOf(s, ctx.game) === 'ok') await rate(p, MOD[ctx.game].words)
    await p.wait(() => search(p).length > 3, 3000)
    const text = search(p), before = list().length, mine = () => list().filter(e => e.text === text)
    if (!text || mine().length) throw new NotReached(`nothing to save: ${text}`)
    const save = async name => {
      await press(p, 'save')
      if (!await p.at('overlay', 'save-box')) throw new NotReached(`Save asks for no name: ${names(p)}`)
      await p.act(`type ${name}`)
      await sleep(400)
      await p.keep(`saving ${name}`)
      await press(p, 'save-it')
    }
    await save('Woke test one')
    finds.check('it is in the library', await p.wait(() => mine()[0]?.name === 'Woke test one', 6000, 150), show(mine()))
    await save('Woke test two')
    finds.check('saved again it has the other name', await p.wait(() => mine()[0]?.name === 'Woke test two', 6000, 150), show(mine()))
    finds.check('and is there once', mine().length === 1 && list().length === before + 1, `${list().length} saved, ${before} before`)
    await shutOwn(p, MAP)
    await p.overlay(false)
  }, { covers: [] })
]

// ---- the card ----

const card = [
  part('map-check-card', 120, "The key copies the hovered map or waystone once and its card says whether to run it. A mod rated on the card changes that at once, is rated in Map mods too, and the card is right again for the next copy. Something that isn't a map says so.", 'What a map of every kind says: the tests hold the verdicts against today\'s app.', async (p, finds, ctx, s) => {
    const mod = MOD[ctx.game], now = () => ratingOf(s, ctx.game)
    if (now() !== 'ok') throw new NotReached(`the mod is rated ${now()} already on a new player's`)
    if (!await p.overlay(false)) throw new NotReached('the game is not in front')
    await p.got()
    await copy(p, ITEM[ctx.game])
    if (!finds.check('the key opens the card', await p.at('overlay', CARD, 8000), names(p))) return
    await p.wait(() => verdict(p), 3000)
    const first = verdict(p), got = await p.got()
    finds.check('the item was copied once', got.split(' ').filter(k => k === 'Ctrl+C').length === 1 && !lines(got).length, `the game got "${got}"`)
    finds.check('it says what to do with it', first && first !== 'Dangerous', String(first))
    finds.check('and lists its mods', await p.wait(() => rowOf(p, mod.words, CARD) !== null, 3000), words(p, CARD).join(' | '))
    await sleep(300)
    await p.keep('card')
    await rate(p, mod.words, CARD)
    finds.check('a mod rated Bad there says Dangerous', await p.wait(() => verdict(p) === 'Dangerous', 3000), `${first}, then ${verdict(p)}`)
    finds.check('and is rated so in the settings', await p.wait(() => now() === 'deadly', 6000, 150), now())
    await p.keep('card-skip')
    await press(p, 'close-card', CARD)
    finds.check('Close goes back to the game', await p.gone('overlay', CARD) && await p.front(), names(p))
    await copy(p, ITEM[ctx.game])
    finds.check('copied again it says the same', await p.at('overlay', CARD, 8000) && await p.wait(() => verdict(p) === 'Dangerous', 3000), String(verdict(p)))
    await press(p, 'to-map-mods', CARD)
    if (finds.check('Map mods opens from it', await p.at('overlay', MAP, 6000), names(p))) {
      finds.check('and the card goes', await p.gone('overlay', CARD), names(p))
      await shutOwn(p, MAP)
    }
    await copy(p, OTHER[ctx.game])
    const said = await p.at('overlay', CARD, 8000) && await p.wait(() => words(p, CARD).length && words(p, CARD), 3000)
    // PoE 1's is a belt; PoE 2's is a tablet, which has a card of its own.
    finds.check(ctx.game === 1 ? "a belt has no verdict, and the card says why" : 'a tablet has its own verdict', said && (ctx.game === 1 ? verdict(p) === null && said.some(w => /isn't a map/i.test(w)) : !!verdict(p) && rowOf(p, mod.words, CARD) === null), (said || []).join(' | '))
    await p.keep('other')
    await p.key('Escape')
    finds.check('Escape shuts it', await p.gone('overlay', CARD), names(p))
    await p.overlay(false)
  }, { covers: [] }),
  part('map-check-place', 90, "The card comes beside the mouse. Moved by its title it opens there from then on, also after a restart, and it goes with the overlay.", '', async (p, finds, ctx) => {
    const near = (a, b) => !!a && !!b && Math.abs(a[0] - b[0]) < 8 && Math.abs(a[1] - b[1]) < 8
    const up = async q => { await copy(q, ITEM[ctx.game]); const at = await q.at('overlay', CARD, 8000); await sleep(500); if (!at) throw new NotReached(`no card: ${names(q)}`); return q.place('overlay', CARD) }
    const first = await up(p), { w, h } = ctx.screen
    finds.check('it is whole on the screen', first[0] >= 0 && first[1] >= 0 && first[0] + first[2] <= w && first[1] + first[3] <= h, show(first))
    const bar = within(p, CARD, 'title')[0]?.[1]
    if (!bar) throw new NotReached(`the card has no title to move it by: ${names(p)}`)
    const from = [bar[0] + 30, bar[1] + bar[3] / 2].map(Math.round), by = [first[0] > w / 2 ? -250 : 250, 90]
    await p.act(`drag ${from.join(' ')} ${from[0] + by[0]} ${from[1] + by[1]}`)
    await sleep(900)
    const moved = p.place('overlay', CARD)
    if (!finds.check('it moves by its title', moved && Math.abs(moved[0] - first[0]) > 150, `${show(first)}, then ${show(moved)}`)) return
    await p.overlay(false)
    finds.check('it goes with the overlay', await p.gone('overlay', CARD), names(p))
    const again = await up(p)
    finds.check('the next one opens where it was moved to', near(again, moved), `${show(moved)}, then ${show(again)}`)
    await p.key('Escape')
    await sleep(1500)
    const q = await ctx.again(), later = await up(q)
    finds.check('after a restart too', near(later, moved), `${show(moved)}, then ${show(later)}`)
    await q.key('Escape')
    await q.overlay(false)
  }, { covers: [] })
]

// ---- what the app starts with ----

const change = c => {
  c.woke.hints = without
  wants(c, MAP, { wmTitle: 'Map mods', hotkey: 'Alt + M', regexHotkey: 'Ctrl + Alt + J' })
}
const area = (name, parts) => ({ name, page: true, games: [1, 2], start: 60000, parts, open: start(ctx => ({ run: 'tools', title: `Woke map mods ${ctx.game}`, saved: true, page: false, change })) })
// Each starts from a new player's ratings, and none asks the tools' page. `page` of an area only says that it's a tool's.
export default [area('map-mods-window', [window[0]]), area('map-mods-tabs', window.slice(1)), area('map-mods-card', [card[0]]), area('map-mods-place', [card[1]])]
