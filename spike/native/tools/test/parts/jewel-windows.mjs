// The Jewel searcher (both games) with its tabs, and PoE 1's Watcher's Eye finder, drawn by the app itself. Every place
// comes from what the app says of itself (`overlay where`). How to write one: ../WRITING-PARTS.md.
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { inBox, kept, keptOf, must, names, press, shut, spot, to, wordsIn, write } from './market-windows.mjs'
import { wants } from './windows.mjs'

const show = v => JSON.stringify(v), O = 'overlay'
export const JEWELS = 'woke-megalo', EYE = 'woke-watchers-eye'
const NAME = { [JEWELS]: 'jewel searcher', [EYE]: "watcher's eye" }

const win = (p, type) => p.place(O, type)
const has = (p, type, name) => { const w = win(p, type); return !!w && !!p.inside(O, w, name) }
/** The names in the window that begin so, without that beginning, from the top down. */
const rows = (p, type, begins) => (win(p, type) ? inBox(p, win(p, type)).filter(a => a[0].startsWith(begins)).map(a => a[0].slice(begins.length)) : [])
const count = (p, word) => p.places(O, 'words').filter(a => a[0] === word).length
/** Something of an open menu, which can hang out of the window, or one of a few choices: by its name, or by its words, the last drawn. */
async function choose (p, name) {
  const at = await p.wait(() => p.place(O, name) ?? p.places(O, 'words').findLast(a => a[0] === name)?.[1], 3000)
  if (!at) throw new NotReached(`no ${name} there: ${names(p)}`)
  await p.click(middle(at))
  await sleep(350)
}
/** A menu that a press has just shut isn't opened by the next one at once. */
const again = () => sleep(500)
/** The price check over it all, by its league. */
const checks = (p, ms = 8000) => p.wait(() => p.place(O, 'league'), ms)

const searcher = part('jewel-searcher', 150, 'The Jewel searcher opens with the notables, a tag found by typing and added lists those with it, and ticks are kept. In Rare jewels a mod can be wanted and then a must, a set is saved, cleared and loaded. All of it is there after a restart.', "The search it makes: it is compared with today's in the unit tests.", async (p, finds, ctx, s) => {
  const rare = w => w?.rare?.[`poe${ctx.game}`] ?? {}
  await must(p, JEWELS, NAME[JEWELS])
  await press(p, JEWELS, 'add-tags')
  if (!finds.check('Tags has them all', await spot(p, () => win(p, JEWELS), 'tag-browser', 9000), names(p, win(p, JEWELS)))) return
  await write(p, JEWELS, 'find-tag', 'phys')
  finds.check('typing leaves those with these letters', await p.wait(() => has(p, JEWELS, 'add-Physical') && !has(p, JEWELS, 'add-Fire'), 3000), show(rows(p, JEWELS, 'add-')))
  await press(p, JEWELS, 'add-Physical')
  await press(p, JEWELS, 'add-tags')
  if (!finds.check('the tag added has its notables', await p.wait(() => has(p, JEWELS, 'group-Physical'), 4000), show(rows(p, JEWELS, 'group-')))) return
  await press(p, JEWELS, 'tick-Physical')
  finds.check('one click ticks all of them, which is kept', await kept(p, s, JEWELS, w => Object.keys(w.picks ?? {}).length > 0), show(keptOf(s, JEWELS)?.picks))
  await p.act('move 5 5')
  await p.keep('jewels-notables')
  await choose(p, 'Weight')
  finds.check('so is the kind of search', await kept(p, s, JEWELS, w => w.mode === 'weight'), show(keptOf(s, JEWELS)?.mode))

  await press(p, JEWELS, 'tab-Rare jewels')
  if (!finds.check('Rare jewels has its tags', await p.wait(() => has(p, JEWELS, 'tag-Attack'), 9000), names(p, win(p, JEWELS)))) return
  if (!(rare(keptOf(s, JEWELS)).tags ?? []).includes('Attack')) await press(p, JEWELS, 'tag-Attack')
  const mods = () => rows(p, JEWELS, 'tick-')
  if (!finds.check('and mods with them', await p.wait(() => mods().length > 3, 4000), names(p, win(p, JEWELS)))) return
  const one = mods()[0], pick = w => Object.values(rare(w).picks ?? {})
  await press(p, JEWELS, `tick-${one}`)
  finds.check('a click wants a mod', await kept(p, s, JEWELS, w => pick(w).length === 1 && pick(w)[0].must === false), show(rare(keptOf(s, JEWELS)).picks))
  await press(p, JEWELS, `tick-${one}`)
  finds.check('another makes it a must', await kept(p, s, JEWELS, w => pick(w).length === 1 && pick(w)[0].must === true), show(rare(keptOf(s, JEWELS)).picks))
  await press(p, JEWELS, 'saved')
  if (!await p.at(O, 'saved-list')) throw new NotReached(`Saved didn't open: ${names(p)}`)
  await p.act('type mine')
  await sleep(300)
  await choose(p, 'save-set')
  const sets = w => Object.values(w?.rare?.saved ?? {}).flat().map(x => x.name)
  finds.check('a set is saved under its name', await kept(p, s, JEWELS, w => sets(w).includes('mine')), show(sets(keptOf(s, JEWELS))))
  if (p.place(O, 'saved-list')) await p.key('Escape')
  await press(p, JEWELS, 'clear-picks')
  finds.check('Clear takes the mods off', await kept(p, s, JEWELS, w => pick(w).length === 0), show(rare(keptOf(s, JEWELS)).picks))
  await again()
  await press(p, JEWELS, 'saved')
  await choose(p, 'saved-mine')
  finds.check('and the set brings them back', await kept(p, s, JEWELS, w => pick(w).length === 1 && pick(w)[0].must === true), show(rare(keptOf(s, JEWELS)).picks))
  if (p.place(O, 'saved-list')) await p.key('Escape')
  await p.act('move 5 5')
  await sleep(300)
  await p.keep('jewels-rare')
  finds.check('its cross shuts it', await shut(p, JEWELS))
  await must(p, JEWELS, NAME[JEWELS])
  finds.check('it opens again where it was', await p.wait(() => has(p, JEWELS, `tick-${one}`), 6000), names(p, win(p, JEWELS)))
  await sleep(1200)
  const p2 = await ctx.again()
  await must(p2, JEWELS, NAME[JEWELS])
  finds.check('and after a restart', await p2.wait(() => has(p2, JEWELS, `tick-${one}`), 9000), names(p2, win(p2, JEWELS)))
  await press(p2, JEWELS, 'tab-Megalomaniac')
  finds.check('with the tag of the notables too', await p2.wait(() => has(p2, JEWELS, 'group-Physical'), 6000), show(rows(p2, JEWELS, 'group-')))
  await shut(p2, JEWELS)
}, { covers: [] })

const forbidden = part('forbidden-pairs', 90, "Forbidden Flame and Flesh lists the notables of a picked class, each jewel has its tooltip, and a click on one opens our price check with that jewel.", 'The two trade searches for a price of both.', async (p, finds) => {
  await must(p, JEWELS, NAME[JEWELS])
  await press(p, JEWELS, 'tab-Forbidden Flame and Flesh')
  if (!await spot(p, () => win(p, JEWELS), 'source', 9000)) throw new NotReached(`no source there: ${names(p, win(p, JEWELS))}`)
  if (!has(p, JEWELS, 'class')) { await press(p, JEWELS, 'source'); await choose(p, 'Pick a class') }
  await again()
  await press(p, JEWELS, 'class')
  await choose(p, 'Ranger')
  if (!finds.check("Ranger's notables are there", await p.wait(() => rows(p, JEWELS, 'pair-').length > 5, 6000), names(p, win(p, JEWELS)))) return
  const first = rows(p, JEWELS, 'pair-')[0], flame = `Forbidden Flame-${first}`
  const had = count(p, 'Forbidden Flame'), at = await spot(p, () => win(p, JEWELS), flame)
  if (!at) throw new NotReached(`no Flame of ${first}: ${names(p, win(p, JEWELS))}`)
  await to(p, at)
  finds.check("the jewel's tooltip has its name", await p.wait(() => count(p, 'Forbidden Flame') > had, 3000), `${had}, then ${count(p, 'Forbidden Flame')}`)
  await p.keep('jewels-forbidden')
  await p.click(middle(at))
  finds.check('a click on it opens our price check', await checks(p), names(p))
  await sleep(600)
  await p.keep('jewels-forbidden-check')
  await p.tidy()
}, { covers: [] })

const pale = part('pale-sovereign', 60, "Pale Sovereign's affinities come with a tag and are found by typing, and a tick on one is kept.", '', async (p, finds, ctx, s) => {
  await must(p, JEWELS, NAME[JEWELS])
  await press(p, JEWELS, 'tab-Pale Sovereign')
  if (!await spot(p, () => win(p, JEWELS), 'tag-Attack', 9000)) throw new NotReached(`no tags there: ${names(p, win(p, JEWELS))}`)
  await press(p, JEWELS, 'tag-Attack')
  await press(p, JEWELS, 'tag-Physical')
  if (!finds.check('Pale Sovereign has its affinities', await p.wait(() => has(p, JEWELS, 'M-Crushing'), 9000), names(p, win(p, JEWELS)))) return
  await press(p, JEWELS, 'M-Crushing')
  finds.check('a tick on one is kept', await kept(p, s, JEWELS, w => show(w.pale?.picks) === '["Moderate|Crushing"]'), show(keptOf(s, JEWELS)?.pale))
  await write(p, JEWELS, 'find-affinity', 'skulk')
  finds.check('typing finds another', await p.wait(() => has(p, JEWELS, 'M-Skulking') && !has(p, JEWELS, 'M-Boast'), 3000), show(rows(p, JEWELS, 'M-')))
  await shut(p, JEWELS)
}, { covers: [] })

const timeless = part('timeless-seeds', 120, 'Timeless finds a stat by typing, lists the best seeds for it from the highest score down, with the ring of passives beside them. Another jewel lists its own. What was wanted is there after a restart.', "That a seed gives what it says: compared with today's for every jewel in the unit tests.", async (p, finds, ctx, s) => {
  const lists = q => rows(q, JEWELS, 'seed-').filter(n => /^\d+$/.test(n)), stats = w => Object.values(w?.timeless?.wants ?? {}).flat()
  await must(p, JEWELS, NAME[JEWELS])
  await press(p, JEWELS, 'tab-Timeless')
  if (!finds.check('it has the ring of a socket', await spot(p, () => win(p, JEWELS), 'ring', 15000), names(p, win(p, JEWELS)))) return
  const pick = async jewel => { await press(p, JEWELS, 'jewel'); await choose(p, jewel); await again() }
  await pick('Lethal Pride')
  await write(p, JEWELS, 'add-stat', 'double damage')
  finds.check('typing lists the stats with those words', await p.wait(() => has(p, JEWELS, 'options') || p.place(O, 'options'), 3000), names(p))
  const began = Date.now()
  await p.key('Enter')
  if (!finds.check('Enter adds the first, and its seeds come', await p.wait(() => lists(p).length > 5, 9000), names(p, win(p, JEWELS)))) return
  finds.check('within two seconds', Date.now() - began < 2000, `${Date.now() - began} ms`)
  finds.check('the stat is kept', await kept(p, s, JEWELS, w => stats(w).length === 1), show(keptOf(s, JEWELS)?.timeless))
  const best = lists(p)
  await p.key('Escape')
  if (!win(p, JEWELS)) await must(p, JEWELS, NAME[JEWELS])
  const row = await spot(p, () => win(p, JEWELS), `seed-${best[1]}`)
  if (row) await to(p, row)
  await sleep(500)
  await p.keep('jewels-timeless')
  await pick('Brutal Restraint')
  await write(p, JEWELS, 'add-stat', 'dexterity')
  await p.key('Enter')
  finds.check('another jewel has its own', await p.wait(() => lists(p).length > 5 && show(lists(p)) !== show(best), 9000), show(lists(p).slice(0, 6)))
  await p.key('Escape')
  await sleep(1200)
  const p2 = await ctx.again()
  await must(p2, JEWELS, NAME[JEWELS])
  finds.check('after a restart the same seeds are listed', await p2.wait(() => lists(p2).length > 5, 15000), names(p2, win(p2, JEWELS)))
  await shut(p2, JEWELS)
}, { covers: [] })

const eye = part('poe-1-tool-windows', 120, "Watcher's Eye finder: an aura is found by typing, its mods come and go with it, a tick and its lowest roll are kept. With one mod the price check opens. A set is saved and loaded, and all is there after a restart.", "The search it makes: it is compared with today's in the unit tests.", async (p, finds, ctx, s) => {
  const mine = q => rows(q, EYE, 'mod-').filter(n => / affected by Hatred$/.test(n)), picks = w => w?.picks ?? []
  await must(p, EYE, NAME[EYE])
  await press(p, EYE, 'add-open')
  if (!await p.at(O, 'add-list')) throw new NotReached(`no list of auras: ${names(p)}`)
  await p.act('type hatr')
  finds.check('typing leaves the aura with those letters', await p.wait(() => p.place(O, 'add-Hatred') && !p.place(O, 'add-Grace'), 3000), names(p))
  await p.key('Enter')
  if (!finds.check('Enter adds it, with its mods', await p.wait(() => has(p, EYE, 'group-Hatred') && mine(p).length > 2, 4000), names(p, win(p, EYE)))) return
  await p.key('Escape')
  if (!finds.check('Escape shuts the list alone', await p.wait(() => !p.place(O, 'add-list') && win(p, EYE), 2000), names(p))) return
  const one = mine(p).find(n => /increased Cold Damage/.test(n))
  if (!one) throw new NotReached(`no Cold Damage there: ${show(mine(p))}`)
  await press(p, EYE, `mod-${one}`)
  finds.check('a click ticks a mod, which is kept', await kept(p, s, EYE, w => picks(w).length === 1), show(picks(keptOf(s, EYE))))
  // The mouse is on that row since the click, so its tooltip may be up already.
  await to(p, await spot(p, () => win(p, EYE), `line-${one}`))
  finds.check('its line has a tooltip', await p.wait(() => p.places(O, 'words').some(a => /^Watcher's Eye · /.test(a[0])), 3000), names(p))
  await p.keep('watchers-eye')
  await write(p, EYE, `least-${one}-box`, '50')
  await p.key('Enter')
  finds.check('its lowest roll too', await kept(p, s, EYE, w => picks(w)[0]?.min === 50), show(picks(keptOf(s, EYE))))
  await press(p, EYE, 'search')
  finds.check('with it the price check opens', await checks(p), names(p))
  await sleep(600)
  await p.keep('watchers-eye-check')
  await p.tidy()

  await must(p, EYE, NAME[EYE])
  await press(p, EYE, 'saved')
  if (!await p.at(O, 'saved-list')) throw new NotReached(`Saved didn't open: ${names(p)}`)
  await p.act('type mine')
  await sleep(300)
  await choose(p, 'save-set')
  finds.check('a set is saved under its name', await kept(p, s, EYE, w => w.saved?.[0]?.name === 'mine'), show(keptOf(s, EYE)?.saved))
  if (p.place(O, 'saved-list')) await p.key('Escape')
  await press(p, EYE, 'clear-picks')
  finds.check('Clear takes the ticks off', await kept(p, s, EYE, w => picks(w).length === 0), show(picks(keptOf(s, EYE))))
  await again()
  await press(p, EYE, 'saved')
  await choose(p, 'saved-mine')
  finds.check('and the set brings them back', await kept(p, s, EYE, w => picks(w).length === 1 && picks(w)[0].min === 50), show(picks(keptOf(s, EYE))))
  if (p.place(O, 'saved-list')) await p.key('Escape')
  finds.check('its cross shuts it', await shut(p, EYE))
  await sleep(1200)
  const p2 = await ctx.again()
  await must(p2, EYE, NAME[EYE])
  finds.check('after a restart the aura and its mods are there', await p2.wait(() => has(p2, EYE, 'group-Hatred') && has(p2, EYE, 'clear-picks'), 9000), wordsIn(p2, win(p2, EYE) ?? [0, 0, 0, 0]).slice(0, 20).join(' | '))
  await shut(p2, EYE)
}, { covers: ['poe-1-tool-windows'] })

// ---- the starts ----

/** Both as a player has had them a while, with no build: what they list doesn't hang on one. */
const settings = (c, game) => {
  wants(c, JEWELS, { wmTitle: 'Jewel searcher', source: 'none', edits: {}, picks: {}, tab: 'megalo' })
  if (game === 1) wants(c, EYE, { wmTitle: "Watcher's Eye finder", source: 'none', auras: [], offAuras: [], picks: [], saved: [] })
}
const open = start(ctx => ({ run: 'tools', title: `Woke jewels ${ctx.game}`, saved: true, page: false, change: c => settings(c, ctx.game) }))
export default [
  { name: 'jewel-searcher', page: true, start: 60000, open, parts: [searcher] },
  { name: 'jewel-searcher-poe1', page: true, games: [1], start: 60000, open, parts: [forbidden, timeless, eye] },
  { name: 'jewel-searcher-poe2', page: true, games: [2], start: 60000, open, parts: [pale] }
]
