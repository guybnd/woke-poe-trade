// Atlas strategies, drawn by the app itself: the tree and what it saves, the question about unsaved changes, a
// strategy that comes in as a code, what its maps take, and its icon and card in the hideout. PoE 1 alone has it.
// Every place comes from what the app says of itself, every choice from the settings file. All parts are also played
// on a made-up app, fake/atlas.mjs. The points on the game's own tree are in reads.mjs (atlas-tree).
// How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { config, widget, without } from './settings-page.mjs'
import { O, mustWindow, names, openWindow, shutWindow, spot, tapIn, windowOf, wordsIn } from './trades-read.mjs'
import { wants } from './windows.mjs'

const show = v => JSON.stringify(v)
export const ATLAS = 'woke-atlas-strategies', LIB = 'woke-regex-library'
const NAME = 'atlas strategies'
export const SEARCH = { name: 'Map mods', text: '"!ins$|refl|o el"' }

// ---- made-up strategies ----

/** The links of the tree the app comes with: no point goes in a mastery or the start. */
export function treeOf (repo) {
  const { nodes, points } = JSON.parse(fs.readFileSync(path.join(repo, 'renderer/public/spare-tree/data.json'), 'utf8'))
  const from = +nodes.root.out[0], links = new Map()
  const link = (a, b) => links.set(a, (links.get(a) ?? new Set()).add(b))
  const takes = id => nodes[id] && !nodes[id].isMastery && nodes[id].group != null
  for (const [id, n] of Object.entries(nodes)) if (id !== 'root' && takes(id)) for (const o of n.out ?? []) if (takes(o)) { link(+id, +o); link(+o, +id) }
  return { from, links, points: points.totalPoints, typed: id => !!nodes[id].variantEffects?.length }
}
/** The `n` passives nearest to the start, none with a type to pick, in the order a player could take them. */
export function near ({ from, links, typed }, n) {
  const out = [], seen = new Set([from]), next = [from]
  while (next.length && out.length < n) for (const id of links.get(next.shift()) ?? []) if (!seen.has(id) && !typed(id) && out.length < n) { seen.add(id); out.push(id); next.push(id) }
  return out
}
export function linkOf (ids) {
  const b = Buffer.alloc(9 + ids.length * 2)
  b.writeUInt32BE(6); b[6] = ids.length
  ids.forEach((id, i) => b.writeUInt16BE(id, 7 + i * 2))
  return `https://www.pathofexile.com/fullscreen-atlas-skill-tree/${b.toString('base64url')}`
}
/** The passives of a link of the app's, in their order. */
export function idsOf (link) {
  const b = Buffer.from(link?.split('/').pop() ?? '', 'base64url')
  return b.length < 9 ? [] : Array.from({ length: b[6] }, (_, i) => b.readUInt16BE(7 + i * 2))
}
const one = (id, name, more) => ({ id, name, folder: '', treeUrl: '', tags: [], threads: [], scarabs: '', notes: '', regexFolder: `Atlas strategies/${name}`, ...more })
const settings = (c, ctx) => {
  c.woke.hints = without
  const tree = treeOf(ctx.repo)
  wants(c, ATLAS, {
    wmTitle: 'Atlas strategies', selectedId: 1, folders: [],
    strategies: [
      one(1, 'Breach rush', { treeUrl: linkOf(near(tree, 40)), threads: [{ type: 'Breach', count: 5 }, { type: 'Ritual', count: 3 }], scarabs: '4x Orb of Alchemy', device: 'Fortune favours the brave' }),
      one(2, 'White maps', { treeUrl: linkOf(near(tree, 12)) })
    ]
  })
  Object.assign(wants(c, LIB, { wmTitle: 'Regex library' }), { entries: [{ id: 1, ...SEARCH, category: 'Atlas strategies/Breach rush', tags: [] }] })
}
/** As the window copies one to share it. */
export const codeOf = (...all) => `woke-atlas:${Buffer.from(JSON.stringify({ v: 1, strategies: all.map(([name, treeUrl, threads]) => ({ name, treeUrl, threads, tags: [], scarabs: '', notes: '', folder: '', regexes: [] })) })).toString('base64')}`

// ---- where things are, and what is saved ----

const must = p => mustWindow(p, ATLAS, NAME)
const own = s => widget(config(s), ATLAS) ?? {}
const get = (s, id = 1) => own(s).strategies?.find(x => x.id === id)
const draft = (s, id = 1) => own(s).drafts?.[id]
const kept = async (p, f) => !!await p.wait(() => { try { return !!f() } catch { return false } }, 7000, 150)
const map = p => spot(p, ATLAS, 'tree-map', 10000)
const seen = p => names(p)
/** Goes over the tree till it's on a passive of these, right of the mechanics that lie over it. */
async function onPassive (p, ids) {
  const b = await map(p)
  if (!b) throw new NotReached(`no tree: ${seen(p)}`)
  await tapIn(p, ATLAS, 'tree-fit')
  await sleep(500)
  const nodeOf = a => { const m = /^tree-node-(\d+)$/.exec(a[0]); return m && ids.has(+m[1]) ? +m[1] : null }
  const over = () => { for (const a of p.places(O)) if (nodeOf(a)) return nodeOf(a); return null }
  // The app says a passive's place some 50 ms after the mouse met it, when the mouse is on its way to the next spot.
  p.mark()
  const met = () => { for (const l of p.since()) { const m = /^ {2}app: overlay where (\{.*\})$/.exec(l), a = m && JSON.parse(m[1]).areas.find(nodeOf); if (a) return a[1] } return null }
  const free = [b[0] + b[2] * 0.4, b[1] + b[3] * 0.12, b[2] * 0.58, b[3] * 0.84]
  // First far apart, then in between.
  for (const [n, from] of [[12, 0], [12, 0.5], [30, 0.25]]) {
    for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
      const at = [free[0] + free[2] * (x + from) / n, free[1] + free[3] * (y + from) / n].map(Math.round)
      await p.act(`move ${at.join(' ')}`)
      await sleep(25)
      const box = met()
      if (!box) { p.mark(); continue }
      const back = middle(box).map(Math.round)
      await p.act(`move ${back.join(' ')}`)
      await sleep(200)
      // What was said on the way back is no news at the next spot.
      p.mark()
      const id = over()
      if (id) return { id, at: back }
    }
  }
  throw new NotReached(`the mouse met none of the ${ids.size} passives`)
}
/** One taken out of the plan by a click on it: a late one, so that not all of it goes along. */
async function refund (p, s) {
  const was = idsOf(draft(s) || get(s).treeUrl), node = await onPassive(p, new Set(was.slice(was.length / 2)))
  await p.click(node.at)
  return { ...node, was }
}
const question = p => p.at(O, 'unsaved-question', 3000)
const answer = async (p, name) => { await p.tap(O, name); await sleep(300); return p.gone(O, 'unsaved-question') }

// ---- the parts ----

const mine = (id, seconds, shows, not, run) => part(id, seconds, shows, not, run, { covers: [] })

const tree = mine('atlas-window', 180, "The window opens on the strategy picked before, with its tree. A click refunds a passive, Ctrl + Z and Ctrl + Y take it back and do it again, Save saves it, and it's there after a restart.", "That every passive is in its place: the tests hold that against today's app, and the picture is for a person.", async (p, finds, ctx, s) => {
  if (!finds.check('it opens', await openWindow(p, ATLAS, NAME), seen(p))) return
  const at = await map(p)
  if (!finds.check('with the tree of the one picked before', at && await p.wait(() => wordsIn(p, p.place(O, 'loadout')).includes('Breach rush'), 4000), seen(p))) return
  await p.act('move 5 5'); await sleep(2500)
  const lit = (await p.shot('tree')).share(at, (r, g, b) => r + g + b > 200).share
  finds.check('something is drawn', lit > 0.01, `${lit} of the tree is light`)
  await p.keep('window')

  const { id, was } = await refund(p, s)
  const less = () => { const now = idsOf(draft(s)); return now.length > 0 && now.length < was.length && !now.includes(id) }
  if (!finds.check('a click on a taken passive refunds it', await kept(p, less), show(idsOf(draft(s))))) return
  finds.check('it says that it is unsaved', await spot(p, ATLAS, 'unsaved'), seen(p))
  finds.check('the saved tree is as it was', show(idsOf(get(s).treeUrl)) === show(was), show(get(s)))
  const cut = draft(s)
  await p.key('Ctrl+Z')
  finds.check('Ctrl + Z has it back', await kept(p, () => !draft(s)), show(idsOf(draft(s))))
  finds.check('and nothing is unsaved', await p.gone(O, 'unsaved'), seen(p))
  await p.key('Ctrl+Y')
  finds.check('Ctrl + Y does it again', await kept(p, () => draft(s) === cut), show(idsOf(draft(s))))
  await p.act('move 5 5'); await sleep(300)
  await p.keep('unsaved')
  await tapIn(p, ATLAS, 'tree-save')
  finds.check('Save saves it', await kept(p, () => get(s).treeUrl === cut && !draft(s)), show(get(s)))
  finds.check('and its note goes', await p.gone(O, 'unsaved'), seen(p))
  await shutWindow(p, ATLAS)

  const q = await ctx.again()
  await must(q)
  finds.check('after a restart it opens on the same one', await map(q) && await q.wait(() => wordsIn(q, q.place(O, 'loadout')).includes('Breach rush'), 4000), seen(q))
  finds.check('and the change is still saved', get(s).treeUrl === cut, show(get(s)))
  await shutWindow(q, ATLAS)
  await q.overlay(false)
})

const ask = mine('atlas-unsaved', 180, "With a change that isn't saved, the window's cross and its icon in the toolbar ask first. Keep editing leaves all as it is, Close without saving keeps the change for the next time, and the tree's own cross can save it. Going back to the game never asks.", '', async (p, finds, ctx, s) => {
  await must(p)
  const { was } = await refund(p, s)
  if (!await kept(p, () => draft(s))) throw new NotReached(`no change was made: ${seen(p)}`)
  const change = draft(s), icon = `tool-${own(s).wmId}`
  await p.overlay(false)
  finds.check('Escape to the game asks nothing', await p.front(), seen(p))
  await p.overlay(true)
  finds.check('and the window is back with the change', await spot(p, ATLAS, 'unsaved', 6000) && !p.place(O, 'unsaved-question'), seen(p))

  await tapIn(p, ATLAS, 'close')
  if (!finds.check('its cross asks', await question(p), seen(p))) return
  await p.act('move 5 5'); await sleep(300)
  await p.keep('question')
  finds.check('Keep editing shuts the question alone', await answer(p, 'ask-keep') && windowOf(p, ATLAS) && draft(s) === change, seen(p))
  if (p.place(O, icon)) {
    await p.tap(O, icon)
    finds.check('its icon in the toolbar asks too', await question(p), seen(p))
    if (p.place(O, 'unsaved-question')) await answer(p, 'ask-keep')
  } else finds.unproven(`the toolbar has no icon of it: ${seen(p)}`)
  finds.check('and the window stays', windowOf(p, ATLAS), seen(p))
  await tapIn(p, ATLAS, 'close')
  await question(p)
  finds.check('Close without saving shuts it', await answer(p, 'ask-drop') && await p.gone(O, ATLAS), seen(p))
  finds.check('nothing was saved, and the change is kept', get(s).treeUrl === linkOf(was) && draft(s) === change, show(get(s)))
  await must(p)
  finds.check('opened again it has the change', await spot(p, ATLAS, 'unsaved', 8000), seen(p))

  // Answered "without saving", it is only asked about again once it changes.
  await map(p); await sleep(300)
  await refund(p, s)
  if (!await kept(p, () => draft(s) !== change)) throw new NotReached(`no second change was made: ${seen(p)}`)
  const more = draft(s)
  await tapIn(p, ATLAS, 'tree-close')
  finds.check("the tree's cross asks", await question(p), seen(p))
  finds.check('Save and hide saves it', await answer(p, 'ask-save') && await kept(p, () => get(s).treeUrl === more && !draft(s)), show(get(s)))
  finds.check('and only the tree goes', await p.gone(O, 'tree-map') && windowOf(p, ATLAS), seen(p))
  await tapIn(p, ATLAS, 'tree-toggle')
  finds.check('it comes back', await map(p), seen(p))
  await shutWindow(p, ATLAS)
  await p.overlay(false)
})

const comes = mine('atlas-import', 120, "A strategy's code from the clipboard comes in with its name, tree and Threads and is picked. A link that can't be read says so and adds nothing. Its bin takes it out and Undo brings it back.", "Pictures of a tree and other planners' sites: the tests read those.", async (p, finds, ctx, s) => {
  await must(p)
  const link = linkOf(near(treeOf(ctx.repo), 20)), n = () => own(s).strategies.length, had = n()
  const paste = async text => {
    if (await p.act(`clip ${text}`) !== 'true') throw new NotReached('the clipboard is in use')
    await tapIn(p, ATLAS, 'import-text'); await p.key('Ctrl+A'); await p.key('Ctrl+V'); await sleep(400)
    await tapIn(p, ATLAS, 'import-go')
  }
  await tapIn(p, ATLAS, 'import')
  if (!finds.check('its box opens', await spot(p, ATLAS, 'import-box'), seen(p))) return
  await paste('https://www.pathofexile.com/fullscreen-atlas-skill-tree/AAAA')
  finds.check("a link that can't be read says so", await spot(p, ATLAS, 'import-bad', 6000), seen(p))
  finds.check('and adds nothing', n() === had, show(own(s).strategies.map(x => x.name)))
  await p.act('move 5 5'); await sleep(300)
  await p.keep('bad-link')
  await paste(codeOf(['Woke came in', link, [{ type: 'Abyss', count: 8 }]]))
  const came = () => own(s).strategies.find(x => x.name === 'Woke came in')
  if (!finds.check('a code comes in', await kept(p, came), show(own(s).strategies.map(x => x.name)))) return
  finds.check('with its tree and Threads', show(idsOf(came().treeUrl)) === show(idsOf(link)) && came().threads?.[0]?.type === 'Abyss' && came().threads[0].count === 8, show(came()))
  finds.check('it is picked', await kept(p, () => own(s).selectedId === came().id) && await p.wait(() => wordsIn(p, p.place(O, 'loadout')).includes('Woke came in'), 4000), seen(p))
  finds.check('and the box shut', await p.gone(O, 'import-box'), seen(p))
  await p.act('move 5 5'); await sleep(1200)
  await p.keep('came-in')

  const { id } = came(), row = () => { const w = windowOf(p, ATLAS); return w && p.inside(O, w, `saved-${id}`) }
  if (!await p.wait(row, 4000)) throw new NotReached(`no row of it: ${seen(p)}`)
  await p.act(`move ${middle(row()).map(Math.round).join(' ')}`)
  const bin = await p.wait(() => row() && p.inside(O, row(), 'remove'), 3000)
  if (!bin) throw new NotReached(`no bin in its row: ${seen(p)}`)
  await p.click(middle(bin))
  finds.check('its bin takes it out', await kept(p, () => !came()) && await p.wait(() => !row(), 3000), seen(p))
  await p.tap(O, 'note-undo')
  finds.check('Undo brings it back', await kept(p, () => came()?.id === id) && await p.wait(row, 3000), seen(p))
  // Undo picks it again. The parts after this one, on the same start, go by the first.
  await tapIn(p, ATLAS, 'saved-1')
  if (!await kept(p, () => own(s).selectedId === 1)) throw new NotReached(`the first strategy can't be picked again: ${seen(p)}`)
  await shutWindow(p, ATLAS)
  await p.overlay(false)
})

const loadout = mine('atlas-loadout', 120, "What a strategy's maps take: another type of Thread, one more, one less, one taken out and one added are each saved. A click on another strategy in the list shows that one's.", "Prices: the tests hold them against today's app.", async (p, finds, ctx, s) => {
  await must(p)
  await tapIn(p, ATLAS, 'saved-1')
  if (!await p.wait(() => p.place(O, 'slot-1') && p.place(O, 'loadout'), 5000)) throw new NotReached(`no Threads: ${seen(p)}`)
  const threads = () => get(s).threads, inSlot = async (i, name) => {
    const b = await p.wait(() => { const at = p.place(O, `slot-${i}`); return at && p.inside(O, at, name) }, 3000)
    if (!b) throw new NotReached(`no ${name} in Thread ${i + 1}: ${seen(p)}`)
    await p.click(middle(b)); await sleep(300)
  }
  const sum = () => threads().reduce((n, t) => n + t.count, 0), had = structuredClone(threads()), all = sum()
  await inSlot(0, 'fewer')
  finds.check('one less is saved', await kept(p, () => sum() === all - 1), show(threads()))
  await inSlot(0, 'more')
  finds.check('one more is saved', await kept(p, () => sum() === all), show(threads()))
  await inSlot(0, 'type')
  if (!finds.check('its picture opens the types', await p.at(O, 'pick-type-7'), seen(p))) return
  await p.act('move 5 5'); await sleep(300)
  await p.keep('types')
  await p.tap(O, 'pick-type-7')
  const changed = () => threads().filter(t => !had.some(h => h.type === t.type))
  finds.check('another type is saved, with as many', await kept(p, () => changed().length === 1 && sum() === all), show(threads()))
  await inSlot(1, 'drop')
  finds.check('one taken out is saved', await kept(p, () => threads().length === 1), show(threads()))
  await tapIn(p, ATLAS, 'add-thread')
  finds.check('one added is saved', await kept(p, () => threads().length === 2), show(threads()))
  finds.check('nothing else of it changed', get(s).scarabs === '4x Orb of Alchemy' && get(s).name === 'Breach rush' && get(s).treeUrl, show(get(s)))
  await tapIn(p, ATLAS, 'saved-2')
  finds.check('a click on another shows that one', await kept(p, () => own(s).selectedId === 2) && await p.wait(() => wordsIn(p, p.place(O, 'loadout')).includes('White maps'), 4000), seen(p))
  finds.check('which has no Threads', !p.place(O, 'slot-0'), seen(p))
  await tapIn(p, ATLAS, 'saved-1')
  finds.check('and back', await p.wait(() => p.place(O, 'slot-1'), 4000), seen(p))
  await shutWindow(p, ATLAS)
  await p.overlay(false)
})

let seeds = 88000
const icon = mine('atlas-icon', 120, "In a hideout the picked strategy has its icon. Its card has the Threads, the currency and the device; its search is copied from there, or typed into the game's box from the icon's menu. A click opens the window, and in a map the icon goes.", '', async (p, finds, ctx, s) => {
  const dock = name => p.place('dock', name), there = () => [...new Set([...p.places('dock'), ...p.places(O)].map(a => a[0]))].join(', ') || 'nothing'
  const enter = (id, name, level) => ctx.logged(s.kept, ctx.game, [`Generating level ${level} area "${id}" with seed ${++seeds}`, `: You have entered ${name}.`])
  await p.overlay(false)
  enter('HideoutLuxurious', 'Luxurious Hideout', 60)
  if (!finds.check('its icon is there', await p.at('dock', 'icon atlas', 10000), there())) return
  await sleep(700)
  const over = () => p.act(`move ${middle(dock('icon atlas')).map(Math.round).join(' ')}`)
  await p.got()
  await over()
  if (!finds.check('its card opens under the mouse', await p.at('dock', 'card atlas', 3000), there())) return
  await sleep(400)
  // What stands in a card or a menu is told with the overlay's places.
  const has = name => p.inside(O, dock('card atlas'), name)
  finds.check('with its Threads, currency and device', has('thread-0') && has('cost-0') && has('device'), there())
  await p.keep('card')
  await p.act('clip nothing yet')
  if (has('copy-0')) await p.click(middle(has('copy-0')))
  let clip = ''
  finds.check('its search is copied', await p.wait(async () => (clip = await p.act('clip')) === SEARCH.text, 3000), clip)
  const got = await p.got()
  finds.check('the game stays in front and gets nothing', await p.front() && !got, got)
  await p.act('move 5 5')
  finds.check('the card shuts after', await p.gone('dock', 'card atlas'), there())
  await p.act(`right ${middle(dock('icon atlas')).map(Math.round).join(' ')}`)
  const menu = await p.at('dock', 'menu atlas', 3000), line = menu && await p.wait(() => p.inside(O, p.place('dock', 'menu atlas'), 'own-0'), 3000)
  if (finds.check('its menu has the search', line, there())) {
    await p.got()
    await p.click(middle(line))
    await sleep(1500)
    const typed = await p.got()
    finds.check("it's typed into the game's box, once", typed.split(`paste[${SEARCH.text}]`).length === 2, typed || 'nothing')
  }
  await p.act('move 5 5'); await sleep(600)
  await p.act(`click ${middle(dock('icon atlas')).map(Math.round).join(' ')}`)
  finds.check('a click on it opens the window', await spot(p, ATLAS, 'close', 10000), seen(p))
  if (windowOf(p, ATLAS)) await shutWindow(p, ATLAS)
  await p.overlay(false)
  enter('MapWorldsStrand', 'Strand', 83)
  finds.check('in a map it goes', await p.gone('dock', 'icon atlas', 8000), there())
})

export default [{
  name: 'atlas', page: true, games: [1], start: 60000, parts: [icon, loadout, comes, tree, ask],
  open: start(ctx => ({ run: 'tools', title: `Woke atlas ${ctx.game}`, saved: true, page: false, change: c => settings(c, ctx) }))
}]
