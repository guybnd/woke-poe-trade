// Item info, which the app draws itself: the card of a copied item, its pages on other sites, and the saved ones.
// Every place and address comes from what the app says of itself. Both parts are also played on a made-up app,
// fake/item-info.mjs. How to write one: ../WRITING-PARTS.md.
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { cross } from '../png.mjs'
import { sleep } from '../session.mjs'
import { shutOwn } from './campaign.mjs'
import { config, widget, without } from './settings-page.mjs'
import { wants } from './windows.mjs'

const show = v => JSON.stringify(v)
export const INFO = 'item-check'
const KEYS = { card: 'Alt+I', wiki: 'Ctrl+Alt+W', poedb: 'Ctrl+Alt+P', saved: 'Ctrl+Alt+B' }
export const WIKI = /^https:\/\/www\.poe2?wiki\.net\/wiki\//, POEDB = /^https:\/\/poe2?db\.tw\/us\//
/** A weapon, for its damage, and the name its pages go by. */
const WEAPON = { 1: ['items/rare-sword-local-phys.txt', 'Reaver Sword'], 2: ['poe2/RareSpear.txt', 'Spiked Spear'] }

const names = p => [...new Set(p.places('overlay').map(a => a[0]))].slice(0, 60).join(', ') || 'nothing'
const meet = (a, b) => { const c = cross(a, b); return c[2] > 0 && c[3] > 0 }
const inside = (p, kind = 'areas') => { const box = p.place('overlay', INFO); return box ? p.places('overlay', kind).filter(a => meet(a[1], box)) : [] }
/** The words in the window: a page's address, the names of the saved ones. */
export const said = p => inside(p, 'words').map(a => a[0])
/** The address of the page the window is on. It needn't have loaded. */
export const pageOf = p => said(p).find(w => /^https?:/.test(w)) ?? null
async function press (p, name) {
  const b = await p.wait(() => inside(p).find(a => a[0] === name)?.[1], 3000)
  if (!b) throw new NotReached(`no ${name} in Item info: ${names(p)}`)
  await p.click(middle(b))
  await sleep(300)
}
const lines = got => [...got.matchAll(/paste\[(.*?)\](?= |$)/g)].map(m => m[1])
/** One of its keys, over the weapon in the inventory's half of the game or in the other. */
async function key (p, ctx, k, right = false) {
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')
  await p.act(`move ${right ? ctx.screen.w - 200 : 200} 500`)
  await p.item(WEAPON[ctx.game][0])
  await p.got()
  await p.key(k)
}
const saved = s => widget(config(s), INFO)?.bookmarks ?? []

const card = part('item-info-card', 120, "The key copies the weapon under the mouse once and its card says its damage, beside the inventory. Find in stash types its name into the game's box once. Wiki makes the card a big page of that item, which goes with the overlay and comes back with it, until its cross.", "The sites themselves don't load: only this PC answers. The damage of every kind of item: the tests hold it against today's app.", async (p, finds, ctx) => {
  const { w } = ctx.screen, words = WEAPON[ctx.game][1].replaceAll(' ', '_')
  await key(p, ctx, KEYS.card, true)
  if (!finds.check('the key opens the card', await p.at('overlay', INFO, 8000) && await p.at('overlay', 'card'), names(p))) return
  const got = await p.got()
  finds.check('the item was copied once', got.split(' ').filter(k => k === 'Ctrl+C').length === 1 && !lines(got).length, `the game got "${got}"`)
  const dps = () => ['dps-physical', 'dps-elemental', 'dps'].map(n => { const b = p.place('overlay', n); return b ? +(p.places('overlay', 'words').find(a => meet(a[1], b))?.[0] ?? NaN) : NaN })
  await p.wait(() => dps().every(n => n >= 0), 3000)
  const [phys, elem, both] = dps()
  finds.check('it says the damage, and the two make the whole', both > 0 && Math.abs(phys + elem - both) <= 1, show(dps()))
  const small = p.place('overlay', INFO)
  finds.check('it stands on the right, beside the inventory', small[0] + small[2] / 2 > w / 2, show(small))
  await sleep(300)
  await p.keep('card')
  await press(p, 'find-in-stash')
  await p.wait(() => p.front(), 3000)
  await sleep(900)
  const typed = await p.got()
  finds.check("Find in stash types its name into the game's box, once", lines(typed).length === 1 && /^".+"$/.test(lines(typed)[0]) && /Ctrl\+F/.test(typed), `the game got "${typed}"`)

  await key(p, ctx, KEYS.card)
  if (!finds.check('the card opens again, on the other side', await p.wait(() => { const b = p.place('overlay', 'card'); return b && b[0] + b[2] / 2 < w / 2 }, 8000), show(p.place('overlay', INFO)))) return
  // Beside the stash: the page takes the card's place from the same edge on, too wide to stay in that half.
  const edge = p.place('overlay', INFO)[0]
  await press(p, 'open-wiki')
  const url = await p.wait(() => pageOf(p), 6000)
  finds.check("Wiki opens that item's page", url && WIKI.test(url) && url.includes(words), String(url))
  await sleep(600)
  const big = p.place('overlay', INFO)
  finds.check('in a big window, from the same edge on', big && big[2] > small[2] * 1.5 && Math.abs(big[0] - edge) <= 2 && big[0] + big[2] <= w, `the card from ${edge} on, then ${show(big)}`)
  await p.keep('page')
  await p.key('Escape')
  finds.check('Escape goes back to the game', await p.wait(() => p.front(), 3000) && await p.gone('overlay', INFO), names(p))
  await p.overlay(true)
  finds.check('and the page is back with the overlay', await p.at('overlay', INFO, 4000) && await p.wait(() => pageOf(p) === url, 3000), String(pageOf(p)))
  finds.check('its cross shuts it', await shutOwn(p, INFO), names(p))
  finds.check('and goes back to the game', await p.wait(() => p.front(), 3000))
  await p.overlay(true)
  await sleep(900)
  finds.check('it stays shut with the next overlay', !p.place('overlay', INFO), names(p))
  await p.overlay(false)
}, { covers: [] })

const pages = part('item-info-pages', 150, "With a page open the other pages' keys go to their tabs, and the key of the tab you're on opens the player's own browser and shuts the window. A page saved with the star is in the settings and in the list, also after a restart; removed, Undo brings it back.", "The player's browser isn't started: the app only says which address it would open.", async (p, finds, ctx, s) => {
  const words = WEAPON[ctx.game][1].replaceAll(' ', '_')
  if (saved(s).length) throw new NotReached(`a new player has saved pages: ${show(saved(s))}`)
  await key(p, ctx, KEYS.wiki)
  const wiki = await p.wait(() => pageOf(p), 8000)
  if (!finds.check("the wiki's key opens the item's page", wiki && WIKI.test(wiki) && wiki.includes(words), String(wiki))) return
  await press(p, 'star')
  finds.check('the star saves it', await p.wait(() => saved(s).some(b => b.url === wiki), 6000, 150), show(saved(s)))
  await p.key(KEYS.poedb)
  const poedb = await p.wait(() => POEDB.test(pageOf(p) ?? '') && pageOf(p), 4000)
  finds.check("poedb's key goes to its tab", poedb && poedb.includes(words), String(pageOf(p)))
  await sleep(800)
  await p.keep('tabs')
  p.mark()
  await p.key(KEYS.poedb)
  finds.check("pressed again, it is the player's own browser", await p.wait(() => p.said(`not opened, this start calls no real site: ${poedb}`), 4000), `not said of ${poedb}`)
  finds.check('and the window is shut', await p.gone('overlay', INFO), names(p))
  if (!await p.overlay(false)) throw new NotReached('the game is not in front')

  await sleep(1200)
  const q = await ctx.again()
  await q.overlay(true)
  await sleep(900)
  finds.check('after a restart it is not open', !q.place('overlay', INFO), names(q))
  if (!await q.overlay(false)) throw new NotReached('the game is not in front')
  await q.got()
  await q.key(KEYS.saved)
  finds.check('the bookmarks key lists the saved one, and copies nothing', await q.at('overlay', INFO, 8000) && await q.wait(() => inside(q).some(a => /^bookmark-\d+$/.test(a[0])), 4000) && !await q.got(), names(q))
  await sleep(300)
  await q.keep('bookmarks')
  const row = inside(q).find(a => /^bookmark-\d+$/.test(a[0]))?.[0]
  if (!row) throw new NotReached(`no saved page in the list: ${names(q)}`)
  await press(q, row.replace('bookmark-', 'bookmark-remove-'))
  finds.check('it can be removed', await q.wait(() => !saved(s).length, 6000, 150), show(saved(s)))
  await press(q, 'note-undo')
  finds.check('and Undo brings it back as it was', await q.wait(() => saved(s)[0]?.url === wiki, 6000, 150), show(saved(s)))
  await press(q, row)
  finds.check('a click opens it here', await q.wait(() => pageOf(q) === wiki, 4000), String(pageOf(q)))
  await shutOwn(q, INFO)
  await q.overlay(false)
}, { covers: [] })

const change = c => {
  c.woke.hints = without
  wants(c, INFO, { hotkey: 'Alt + I', wikiKey: 'Ctrl + Alt + W', poedbKey: 'Ctrl + Alt + P', bookmarksKey: 'Ctrl + Alt + B' })
}
const area = (name, parts) => ({ name, page: true, games: [1, 2], start: 60000, parts, open: start(ctx => ({ run: 'tools', title: `Woke item info ${ctx.game}`, saved: true, page: false, change })) })
export default [area('item-info-card', [card]), area('item-info-pages', [pages])]
