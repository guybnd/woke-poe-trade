// PoB builds, drawn by the app itself: its window over a made-up Path of Building folder, the build's passive tree, and
// the icon and card of the build in use. Every place comes from what the app says of itself. All parts are also played
// on a made-up app, fake/builds.mjs. A build drawn on the game's own tree is in reads.mjs (build-on-the-tree).
// How to write one: ../WRITING-PARTS.md.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { cross } from '../png.mjs'
import { sleep } from '../session.mjs'
import { config, widget, without } from './settings-page.mjs'
import { wants } from './windows.mjs'

const show = v => JSON.stringify(v)
export const POB = 'woke-pob-builds'
/** `name`: the one that is opened; `other`: another of the same folder. */
export const BUILDS = {
  1: { from: 'pob', docs: 'Path of Building', name: 'Showcase', other: 'Loadouts' },
  2: { from: 'pob-poe2', docs: 'Path of Building (PoE2)', name: 'Hollow Form Monk', other: 'Forge Hammer Titan' }
}
const NOTE = 'buy boots with speed'
const folder = (user, game) => path.join(user, 'Documents', BUILDS[game].docs, 'Builds')
// Out from the Witch's start: Showcase's own file has no passives, and an empty tree shows nothing to look for.
const PASSIVES = '57226,57264,21678,59650,33296,37569,32210,9650,19374,1957,36774,36542,8948,25222,6949,739,17579,4397,27659,27929,38176,40637,55643,18866,21934,7938,11420,31875,127,37671,51517,2292,7503,11659,32024,38900,11551,15452,29171,49651,1031,14021,33779,34157'
const put = (user, game, repo) => {
  const to = folder(user, game)
  fs.mkdirSync(to, { recursive: true })
  fs.cpSync(path.join(repo, 'testing/fixtures', BUILDS[game].from), to, { recursive: true })
  if (game !== 1) return
  const file = path.join(to, `${BUILDS[1].name}.xml`)
  fs.writeFileSync(file, fs.readFileSync(file, 'utf8').replace('<Spec title="Endgame">', `<Spec title="Endgame" nodes="${PASSIVES}">`))
}

// ---- where things are ----

const names = p => [...new Set([...p.places('dock'), ...p.places('overlay')].map(a => a[0]))].slice(0, 60).join(', ') || 'nothing'
const meet = (a, b) => { const c = cross(a, b); return c[2] > 0 && c[3] > 0 }
const within = (p, box, name, kind = 'areas') => (box ? p.places('overlay', kind).filter(a => (name instanceof RegExp ? name.test(a[0]) : a[0] === name) && meet(a[1], box)) : [])
const win = p => p.place('overlay', POB)
/** The list alone: the build beside it says its name too. */
const list = p => p.place('overlay', 'list')
const said = p => within(p, list(p), /./, 'words').map(a => a[0])
export const listed = (p, words) => said(p).some(w => w === words)
const detail = (p, words) => within(p, p.place('overlay', 'detail'), words, 'words').length > 0
const at = b => middle(b).map(Math.round).join(' ')
/** A click on something of the window. */
async function press (p, name, kind = 'areas', box = () => win(p)) {
  const b = await p.wait(() => within(p, box(), name, kind)[0]?.[1], 4000)
  if (!b) throw new NotReached(`no ${name} in it: ${names(p)}`)
  await p.click(middle(b))
  await sleep(300)
}
/** The window, opened as a player does. */
export async function open (p) {
  await p.overlay(true)
  // One that was left open comes a moment after the overlay.
  if (!await p.wait(() => win(p), 700)) {
    await p.allTools()
    await p.act('type pob builds')
    await sleep(350)
    await p.key('Enter')
  }
  const up = await p.at('overlay', POB, 8000)
  await sleep(700)
  return up && win(p)
}
async function must (p) { if (!await open(p)) throw new NotReached(`PoB builds didn't open: ${names(p)}`) }
async function shut (p) { if (win(p)) await press(p, 'close'); return p.gone('overlay', POB) }
async function pick (p, name) {
  if (!detail(p, name)) await press(p, name, 'words', () => list(p))
  if (!await p.wait(() => detail(p, name), 6000)) throw new NotReached(`${name} didn't open: ${names(p)}`)
}

// ---- what it keeps ----

const own = (s, game) => { const w = widget(config(s), POB); return (w?.fieldsGame ?? 'poe1') === `poe${game}` ? w : w?.byGame?.[`poe${game}`] ?? {} }
const kept = (p, f) => p.wait(() => { try { return !!f() } catch { return false } }, 7000, 150)
const mine = (id, seconds, shows, not, run, more = {}) => part(id, seconds, shows, not, (p, finds, ctx, s) => run(p, finds, ctx.game, s, ctx), { covers: [], ...more })

const parts = [
  mine('path-of-building-files', 120, "The builds of the game's own Path of Building folder are listed. One that is open is read again when Path of Building saves it, and a new file and a new folder show.", 'Path of Building itself: opening a build in it is by hand.', async (p, finds, game, s, ctx) => {
    const { name, from } = BUILDS[game], to = folder(s.user ?? path.join(s.kept, 'user'), game), file = path.join(to, `${name}.xml`)
    if (!fs.existsSync(file)) throw new NotReached(`no build at ${file}`)
    if (!finds.check('it opens', await open(p), names(p))) return
    const all = fs.readdirSync(path.join(ctx.repo, 'testing/fixtures', from)).filter(f => f.endsWith('.xml')).map(f => f.slice(0, -4))
    finds.check('all of them are listed', await p.wait(() => all.every(n => listed(p, n)), 6000), `${show(all)}; there ${show(said(p))}`)
    const was = fs.readFileSync(file, 'utf8'), level = /<Build[^>]*\blevel="(\d+)"/.exec(was)?.[1]
    if (!level) throw new NotReached(`${name} has no level in its file`)
    const lines = n => said(p).filter(w => new RegExp(`\\blvl ${n}$`).test(w)).length, had = lines(37)
    finds.check('the list has its level', lines(level) > 0, show(said(p)))
    await press(p, name, 'words', () => list(p))
    if (!finds.check('the one that was clicked shows', await p.wait(() => detail(p, name), 6000), names(p))) return
    await p.act('move 5 5'); await sleep(300)
    await p.keep('build')
    // As Path of Building writes it, while the player is away in it: the whole file anew.
    await p.overlay(false)
    fs.writeFileSync(file, was.replace(/(<Build[^>]*\blevel=")\d+"/, '$137"'))
    fs.mkdirSync(path.join(to, 'Woke folder'))
    fs.writeFileSync(path.join(to, 'Woke folder', 'Woke new build.xml'), was)
    await sleep(500)
    await p.overlay(true)
    finds.check('saved outside with another level, that one shows', await p.wait(() => lines(37) === had + 1, 8000), show(said(p)))
    finds.check('and it is still open', detail(p, name), names(p))
    if (!finds.check('a new folder shows', await p.wait(() => listed(p, 'Woke folder'), 5000), show(said(p)))) return
    if (!listed(p, 'Woke new build')) await press(p, 'Woke folder', 'words', () => list(p))
    finds.check('with the new build in it', await p.wait(() => listed(p, 'Woke new build'), 5000), show(said(p)))
    await shut(p)
    await p.overlay(false)
  }, { covers: ['path-of-building-files'] }),
  mine('builds-window', 150, "A build's tabs open, a note of your own is saved, and both it and the build in use are there after a restart.", "That gear, gems and levels are right: the tests hold them against today's app.", async (p, finds, game, s, ctx) => {
    const { name } = BUILDS[game]
    await must(p)
    await pick(p, name)
    await press(p, 'use-build')
    finds.check('Use this build is saved', await kept(p, () => own(s, game).activeBuild === `${name}.xml`), show(own(s, game).activeBuild))
    finds.check('and marked in the list', await p.wait(() => within(p, list(p), 'used').length === 1, 3000), names(p))
    for (const [tab, has] of [['Leveling', 'your-level'], ['Gear', 'gear'], ['Filter', 'rules'], ['Trades', 'trades'], ['Notes', 'my-notes']]) {
      await press(p, `tab-${tab}`)
      finds.check(`${tab} has its contents`, await p.wait(() => within(p, win(p), has).length, 5000), names(p))
      await p.act('move 5 5'); await sleep(300)
      await p.keep(tab.toLowerCase())
    }
    await press(p, 'my-notes')
    await p.act(`type ${NOTE}`)
    finds.check('your note is saved', await kept(p, () => own(s, game).myNotes[`${name}.xml`].includes(NOTE)), show(own(s, game).myNotes))
    await shut(p)

    const q = await ctx.again()
    await must(q)
    finds.check('after a restart it opens on the build in use', await q.wait(() => detail(q, name), 8000), names(q))
    finds.check('and the note is still saved', own(s, game).myNotes?.[`${name}.xml`]?.includes(NOTE), show(own(s, game).myNotes))
    await shut(q)
    await q.overlay(false)
  }),
  mine('builds-tree', 120, 'The passive tree opens beside the build, the wheel brings it closer, Totals lists what it gives, and its cross shuts only the tree.', 'That every passive is in its place: the tests do, and the picture is for a person.', async (p, finds, game) => {
    await must(p)
    await pick(p, BUILDS[game].name)
    await press(p, 'open-tree')
    const map = () => within(p, win(p), 'tree-map')[0]?.[1]
    if (!finds.check('it opens', await p.wait(map, 8000), names(p))) return
    await p.act('move 5 5'); await sleep(2500)
    const far = await p.shot('far')
    finds.check('something is drawn', far.share(map(), (r, g, b) => r + g + b > 200).share > 0.01, 'the map is dark')
    await p.keep('tree')
    await p.act(`move ${at(map())}`)
    await p.act('wheel 360')
    await sleep(1200)
    const near = await p.shot('near')
    finds.check('the wheel brings it closer', near.changed(far, map()).share > 0.05, show(near.changed(far, map()).share))
    await p.keep('closer')
    await press(p, 'totals')
    finds.check('Totals lists what it gives', await p.wait(() => within(p, win(p), /^total-\d+$/).length > 3, 4000), names(p))
    await press(p, 'tree-close')
    finds.check('its cross shuts the tree alone', await p.wait(() => !map(), 3000) && win(p) && detail(p, BUILDS[game].name), names(p))
    await shut(p)
    await p.overlay(false)
  }),
  mine('builds-icon', 150, "While you play, the build in use has its icon; the card under the mouse says who it's for and its links, and the game keeps the keyboard. PoE 1: Draw on the game's tree says to open the tree when it isn't. A click on the icon opens the window.", 'The marks themselves: those are in build-on-the-tree.', async (p, finds, game, s) => {
    const icon = () => p.place('dock', 'icon pob-builds'), card = () => p.place('dock', 'card pob-builds'), { other } = BUILDS[game]
    await must(p)
    await pick(p, other)
    await press(p, 'use-build')
    if (!await kept(p, () => own(s, game).activeBuild === `${other}.xml`)) throw new NotReached(`${other} isn't in use: ${show(own(s, game).activeBuild)}`)
    await shut(p)
    await p.overlay(false)
    if (!finds.check('its icon is there', await p.wait(icon, 8000), names(p))) return
    await p.got()
    await p.act(`move ${at(icon())}`)
    if (!finds.check('its card opens under the mouse', await p.wait(card, 3000), names(p))) return
    await sleep(400)
    finds.check('it says who it is for', within(p, card(), 'who').length, names(p))
    finds.check('with its links', within(p, card(), /^link-\d+$/).length > 1, names(p))
    finds.check(game === 1 ? 'it can be drawn on the tree' : "PoE 2's isn't drawn on the tree", within(p, card(), 'draw').length === (game === 1 ? 1 : 0), names(p))
    const got = await p.got()
    finds.check('the game stays in front and gets nothing', await p.front() && !got, got)
    await p.keep('card')
    if (game === 1) {
      p.mark()
      await press(p, 'draw', 'areas', card)
      finds.check('with no tree open it says to open it', await p.wait(() => p.said('Open the passive tree first'), 8000), names(p))
      finds.check('and the card went, so it is out of the picture', !card(), names(p))
    }
    await p.act('move 5 5')
    finds.check('the card shuts after', await p.wait(() => !card(), 3000), names(p))
    await p.act(`click ${at(icon())}`)
    finds.check('a click on the icon opens the window', await p.wait(() => win(p), 10000), names(p))
    finds.check('on the build in use', await p.wait(() => detail(p, other), 6000), names(p))
    await shut(p)
    await p.overlay(false)
  })
]

export default [{
  name: 'builds', page: true, start: 60000, parts,
  open: start(ctx => ({
    run: 'tools', title: `Woke builds ${ctx.game}`, saved: true, page: false, before: kept => put(path.join(kept, 'user'), ctx.game, ctx.repo),
    change: c => { c.woke.hints = without; wants(c, POB, { wmTitle: 'PoB builds' }); wants(c, 'woke-trade-searches') }
  }))
}]
