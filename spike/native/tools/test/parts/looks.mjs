// The on-screen reads as a player lives with them: a picture that changes under a
// scan, tooltips on the marks, an unidentified unique told by its art, and the map's
// mods read off the game's own list. Over pictures the game "shows" (`scene`).
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { part, player } from '../player.mjs'
import { sleep } from '../session.mjs'
import { TOOLS, put } from '../../reads/scenes.mjs'
import { drawn, heard, picture, saved, time, truth } from './over.mjs'

const show = v => JSON.stringify(v)
const ESSENCES = 'Ctrl+Alt+W', ONCE = 'Ctrl+Alt+E', WATCH = 'Ctrl+Alt+Q', CHECK = 'Ctrl+D'
const SESSIONS = 'woke-session-analytics'

/** A session in which no site is ever asked, with `more` changes to its settings. */
export async function played (ctx, o = {}) {
  const web = ctx.folder(`${ctx.name}-web`), gone = () => fs.rmSync(web, { recursive: true, force: true, maxRetries: 5, retryDelay: 300 })
  const change = c => {
    put(c, TOOLS[`poe${ctx.game}`])
    if (ctx.game === 1) c.widgets.find(w => w.wmType === 'woke-essence-scan').hotkey = 'Ctrl + Alt + W'
    // It opens with a scan, over the game's own panel: out of the way of the runes under the mouse.
    else c.widgets.find(w => w.wmType === 'woke-runeshape-scan').anchor = { pos: 'br', x: 95, y: 90 }
    o.change?.(c)
  }
  try {
    const s = await player(ctx, { run: 'reads', title: `Woke looks ${ctx.game}`, saved: true, flags: o.flags, page: o.page, change, env: { READS: 'a picture is the game', WOKE_FADE: '0', ...saved(ctx, web) } })
    s.web = web
    const after = s.after
    s.after = () => { gone(); after() }
    return s
  } catch (e) { gone(); throw e }
}
/** A picture as the game, and the mouse on it. */
async function scene (p, what, mouse) {
  const told = await p.act(`scene ${what}`)
  if (told.startsWith('none')) throw new NotReached(`the picture can't be the game: ${told.slice(6)}`)
  await p.act(`move ${mouse.map(Math.round).join(' ')}`)
  return told.split(' ').map(Number)
}
const now = s => (Date.now() - s.from) / 1000
/** What the marks said from a line of the log on. */
const since = (s, from, kind) => s.log.slice(from).map(heard).filter(h => h && (!kind || h.kind === kind))
const wait = (p, s, from, kind, ok, ms) => p.wait(() => since(s, from, kind).find(h => ok(h.is)), ms, 20)
/** Where the marks are, without the shadow they are told with: 30 around and 40 below. The card comes before the pins. */
function boxes (s, ctx) {
  const l = s.log.findLast(l => l.includes('app: marks where ')), z = ctx.screen.dpi / 96
  return l ? JSON.parse(l.slice(l.indexOf('['))).map(([x, y, w, h]) => [x + 30 * z, y + 30 * z, w - 60 * z, h - 70 * z]) : []
}
/** The mouse on a point until a tooltip comes: its words, or null. */
async function tip (p, s, at) {
  const from = s.log.length
  await p.act(`move ${Math.round(at[0]) - 3} ${Math.round(at[1])}`)
  await p.act(`move ${at.map(Math.round).join(' ')}`)
  return (await wait(p, s, from, 'tooltip', () => true, 1100))?.is ?? null
}
const names = say => (say.essence?.card?.rows ?? []).map(r => r[0]).sort()
const cursor = (ctx, name) => { const { x, y } = truth(ctx, name).cursor; return [x, y] }

const TWO = {
  1: ctx => ['essence-real-17', 'essence-real-20'].map(n => ({ png: n, mouse: cursor(ctx, n), is: say => show(names(say)) === show([...truth(ctx, n).essences].sort()) })),
  2: () => [
    { png: 'runeshape-rumours', mouse: [1300, 800], is: say => say.expedition?.rumours?.filter(Boolean).length > 1 },
    { png: 'runeshape-map-tooltip', mouse: [1010, 250], is: say => say.expedition?.map === 'Sloughed Gully' }
  ]
}

const parts = [
  part('quick-rescans', 60, 'While a scan watches, another picture has its own marks within about a second, and one that stays the same is not read again.', 'The game is a still picture that is swapped, not a game that moves.', async (p, finds, ctx, s) => {
    const [a, b] = TWO[ctx.game](ctx), key = ctx.game === 1 ? ESSENCES : WATCH
    await scene(p, picture(ctx, a.png), a.mouse)
    await sleep(700)
    let from = s.log.length, at = now(s)
    await p.key(key)
    const up = await wait(p, s, from, 'say', a.is, 8000)
    if (!finds.check('the first picture has its marks', up, show(since(s, from).slice(-3)))) return
    time(ctx, ctx.game, 'watching, from the key', [Math.round((up.at - at) * 1000)])
    await sleep(800)
    const swap = async to => {
      from = s.log.length
      await scene(p, picture(ctx, to.png), to.mouse)
      at = now(s)
      const got = await wait(p, s, from, 'say', to.is, 6000), ms = got && Math.round((got.at - at) * 1000)
      return { got, ms }
    }
    for (const [to, what] of [[b, 'the second picture has its own marks within about a second'], [a, 'and the first again']]) {
      const { got, ms } = await swap(to)
      finds.check(what, got && ms <= 1300, got ? `${ms} ms after the mouse was there` : show(since(s, from).slice(-3)))
      if (got) time(ctx, ctx.game, `watching, ${to.png} in place of the other`, [undefined, ms])
      await sleep(800)
    }
    // The same picture once more is only drawn again.
    from = s.log.length
    await p.act(`scene ${picture(ctx, a.png)}`)
    await sleep(3500)
    const again = since(s, from, 'read')
    finds.check('the same picture is not read again', !again.length, `${again.length} reads in 3.5 s`)
    finds.check('its marks stayed', !since(s, from, 'say').length, show(since(s, from, 'say').map(h => h.is)))
    from = s.log.length
    await p.key(key)
    finds.check('the key ends it', await wait(p, s, from, 'say', is => !drawn(is), 4000))
  }),
  part('scan-tooltips', 75, "With the overlay open a mark's tooltip comes under the mouse. While you play, a right-click on a rune takes it along (PoE 2), and the game still has every click.", 'What a tooltip looks like: tooltip-... in files/.', async (p, finds, ctx, s) => {
    const z = ctx.screen.dpi / 96
    let from = s.log.length
    if (ctx.game === 1) {
      const [a] = TWO[1](ctx)
      await scene(p, picture(ctx, a.png), a.mouse)
      await sleep(700)
      await p.key(ONCE)
      // They stay for 10 seconds.
      if (!await wait(p, s, from, 'say', is => is.essence?.pins?.length, 5000)) throw new NotReached('no pin to look at')
      await p.act(`click ${a.mouse[0]} ${Math.min(ctx.screen.h, 1440) - 200}`)
      finds.check('the game has a click while the marks are up', (await p.got()).split(' ').includes('click'))
      if (!await p.overlay(true)) throw new NotReached("the overlay didn't open")
      const box = boxes(s, ctx)[0]
      if (!box) throw new NotReached("the app doesn't say where the pin is")
      const said = await tip(p, s, [box[0] + 30 * z, box[1] + box[3] / 2])
      await p.keep('tooltip-pin')
      finds.check('a pin says why it is worth opening or corrupting', /^(Open it|Worth corrupting)/.test(said ?? ''), `${show(said)} at ${show(box)}`)
      await p.overlay(false)
      // The card's names have the item's own tooltip. The card follows the label under the mouse.
      await sleep(500)
      await p.act(`move ${a.mouse.join(' ')}`)
      from = s.log.length
      await p.key(ESSENCES)
      if (!await wait(p, s, from, 'say', a.is, 6000)) return finds.check('the card shows', false)
      await p.overlay(true)
      await sleep(400)
      const card = boxes(s, ctx)[0], had = []
      for (let y = 34 * z; card && y < Math.min(card[3], 110 * z) && !had.some(h => /Essence of/.test(h)); y += 15 * z) had.push(await tip(p, s, [card[0] + 40 * z, card[1] + y]) ?? '')
      await p.keep('tooltip-card')
      finds.check('the card stays up with the overlay open', drawn(since(s, 0, 'say').at(-1)?.is))
      finds.check("an essence on the card has its item's tooltip", had.some(h => /Essence of/.test(h)), `${show(had)} at ${show(card)}`)
      await p.overlay(false)
      await p.key(ESSENCES)
      return
    }
    const [w, h] = await scene(p, picture(ctx, 'runeshape-combos-1080p'), [1400, 900])
    await sleep(700)
    await p.key(WATCH)
    const up = await wait(p, s, from, 'say', is => is.expedition?.rows?.some(r => r.keys.length), 8000)
    const read = since(s, from, 'read').at(-1)?.is.data
    if (!up || !read) throw new NotReached('no runes to look at')
    // Prices and the runes' names come a moment after the first marks.
    await sleep(1000)
    const rows = since(s, from, 'say').at(-1).is.expedition?.rows ?? [], one = rows.flatMap(r => r.keys)[0]
    if (!one) return finds.check('the marks stay while it watches', false)
    const at = [one.at[0] * w, one.at[1] * h]
    if (!await p.overlay(true)) throw new NotReached("the overlay didn't open")
    await sleep(500)
    const rune = await tip(p, s, at)
    await p.keep('tooltip-rune')
    finds.check('a rune says what it is and why it is marked', rune === one.says, `${show(rune)}, it is ${show(one.says)}`)
    const i = rows.findIndex(r => r.pays && r.chaos > 0)
    if (i < 0) finds.check('a row has a price', false, show(rows.map(r => r.pays)))
    else {
      const text = read.rows[i].textRect, column = Math.max(...read.rows.map(r => r.textRect.x + r.textRect.width))
      const said = await tip(p, s, [column * w + 24 * z, (text.y + text.height / 2) * h])
      await p.keep('tooltip-price')
      finds.check("a price has its item's own tooltip", said === rows[i].pays.name, `${show(said)}, it is for ${rows[i].pays.name} at ${rows[i].chaos} chaos`)
    }
    if (!await p.overlay(false)) throw new NotReached("the overlay didn't shut")
    await p.got()
    const mark = () => since(s, 0, 'say').at(-1)?.is.expedition?.rows?.flatMap(r => r.keys)[0]?.mark
    if (one.mark === 'carried') throw new NotReached('the rune is carried already')
    await p.act(`right ${at.map(Math.round).join(' ')}`)
    finds.check('a right-click takes the rune along', await p.wait(() => mark() === 'carried', 3000), mark())
    finds.check('the game had that click too', (await p.got()).split(' ').includes('right'))
    await sleep(500)
    await p.act(`right ${at.map(Math.round).join(' ')}`)
    finds.check('another takes it off the list', await p.wait(() => mark() === one.mark, 3000), mark())
    await p.got()
    await p.act(`click ${Math.round(w * 0.8)} ${Math.round(h * 0.8)}`)
    finds.check('beside the marks the game has the click', (await p.got()).split(' ').includes('click'))
    await p.key(WATCH)
  }),
  part('unidentified-uniques', 45, "An unidentified ring checked on its slot: every unique it can be with its price, the one its art shows first and marked, and none taken for the player.", 'The ring is one of six (PoE 1) or four (PoE 2) on its base, over a rebuilt inventory slot.', async (p, finds, ctx, s) => {
    const dir = path.join(ctx.repo, 'testing/fixtures/unid-art'), shot = JSON.parse(fs.readFileSync(path.join(dir, 'shots.json'), 'utf8')).shots.find(x => x.file === `poe${ctx.game}-slot-1080.png`)
    const item = path.join(s.web, 'ring.txt')
    fs.writeFileSync(item, ['Item Class: Rings', 'Rarity: Unique', 'Amethyst Ring', '--------', 'Item Level: 85', '--------', '+12% to Chaos Resistance (implicit)', '--------', 'Unidentified', ''].join('\r\n'))
    await scene(p, `1920x1080 1500,600 ${path.join(dir, shot.file)}`, [1500 + shot.mx, 600 + shot.my])
    await p.act(`item ${item}`)
    await sleep(700)
    const tiles = () => p.places('overlay', 'words').map(w => /^unid (\d+): (.*?)(, best match)?, ([^,]+)$/.exec(w[0])).filter(Boolean).sort((a, b) => a[1] - b[1]).map(m => ({ name: m[2], best: !!m[3], price: m[4] }))
    const at = Date.now()
    await p.key(CHECK)
    const there = await p.wait(() => { const t = tiles(); return t.length > 1 && t }, 6000, 15), ms = Date.now() - at
    if (!finds.check('the uniques it can be show', there, `the words there: ${show(p.places('overlay', 'words').map(w => w[0]).slice(0, 12))}`)) return p.key('Escape')
    time(ctx, ctx.game, 'the art of an unidentified ring, key to the list', [ms])
    await p.wait(() => tiles().filter(t => t.price !== 'no price').length > 1, 5000)
    await p.keep('unidentified')
    const now = tiles(), saw = show(now)
    finds.check("the one its art shows is first, and marked", now[0]?.name === shot.name && now[0].best, saw)
    finds.check('no other is marked', now.filter(t => t.best).length === 1, saw)
    finds.check('they have their prices', now.filter(t => t.price !== 'no price').length === 3, saw)
    finds.check('none was taken for the player', !p.place('overlay', 'unid-change') && !p.place('overlay', 'unid-why'), show(p.places('overlay').map(a => a[0]).filter(n => n.startsWith('unid'))))
    await p.key('Escape')
  })
]
const mods = [
  part('map-mods-off-the-screen', 60, "Entering a map with the game's own mod list open: Sessions has every mod of the picture for that map.", "A map's tooltip isn't read, in today's app neither: its mods come from the copied item. The read waits 3 seconds by design, so it isn't timed.", async (p, finds, ctx, s) => {
    const name = 'area-mods-real-1', want = [...truth(ctx, name).mods].sort()
    // Its records start with its window, as in today's app.
    await p.must(SESSIONS, 'sessions')
    await sleep(1500)
    if (!await p.overlay(false)) throw new NotReached("the overlay didn't shut")
    await scene(p, picture(ctx, name), [1280, 1200])
    ctx.logged(s.kept, 1, ['Generating level 83 area "MapWorldsBeach" with seed 43', ': You have entered Beach.'])
    const file = () => fs.readdirSync(s.kept, { recursive: true }).find(f => /woke-death-recap[\\/]deaths\.json$/.test(f))
    const run = await p.wait(() => { try { return JSON.parse(fs.readFileSync(path.join(s.kept, file()), 'utf8')).runs.find(r => r.key === 'MapWorldsBeach:43' && r.match === 'screen') } catch { return null } }, 20000, 300)
    if (!finds.check('the map was saved with mods read off the screen', run, file() ? fs.readFileSync(path.join(s.kept, file()), 'utf8').slice(0, 400) : 'no deaths.json')) return
    const got = run.mods.map(m => m.matcher).sort()
    finds.check('they are the ones in the picture', show(got) === show(want), `${show(got)}, there are ${show(want)}`)
  })
]
export default [
  { name: 'looks', page: true, start: 90000, open: ctx => played(ctx, { page: false }), parts },
  { name: 'map-mods', page: true, games: [1], start: 90000, open: ctx => played(ctx), parts: mods }
]
