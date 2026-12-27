// The price check over the game: its panel, listings, tooltips and settings that show in it.
// How to write one: ../WRITING-PARTS.md; parts/loot-filter.mjs has a small whole one.
// Tried on Linux first, over the same panel without the app around it: ../fake/stand-in.mjs.
// There `ctx.standIn` is set, and parts marked `app` aren't played.
import fs from 'node:fs'
import path from 'node:path'
import { middle, part, start } from '../player.mjs'
import { cross } from '../png.mjs'
import { NotReached } from '../runner.mjs'
import { sleep } from '../session.mjs'
import { site } from '../site.mjs'
import { shutOwn } from './campaign.mjs'
import { INFO, WIKI, pageOf } from './item-info.mjs'
import { must } from './market-windows.mjs'
import { gameFolder, withFilter } from './loot-filter.mjs'
import { leaveReads } from './net-worth.mjs'
import { SEARCHES, mustWindow, says, shutWindow, spot, tapIn, windowOf, wordsIn } from './trades-read.mjs'
import { wants } from './windows.mjs'
import { openSearch, pressIn, searchNames, searchRow, searchSays } from './ctrl-space.mjs'

const O = 'overlay'
/** An item of each game, by its file under testing/fixtures. */
const ITEMS = {
  rare: ['items/rare-body-armour-tiers.txt', 'poe2/RareRingResLife.txt'],
  weapon: ['items/rare-sword-local-phys.txt', 'poe2/RareItem.txt'],
  /** With uniques of its base in Related, and those by name. */
  ring: ['items/rare-ring.txt', 'poe2/RareRingResLife.txt'],
  unique: ['items/unique-headhunter.txt', 'poe2/UniqueMageblood.txt'],
  divine: ['items/currency-divine.txt', 'native/poe2-divine.txt'],
  magic: ['items/magic-ring.txt', 'poe2/MagicItem.txt'],
  unid: ['items/rare-unid-gloves.txt', 'poe2/UnidentifiedBase.txt'],
  unidUnique: ['items/unique-mageblood-unid.txt', 'poe2/UnidentifiedUnique.txt']
}
const UNIQUES = [["Berek's Grip", "Berek's Pass"], ['Andvarius', 'Perandus Seal']]
const LEAGUE = ['Testleague', 'Forbidden Rites']
const CRAFT = 'woke-craft', WORTH = 'woke-net-worth', MARKET = 'woke-market-tracker'
const inBox = ([x, y, w, h], [a, b]) => a >= x && a < x + w && b >= y && b < y + h

/** The price check as a player has it: its words, boxes, tooltips and what it asked the trade site. */
function checks (p, finds, ctx) {
  const poe2 = ctx.game === 2, { w, h, dpi } = ctx.screen, one = dpi / 96
  const c = {
    of: name => ITEMS[name][ctx.game - 1],
    names: re => p.places(O).filter(a => re.test(a[0])).map(a => a[0]),
    /** Where words are: exactly these, or those that match. */
    word: t => p.places(O, 'words').find(a => (typeof t === 'string' ? a[0] === t : t.test(a[0]))),
    words: box => p.places(O, 'words').filter(a => inBox(box, middle(a[1]))).map(a => a[0]),
    /** The number in a named box. */
    value: name => { const b = p.place(O, name); return b ? c.words(b).find(t => /^-?[\d.,]*$/.test(t)) ?? null : null },
    async quiet (ms = 300, most = 4000) {
      const now = () => JSON.stringify([p.places(O), p.places(O, 'words')])
      for (let was = now(), since = Date.now(), end = Date.now() + most; Date.now() < end && Date.now() - since < ms;) { await sleep(50); const n = now(); if (n !== was) { was = n; since = Date.now() } }
    },
    /** What was asked of the trade site since the last mark: `{ at, query }`. */
    asked (what = '/search/') {
      return p.session.log.slice(c.from).flatMap(l => { const m = /app: asked: (\S.*?)(?: (\{.*))?$/.exec(l); return m && m[1].includes(what) ? [{ at: m[1], query: m[2] ? JSON.parse(m[2]) : null }] : [] })
    },
    from: 0,
    mark () { c.from = p.session.log.length; p.mark() },
    /** The query's stat filters that count. */
    stats: q => (q?.query?.stats ?? []).filter(g => !g.disabled).flatMap(g => g.filters.filter(f => !f.disabled)),
    /** Presses the check key over the item. `window`, `card` or null for nothing. */
    async check (file, at = [w * 0.8, h * 0.55]) {
      if (file.startsWith('Item Class')) { const f = path.join(p.shots, '../items', 'made.txt'); fs.writeFileSync(f, file); await p.act(`item ${f}`) } else await p.item(file)
      await p.act(`move ${at.map(Math.round).join(' ')}`)
      c.mark()
      await p.key('Ctrl+D')
      const up = await p.wait(() => p.said('check: copied') && (p.place(O, 'close') ? 'window' : p.place(O, 'instant-name') ? 'card' : null), 6000)
      await c.quiet()
      // The first checks' tour lies over what is to be seen.
      if (p.place(O, 'tour-end')) { await p.tap(O, 'tour-end'); await c.quiet() }
      return up || null
    },
    /** The window on it, also where the small card comes first. */
    async window (file) {
      let up = await c.check(file)
      if (up === 'card') { await p.key('Space'); up = await p.at(O, 'close', 5000) && 'window'; await c.quiet() }
      if (up !== 'window') throw new NotReached(`no price check window on ${file.slice(0, 60)}: ${p.session.log.slice(c.from).filter(l => /not priced|app: check/.test(l)).join('; ') || 'nothing in the log'}`)
    },
    /** Its listings: some items list at once, others wait for Search. */
    async list (there = 'listing-0') {
      if (p.place(O, there)) return
      if (p.place(O, 'search')) await p.tap(O, 'search')
      if (!await p.at(O, there, 8000)) throw new NotReached(`no ${there} came`)
      await c.quiet()
    },
    async away () { await p.act(`move ${Math.round(w * 0.5)} ${h - 4}`); await p.wait(() => !p.place(O, 'hint') && !p.place(O, 'item-tip'), 2000); await sleep(80) },
    /** Rests the mouse on it. What comes up: `{ box, words, kind }`. */
    async hint (name) {
      const b = Array.isArray(name) ? name : p.place(O, name)
      if (!b) throw new NotReached(`no "${name}" to rest the mouse on`)
      await c.away()
      await p.act(`move ${middle(b).map(Math.round).join(' ')}`)
      const kind = await p.wait(() => (p.place(O, 'item-tip') ? 'item-tip' : p.place(O, 'hint') ? 'hint' : null), 3000)
      if (!kind) return null
      await c.quiet(200)
      const box = p.place(O, kind)
      return box && { kind, box, words: c.words(box) }
    },
    whole: b => b && b[0] >= 0 && b[1] >= 0 && b[0] + b[2] <= w && b[1] + b[3] <= h,
    /** Its tooltip comes, whole on the screen, and says `says`. */
    async tells (what, name, says = /./) {
      const t = await c.hint(name)
      if (!finds.check(`${what} has a tooltip`, t, `none at ${name}`)) return null
      finds.check(`${what}: its tooltip is whole on the screen`, c.whole(t.box), `${t.box} of ${w} x ${h}`)
      finds.check(`${what}: its tooltip says what it should`, says.test(t.words.join('\n')), t.words.join(' | '))
      return t
    },
    /** What it searched last, after `Search` where one waits. */
    async search () {
      await p.wait(() => c.asked().length, 700)
      if (!c.asked().length && p.place(O, 'search')) await p.tap(O, 'search')
      // A search made just now is shown again, not asked; the round arrow asks.
      if (!await p.wait(() => c.asked().length, 1200) && p.place(O, 'again')) await p.tap(O, 'again')
      await p.wait(() => c.asked().length, 5000)
      await c.quiet()
      return c.asked().at(-1)?.query ?? null
    },
    /** The number after `sells for`, `price` and the like, as it reads. */
    said: re => { for (const [t] of p.places(O, 'words')) { const m = re.exec(t); if (m) return m[1] ?? m[0] } return null },
    async right (box) { await p.act(`right ${middle(box).map(Math.round).join(' ')}`) },
    /** Where the window is, all of it. */
    frame () {
      const bar = p.place(O, 'bar'), low = p.place(O, 'edge-bottom')
      return bar && low && [bar[0], bar[1], bar[2], low[1] + low[3] - bar[1]]
    },
    up: () => !!(p.place(O, 'close') || p.place(O, 'instant-name')),
    /** Closes all of it, pinned or not, and lets go of what was dragged off. */
    async rest () {
      for (const k of ['Alt', 'Ctrl', 'Shift']) await p.act(`up ${k}`)
      for (let i = 0; i < 8; i++) {
        const kept = c.names(/^tip-close/)
        if (!c.up() && !kept.length) break
        if (kept.length && c.up()) { await p.tap(O, kept[0]); await c.quiet(150); continue }
        if (kept.length) { await p.overlay(true); await c.quiet(150); if (p.place(O, 'tip-close')) await p.tap(O, 'tip-close'); await p.overlay(false); continue }
        await c.away()
        await p.key(i && i % 2 ? 'Ctrl+P' : 'Escape')
        await c.quiet(200)
      }
      await p.wait(() => p.front(), 2000)
    },
    one, poe2, player: p
  }
  c.mark()
  return c
}
/** A part with these helpers, that closes the check behind it. */
export const of = (id, seconds, shows, not, run, more) => part(id, seconds, shows, not, async (p, finds, ctx, s) => {
  const c = checks(p, finds, ctx)
  let last = c
  await p.got()
  const again = async more => { p = await ctx.again(more); last = checks(p, finds, ctx); return last }
  await run(c, finds, { ...ctx, again, p }, s)
  await last.rest()
}, more)

const widget = (c, type) => c.widgets.find(w => w.wmType === type)
/** As a new player has it, with the pin key. */
const settings = c => { widget(c, 'price-check').wokePinKey = 'Ctrl + P' }
/** Changes the settings of an app that isn't running. */
const edit = (kept, f) => { const file = path.join(kept, 'apt-data/config.json'), c = JSON.parse(fs.readFileSync(file, 'utf8')); f(c); fs.writeFileSync(file, JSON.stringify(c)) }
const put = (file, what) => { fs.mkdirSync(path.dirname(file), { recursive: true }); fs.writeFileSync(file, JSON.stringify(what)) }
const leagueOf = (c, game, id) => { if (game === 2) c.woke.poe2 = { ...c.woke.poe2, leagueId: id }; else c.leagueId = id }
const day = back => new Date(Date.now() - back * 86400e3).toISOString().slice(0, 10)
// The runner keeps a start from searching by itself (WOKE_NO_SEARCH). Here every answer is a saved one, so it may, as a player's does.
export const open = more => start(ctx => { const o = more?.(ctx) ?? {}; return { run: 'check', title: `Woke check ${ctx.game}`, page: false, saved: true, change: settings, ...o, env: { WOKE_NO_SEARCH: undefined, ...o.env } } })

const window = {
  name: 'price-check', page: true, start: 60000, open: open(),
  parts: [
    of('price-check-window', 60, 'The check key opens the window, Escape shuts it, its title drags it, the pin keeps it over the game, and the game gets nothing but the copy.', 'How fast it opens: see tools/compare.', async (c, finds, ctx) => {
      const { p } = ctx
      if (!finds.check('the check key opens the window', await c.check(c.of('rare')) === 'window')) return
      finds.check('the item is read, and quickly', p.session.log.slice(c.from).some(l => /check: copied [\d.]+ ms, built [\d.]+ ms/.test(l)))
      finds.check('the overlay has the keyboard', !await p.front())
      await p.keep('window')
      await p.key('Escape')
      finds.check('Escape shuts it', await p.gone(O, 'close'))
      finds.check('and the game is in front', await p.wait(() => p.front(), 2000))
      finds.check('it opens again', await c.check(c.of('rare')) === 'window')
      const copies = await p.got()
      finds.check('the game got only the copy', copies.split(' ').every(k => !k || k === 'Ctrl+C') && p.said('check: copied'), copies)
      if (!ctx.standIn) {
        const was = p.place(O, 'bar'), x = was[0] > ctx.screen.w / 2 ? -300 : 300
        // By the name on its title, which only a click opens as a list. The rest of the title has buttons.
        const from = middle(p.place(O, 'league'))
        await p.act(`drag ${from.map(Math.round).join(' ')} ${Math.round(from[0] + x)} ${Math.round(from[1] + 60)}`)
        await c.quiet()
        const now = p.place(O, 'bar')
        finds.check('and opens no list of leagues', !p.place(O, 'league-menu'))
        finds.check('its title drags it', now && Math.abs(now[0] - was[0] - x) < 12 && Math.abs(now[1] - was[1] - 60) < 12, `${was} went to ${now}`)
        if (p.place(O, 'dock')) { await p.tap(O, 'dock'); await c.quiet(); finds.check('its button puts it back to the side', Math.abs(p.place(O, 'bar')[0] - was[0]) < 4, `${was} and ${p.place(O, 'bar')}`) } else finds.check('a dragged one has a button back to the side', false)
      }
      await p.key('Ctrl+P')
      await c.quiet()
      await c.away()
      await p.key('Escape')
      await p.wait(() => p.front(), 2000)
      finds.check('pinned, Escape gives the game the keyboard', await p.front())
      finds.check('and the window stays', c.up())
      await p.keep('pinned')
      await p.act(`click ${Math.round(ctx.screen.w * 0.5)} ${ctx.screen.h - 40}`)
      await sleep(500)
      finds.check('a click beside it leaves it too', c.up())
      await p.key('Ctrl+P')
      finds.check('the pin key again, in the game, closes it', await p.gone(O, 'close'))
      finds.check('the game is in front at the end', await p.wait(() => p.front(), 2000))
    }),
    of('price-check-window/corners', 60, 'Checked with the mouse in the middle and in each corner, the whole window is on the screen.', null, async (c, finds, ctx) => {
      const { w, h } = ctx.screen
      for (const [name, x, y] of [['in the middle', 0.5, 0.5], ['at the top left', 0.01, 0.01], ['at the top right', 0.99, 0.01], ['at the bottom left', 0.01, 0.97], ['at the bottom right', 0.99, 0.97]]) {
        if (!finds.check(`it opens with the mouse ${name}`, await c.check(c.of('rare'), [w * x, h * y]) === 'window')) continue
        finds.check(`and is whole, the mouse ${name}`, c.whole(c.frame()), `${c.frame()} of ${w} x ${h}`)
        await c.rest()
      }
    }),
    of('league-list', 40, "The window's title opens the list of leagues: those of this game, not the other's.", 'The leagues are made-up answers.', async (c, finds, ctx) => {
      const { p } = ctx
      const all = ctx.game === 1 ? JSON.parse(fs.readFileSync(path.join(ctx.repo, 'testing/fixtures/http/www.pathofexile.com/api/leagues.json'), 'utf8')) : JSON.parse(fs.readFileSync(path.join(ctx.repo, 'testing/fixtures/native/leagues-poe2.json'), 'utf8')).result
      const other = LEAGUE[2 - ctx.game], known = all.map(l => l.id)
      await c.window(c.of('rare'))
      await p.tap(O, 'league')
      if (!finds.check('a click on the league opens the list', await p.at(O, 'league-menu'))) return
      const said = p.places(O, 'words').filter(a => a[0].startsWith('in the list ')).map(a => a[0].slice(12))
      finds.check('it has leagues of this game', said.length > 1 && said.every(l => known.includes(l)), said.join(', '))
      finds.check(`the league played, ${LEAGUE[ctx.game - 1]}, is one`, said.includes(LEAGUE[ctx.game - 1]), said.join(', '))
      finds.check("and none of the other game's", said.length > 0 && !said.includes(other), said.join(', '))
      finds.check('the list is whole on the screen', c.whole(p.place(O, 'league-menu')))
      finds.check('reading them went well', !p.session.log.some(l => /app: leagues: /.test(l)))
    }),
    of('listing-texts', 90, 'The texts that come up over a listing, the head of the list, a bulk offer and the menu of who sells are whole and say something.', 'Whether each says the right thing: the words are in the log.', async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(c.of('rare'))
      await c.list()
      { const bar = p.place(O, 'bar'), last = p.place(O, 'listed-0'); finds.check('its last column is inside the window', bar && last && last[0] + last[2] <= bar[0] + bar[2], `${last} in ${bar}`) }
      await p.keep('list')
      for (const [what, name] of [['a listing', 'listing-0'], ['Keep only', 'bulk-only'], ['the coins', 'coins'], ['the count', 'count'], ['the round arrow', 'again'], ['Trade site', 'trade']]) await c.tells(what, name)
      const menu = async (what, name) => {
        await c.away()
        await p.act(`move ${middle(p.place(O, name)).map(Math.round).join(' ')}`)
        const menu = await p.at(O, 'online-menu')
        finds.check(`resting on ${what} opens its menu`, menu)
        finds.check(`the menu of ${what} is whole`, c.whole(menu), String(menu))
      }
      await menu('who sells', 'who')
      await c.rest()
      await c.window(c.of('divine'))
      if (!p.place(O, 'bulk-each-0')) await p.tap(O, 'search')
      if (!finds.check('a currency lists bulk offers', await p.at(O, 'bulk-each-0', 8000))) return
      await c.quiet()
      await c.tells('a bulk seller', 'bulk-name-0')
      await menu('who is online', 'bulk-online')
      await p.keep('bulk-menu')
    }),
    of('listing-texts/scrolled', 100, "Each listing's tooltip names its seller, also straight from one line to the next, and a line the wheel brings under a mouse at rest has its own without a move.", null, async (c, finds, ctx) => {
      let was, p
      /** The lines on the screen, from the top: `[number, place]`. */
      const lines = () => p.places(O).flatMap(a => { const m = /^listing-(\d+)$/.exec(a[0]); return m && inBox(room(), middle(a[1])) ? [[+m[1], a[1]]] : [] }).sort((a, b) => a[1][1] - b[1][1])
      /** Where the check scrolls. Its place is told as if it moved with what is in it, so the highest is the right one. */
      let most = null
      const room = () => { const b = p.place(O, 'scroll'); if (b && !(most?.[3] > b[3])) most = b; return most }
      const wheel = async by => {
        const [x, y, , high] = room()
        await p.act(`move ${Math.round(x + 4)} ${Math.round(y + high / 2)}`)
        await p.act(`wheel ${by}`)
        await c.quiet()
      }
      const top = () => String(lines()[0])
      // Letters large enough that the list is longer than the screen, however high that is, up to the largest the app takes; then more listings.
      const LARGEST = 32
      for (let size = Math.min(LARGEST, Math.round([16, 20][ctx.game - 1] * Math.max(1, ctx.screen.h / 1080))); ; size = Math.min(LARGEST, size + 6)) {
        c = await ctx.again({ before: kept => edit(kept, all => { was ??= all.fontSize ?? 16; all.fontSize = size }) })
        p = c.player
        most = null
        await c.window(c.of('rare'))
        if (p.place(O, 'search')) await p.tap(O, 'search')
        if (!await p.at(O, 'count', 8000)) throw new NotReached('no list came')
        await c.quiet()
        const moves = async () => {
          for (let n = 0; n < 12 && lines().length < 3; n++) await wheel(-120)
          const at = top()
          await wheel(-120)
          const moved = lines().length > 2 && top() !== at
          await wheel(120)
          return moved
        }
        if (await moves()) break
        if (size < LARGEST) continue
        const had = lines().length
        if (p.place(O, 'load-more')) { await p.tap(O, 'load-more'); await p.wait(() => lines().length > had, 5000); await c.quiet() }
        if (await moves()) break
        throw new NotReached(`the wheel moves no line with letters of ${size}: ${lines().length} fit`)
      }
      /** The seller a line is of: its own word is as wide as the line. */
      const seller = box => p.places(O, 'words').find(a => a[1].every((v, i) => Math.abs(v - box[i]) < 3))?.[0]
      const tip = () => { const b = p.place(O, 'item-tip') ?? p.place(O, 'hint'); return b && c.words(b).join(' | ') }
      const says = async who => { const by = who && `Sold by ${who.split('#')[0]}`; return [await p.wait(() => by && tip()?.includes(by), 3000), `wanted ${by}, there is ${tip()}`] }
      const first = lines().slice(0, 3)
      await c.away()
      for (const [n, box] of first) {
        const who = seller(box)
        await p.act(`move ${middle(box).map(Math.round).join(' ')}`)
        finds.check(`line ${n} names its seller in its tooltip`, ...await says(who))
      }
      await p.keep('third-line')
      // Between two lines it may be either's.
      const at = middle(first.at(-1)[1]), under = () => lines().filter(([, b]) => inBox([b[0], b[1] - 3, b[2], b[3] + 6], at))
      const before = first.at(-1)[0]
      await p.act('wheel -120')
      const others = () => under().filter(l => l[0] !== before)
      await p.wait(() => others().length, 3000)
      await c.quiet()
      const now = others()
      if (!now.length) throw new NotReached(`the wheel brought no other line: ${lines().length} fit`)
      const by = now.map(l => `Sold by ${seller(l[1])?.split('#')[0]}`)
      finds.check(`line ${now[0][0]}, brought there by the wheel, has its own`, await p.wait(() => by.some(w => tip()?.includes(w)), 3000), `wanted ${by.join(' or ')}, there is ${tip()}`)
      await p.keep('after-the-wheel')
      await ctx.again({ before: kept => edit(kept, all => { all.fontSize = was }) })
    }, { covers: [] }),
    of('kept-tooltips', 90, "With Alt held a unique's tooltip is dragged off by its name and stays; a second one dropped on it stands beside it; Escape shuts the one under the mouse.", 'Which lines are lit in the comparison is only in the picture.', async (c, finds, ctx) => {
      const { p } = ctx, { w, h } = ctx.screen
      const [first, second] = UNIQUES[ctx.game - 1]
      await c.window(c.of('ring'))
      const off = async (name, to) => {
        const row = c.word(name)
        if (!row) throw new NotReached(`${name} isn't named beside the check`)
        const t = await c.hint(row[1])
        if (!t || t.kind !== 'item-tip') { finds.check(`${name} has its tooltip`, false, t?.words.join(' | ')); return null }
        await p.act('down Alt')
        // A kept one has a name to take too: this one's own.
        const by = await p.wait(() => p.inside(O, p.place(O, 'item-tip') ?? t.box, 'tip-handle'), 3000)
        if (!finds.check('with Alt it can be taken by its name', by)) { await p.act('up Alt'); return null }
        await p.act(`drag ${middle(by).map(Math.round).join(' ')} ${to.map(Math.round).join(' ')}`)
        await c.quiet()
        await p.act('up Alt')
        await c.away()
        return c.names(/^kept-tip-/)
      }
      const at = [w * 0.24, h * 0.52], one = await off(first, at)
      if (!finds.check('dropped, it stays with Alt up', one?.length === 1, String(one))) return
      const box = p.place(O, one[0])
      finds.check('where it was dropped', box && inBox([box[0] - 4, box[1] - 4, box[2] + 8, box[3] + 8], at), `${box}, dropped at ${at}`)
      const two = await off(second, middle([box[0], box[1], box[2], 40]))
      if (!finds.check('a second one dropped on it stays too', two?.length === 2, String(two))) return
      const [a, b] = two.map(n => p.place(O, n))
      finds.check('they stand side by side', a[0] + a[2] <= b[0] + 6 || b[0] + b[2] <= a[0] + 6, `${a} and ${b}`)
      finds.check('at one height, both on the screen', Math.abs(a[1] - b[1]) < 6 && c.whole(a) && c.whole(b), `${a} and ${b}`)
      await p.keep('compared')
      for (const left of [1, 0]) {
        const name = c.names(/^kept-tip-/)[0]
        await p.act(`move ${middle(p.place(O, name)).map(Math.round).join(' ')}`)
        await p.key('Escape')
        await c.quiet()
        finds.check(`Escape shuts the one under the mouse, ${left} left`, c.names(/^kept-tip-/).length === left && !p.place(O, name), c.names(/^kept-tip-/).join(', '))
      }
      finds.check('and the check stays open', c.up())
    }),
    of('kept-tooltips/over-game', 60, 'A tooltip that was pinned stays over the game, lets clicks through to it, and is dragged with Alt held.', null, async (c, finds, ctx) => {
      const { p } = ctx, { w, h } = ctx.screen
      await c.window(c.of('ring'))
      const row = c.word(UNIQUES[ctx.game - 1][0]), t = await c.hint(row[1])
      if (!finds.check('the tooltip comes', t?.kind === 'item-tip')) return
      await p.act('down Alt')
      await p.act(`drag ${middle(await p.at(O, 'tip-handle')).map(Math.round).join(' ')} ${Math.round(w * 0.3)} ${Math.round(h * 0.4)}`)
      await p.act('up Alt')
      await p.tap(O, 'tip-over')
      await c.away()
      await p.key('Escape')
      await p.gone(O, 'close')
      await c.quiet()
      const name = c.names(/^kept-tip-/)[0]
      if (!finds.check('it stays over the game', name && await p.front(), String(name))) return
      await p.keep('over-game')
      // Its foot, which has no underlined word: Alt + click on one keeps the word's own card, over the name here.
      const box = p.place(O, name), on = [box[0] + box[2] / 2, box[1] + box[3] - 10 * c.one].map(Math.round)
      await p.got()
      await p.act(`click ${on.join(' ')}`)
      await sleep(300)
      const got = await p.got()
      finds.check("a click on it is the game's", got === 'click', got)
      await p.act('down Alt')
      await sleep(400)
      await p.act(`click ${on.join(' ')}`)
      const from = [box[0] + box[2] / 2, box[1] + 20 * c.one].map(Math.round)
      await p.act(`drag ${from.join(' ')} ${from[0] + 200} ${from[1] + 100}`)
      await p.act('up Alt')
      await c.quiet()
      const held = await p.got(), now = p.place(O, name)
      finds.check('with Alt held the game gets no click', !/click/.test(held), held)
      finds.check('and it can be dragged', now && Math.abs(now[0] - box[0] - 200) < 12 && Math.abs(now[1] - box[1] - 100) < 12, `${box} went to ${now}`)
      finds.check('the game stayed in front', await p.front())
      await p.overlay(true)
      await p.tap(O, 'tip-close')
      finds.check('its cross closes it', await p.gone(O, name))
      await p.overlay(false)
    }, { app: true }),
    of('price-check-size', 90, "The window's edge drags it wider, and it stays that wide for the next check and after a restart.", null, async (c, finds, ctx) => {
      let { p } = ctx
      await c.window(c.of('rare'))
      const was = p.place(O, 'bar'), side = was[0] + was[2] / 2 > ctx.screen.w / 2
      // The edge that has the screen's free side; the other one moves the window with it.
      const edge = middle(p.place(O, 'edge-right')), by = side && was[0] + was[2] > ctx.screen.w - 220 ? -150 : 200
      await p.act(`drag ${edge.map(Math.round).join(' ')} ${Math.round(edge[0] + by)} ${Math.round(edge[1])}`)
      await c.quiet()
      const wide = p.place(O, 'bar')[2]
      finds.check('its edge changes the width', Math.abs(wide - was[2] - by) < 24, `${was[2]} became ${wide}, dragged by ${by}`)
      await p.keep('wide')
      await c.rest()
      await c.window(c.of('rare'))
      finds.check('the next check is as wide', Math.abs(p.place(O, 'bar')[2] - wide) <= 2, `${p.place(O, 'bar')[2]}, not ${wide}`)
      await c.rest()
      c = await ctx.again()
      p = c.player
      await c.window(c.of('rare'))
      finds.check('and so is one after a restart', Math.abs(p.place(O, 'bar')[2] - wide) <= 2, `${p.place(O, 'bar')[2]}, not ${wide}`)
      const back = middle(p.place(O, 'edge-right'))
      await p.act(`drag ${back.map(Math.round).join(' ')} ${Math.round(back[0] - by)} ${Math.round(back[1])}`)
    }, { app: true }),
    of('league-choice', 90, 'A league picked in the list is the one the next check searches, after a restart too. The open one keeps its listings.', null, async (c, finds, ctx) => {
      let { p } = ctx
      await c.window(c.of('unique'))
      await c.list()
      const first = p.places(O, 'words').find(a => a[0].startsWith('league '))?.[0]
      await p.tap(O, 'league')
      await p.at(O, 'league-menu')
      const other = p.places(O, 'words').filter(a => a[0].startsWith('in the list ') && a[0].slice(12) !== LEAGUE[ctx.game - 1])[0]
      if (!finds.check('there is another league', other)) return
      const id = other[0].slice(12)
      c.mark()
      await p.click(middle(other[1]))
      finds.check('the pick is taken', await p.wait(() => p.said(`league: ${id}`), 3000), id)
      await c.quiet()
      const named = p.places(O, 'words').find(a => a[0].startsWith('league '))?.[0]
      finds.check('the window names it', named && named !== first, String(named))
      // As in today's app the check that is open keeps its listings, and says the league they are of.
      finds.check('the open check keeps its listings', p.place(O, 'listing-0') && !c.asked().length, c.asked().at(-1)?.at)
      await c.rest()
      if (!ctx.standIn) {
        c = await ctx.again()
        p = c.player
        await c.window(c.of('unique'))
        finds.check('after a restart the window still names it', p.places(O, 'words').find(a => a[0].startsWith('league '))?.[0] === named)
        await c.rest()
      }
      // Another item: a search made just now isn't asked again.
      await c.window(c.of('rare'))
      await c.list()
      finds.check(ctx.standIn ? 'the next check searches it' : 'and a check after it searches it', decodeURIComponent(c.asked().at(-1)?.at ?? '').endsWith(`/${id}`), c.asked().at(-1)?.at)
      await p.tap(O, 'league')
      await p.at(O, 'league-menu')
      await p.click(middle(c.word(`in the list ${LEAGUE[ctx.game - 1]}`)[1]))
      await c.quiet()
    }),
    of('private-league', 60, 'A private league set in the settings is the one named in the window and searched.', 'The league is made up; its listings are the made-up answers.', async (c, finds, ctx) => {
      const id = 'Test (PL12345)'
      c = await ctx.again({ before: kept => edit(kept, all => leagueOf(all, ctx.game, id)) })
      const { player: p } = c
      finds.check('it is the league at the start', await p.wait(() => p.session.log.some(l => l.includes(`league: ${id}`)), 5000))
      await c.window(c.of('rare'))
      await c.list()
      finds.check('it is the one searched', decodeURIComponent(c.asked().at(-1)?.at ?? '').endsWith(`/${id}`), c.asked().at(-1)?.at)
      finds.check('the window names it', c.word(/^league /)?.[0] !== `league ${LEAGUE[ctx.game - 1]}`, c.word(/^league /)?.[0])
      finds.check('it has listings', p.place(O, 'listing-0'))
      await p.keep('private')
      await ctx.again({ before: kept => edit(kept, all => leagueOf(all, ctx.game, LEAGUE[ctx.game - 1])) })
    }),
    of('tooltips-by-name', 90, 'A unique, a base, a gem, a currency and a card named in the check each show their own tooltip, with what the wiki knows and the price.', 'The art and the look: see the pictures.', async (c, finds, ctx) => {
      const { p } = ctx
      const all = ctx.game === 1 ? [
        ['a card', 'items/unique-headhunter.txt', 'The Doctor', /Headhunter[^]*sells for/],
        ['a base', 'items/unique-headhunter.txt', 'Leather Belt', /Uniques that drop on this base/],
        ['a unique', c.of('ring'), UNIQUES[0][0], /(Two-Stone|Resist)[^]*/],
        ['a currency', c.of('divine'), 'instant-name', /Randomises the values[^]*sells for/],
        ['a gem', 'items/gem-enlighten.txt', 'instant-name', /Enlighten/]
      ] : [
        ['a unique', c.of('ring'), UNIQUES[1][0], /./],
        ['an unidentified unique', c.of('unidUnique'), 'unid-name-0', /Mageblood[^]*Utility Belt/],
        ['a currency', c.of('divine'), 'instant-name', /./]
      ]
      for (const [what, file, name, says] of all) {
        if (!finds.check(`the check on ${what} opens`, await c.check(file))) continue
        const at = p.place(O, name) ?? c.word(name)?.[1]
        if (!finds.check(`${what} is named in it`, at, name)) continue
        const t = await c.tells(what, at, says)
        finds.check(`${what} has the item's own tooltip`, t?.kind === 'item-tip', t?.kind)
        // Its row has a menu, and a new player doesn't know yet.
        finds.check(`${what}: its foot says what a right-click does`, t?.words.some(l => /wiki, trade, copy/.test(l)), t?.words.at(-1))
        await p.keep(what.replace(/ /g, '-'))
        await c.rest()
      }
    }),
    of('gem-tooltips', 60, "A gem's name shows its text, versions and price; the skill an item grants shows its gem.", null, async (c, finds, ctx) => {
      const { p } = ctx
      for (const [what, file, name, says] of ctx.game === 1
        ? [['Enlighten', 'items/gem-enlighten.txt', 'instant-name', /Enlighten/]]
        : [['the skill a wand grants', 'poe2/WandRareItem.txt', 'chip-9', /./], ['the skill a sceptre grants', 'poe2/SpectreIncSpirit.txt', 'chip-9', /./], ['the skill of a unique', 'poe2/UniqueScreamcatcher.txt', 'chip-10', /./]]) {
        if (!finds.check(`the check on ${what} opens`, await c.check(file))) continue
        const t = await c.tells(what, name, says)
        finds.check(`${what}: it is the gem's tooltip`, t?.kind === 'item-tip', t?.words.join(' | '))
        await p.keep(what.replace(/ /g, '-'))
        await c.rest()
      }
    }),
    of('unidentified-chip', 60, 'The Unidentified chip switches between unidentified ones and all, and the search follows.', null, async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(c.of('unid'))
      if (!finds.check('an unidentified item has the chip', p.place(O, 'unidentified'))) return
      const ask = async () => { c.mark(); await p.wait(() => c.asked().length, 1200); if (!c.asked().length && p.place(O, 'search')) { await p.tap(O, 'search'); await p.wait(() => c.asked().length, 5000) } await c.quiet(); return JSON.stringify(c.asked().at(-1)?.query ?? null) }
      await c.list()
      const first = JSON.stringify(c.asked().at(-1)?.query)
      await p.keep('chip-before')
      await p.tap(O, 'unidentified')
      const second = await ask()
      await p.keep('chip-after')
      const only = q => /"identified":\{"option":"false"\}/.test(q)
      finds.check('a click on it asks for other listings', second !== 'null' && only(first) !== only(second), `${first}\n${second}`)
    }),
    of('number-tiles', 90, "A tile's number changes with the wheel and by typing, the search follows, and Escape in the box doesn't close the window.", null, async (c, finds, ctx) => {
      const { p } = ctx
      for (const [what, file, tile] of [['weapon', c.of('weapon'), 'dps'], ['armour', ctx.game === 1 ? 'items/rare-body-armour-ar-ev.txt' : 'poe2/RareBuckler.txt', ctx.game === 1 ? 'armour' : 'evasion']]) {
        await c.window(file)
        const row = () => !!p.place(O, 'min-1') && c.value('min-1')
        const was = row()
        await p.tap(O, tile)
        await c.quiet()
        finds.check(`${what}: a click on the ${tile} tile changes the list of filters`, !p.place(O, 'min-1') || row() !== was, `${was} and ${row()}`)
        if (!row()) { await p.tap(O, tile); await c.quiet() }
        const n = Number(row())
        if (!finds.check(`${what}: the tile's row has a number`, n > 0, String(row()))) continue
        const box = middle(p.place(O, 'min-1')).map(Math.round)
        await p.act(`click ${box.join(' ')}`)
        await p.act('wheel 120')
        await c.quiet()
        // The made-up armours are above what their mods can reach, so theirs only goes down.
        if (Number(row()) === n) { await p.act('wheel -120'); await c.quiet() }
        finds.check(`${what}: the wheel changes it`, Number(row()) !== n, `${n} became ${row()}`)
        await p.key('Ctrl+A')
        await p.act('type 123')
        await c.quiet()
        finds.check(`${what}: it takes a typed number`, Number(row()) === 123, String(row()))
        await p.key('Escape')
        await c.quiet()
        finds.check(`${what}: Escape leaves the box, not the window`, p.place(O, 'close') && Number(row()) === 123, String(row()))
        await p.act(`click ${box.join(' ')}`)
        await p.key('Ctrl+A')
        await p.act('type 77')
        c.mark()
        await p.key('Enter')
        if (!await p.wait(() => c.asked().length, 1500) && p.place(O, 'search')) await p.tap(O, 'search')
        await p.wait(() => c.asked().length, 5000)
        finds.check(`${what}: the search asks for the new number`, JSON.stringify(c.asked().at(-1)?.query ?? {}).includes('"min":77}'), JSON.stringify(c.asked().at(-1)?.query ?? null))
        await p.keep(`tiles-${what}`)
        await c.rest()
      }
    }),
    of('mod-tiers', 60, "Resting on a mod's tier shows all its tiers, the item's own marked.", 'Which line is marked is only in the picture.', async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(ctx.game === 1 ? 'items/rare-body-armour-tiers.txt' : 'poe2/ItemAllTheModifierTypes.txt')
      const rows = c.names(/^tier-\d+$/)
      let shown = 0
      for (const name of rows) {
        const t = await c.hint(name)
        if (!t || t.words.join('').length < 20) continue
        if (shown < 3) { finds.check(`${name}: the table is whole on the screen`, c.whole(t.box), String(t.box)); await p.keep(name) }
        shown++
      }
      finds.check('at least three mods have one', shown >= 3, `${shown} of ${rows.length}`)
    }),
    of('poe-ninja-card', 60, "Resting on poe.ninja's price says how old and how sure it is, a click opens its graph and one more shuts it.", 'The prices are made-up answers.', async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(c.of('unique'))
      if (!finds.check("poe.ninja's price is shown", await p.at(O, 'ninja-mark'))) return
      await p.keep('price')
      await c.tells("poe.ninja's price", 'ninja-mark', /poe\.ninja[^]*Click for the chart/)
      await p.keep('card')
      await p.tap(O, 'ninja-mark')
      // poe.ninja has no history of PoE 2's uniques: its graph opens and says so, with the link to the site.
      const chart = ctx.game === 1 ? 'price-chart' : 'chart-link'
      if (!finds.check('a click on it opens the graph', await p.at(O, chart))) return
      await c.quiet()
      await p.keep('chart')
      // Left open it's open at the next check too, and the parts after this one would have it.
      await p.tap(O, 'ninja-mark')
      finds.check('one more shuts it', await p.gone(O, chart))
    }),
    of('map-and-item-strips', 60, "A map's mods and warnings stand over its check, each with its texts.", 'Whether each warning is the right one.', async (c, finds, ctx) => {
      const { p } = ctx
      for (const [what, file, need, over] of ctx.game === 1
        ? [['a deadly map', 'items/map-rare-t16-deadly.txt', ['map-head', 'farm-0', 'map-mod-0', 'map-mod-3', 'add-map-mod'], 'map-mod-text-0'], ['an Originator map', 'items/map-originator-t16.txt', ['map-head', 'map-mod-0', 'map-mod-2'], 'map-mod-text-0']]
        : [['a corrupted waystone', 'poe2/RareWaystoneT15Corrupted.txt', ['headline', 'save-template', 'map-mod-0', 'add-map-mod'], 'map-mod-text-0'], ['a tablet', 'poe2/TabletRareRemnant.txt', ['headline'], 'headline']]) {
        await c.window(file)
        for (const n of need) finds.check(`${what} has its ${n}`, p.place(O, n))
        const box = p.place(O, need[0])
        finds.check(`${what}: it is inside the window`, box && c.whole(box), String(box))
        await c.hint(over)
        await p.keep(what.replace(/ /g, '-'))
        await c.rest()
      }
    }),
    of('map-and-item-strips/by-name', 90, 'A map or waystone picked in Ctrl + Space opens on its search box with nothing asked but the tier. A farming button (PoE 1) or a number (PoE 2) is ticked; the list of mods stays open while one goes to Must have and one to Never; the search asks for all of it.', 'Which numbers a button should tick.', async (c, finds, ctx) => {
      const { p } = ctx
      const name = ctx.game === 1 ? 'Map' : 'Waystone (Tier 15)'
      await openSearch(p, name)
      const row = () => searchRow(p, name)
      if (!await p.wait(row, 6000)) throw new NotReached(`the search has no row ${name}`)
      await p.click(middle(row().at))
      await sleep(250)
      await p.key('Enter')
      if (!finds.check('Enter opens its search box', await p.at(O, 'map-board', 8000))) return
      await c.quiet()
      if (p.place(O, 'tour-end')) { await p.tap(O, 'tour-end'); await c.quiet() }
      finds.check('no mod is picked yet', !p.place(O, 'must-mod-0') && !p.place(O, 'never-mod-0'))
      if (ctx.game === 1) await c.tells('a farming button', 'farm-0', /Right-click/)
      await p.keep('blank')
      await p.tap(O, ctx.game === 1 ? 'farm-0' : 'Rarity')
      await p.tap(O, 'add-map-mod')
      if (!finds.check('the list of mods opens', await p.at(O, 'listed-0'))) return
      const box = i => p.place(O, `listed-set-${i}`)
      await p.click(middle(box(0)))
      await c.quiet()
      finds.check('one goes to Must have, and the list stays', p.place(O, 'must-mod-0') && p.place(O, 'listed-0'))
      await p.click(middle(box(3)))
      await c.quiet()
      finds.check('one goes to Never', p.place(O, 'never-mod-0'))
      await p.keep('picked')
      c.mark()
      const q = await c.search()
      const of = type => (q?.query?.stats ?? []).filter(g => g.type === type && !g.disabled).flatMap(g => g.filters.filter(f => !f.disabled))
      finds.check('the search asks for both', of('and').length >= 1 && of('not').length === 1, JSON.stringify(q))
      finds.check('and for the number', Object.entries(q?.query?.filters?.map_filters?.filters ?? {}).some(([k, v]) => k !== 'map_tier' && v.min > 0), JSON.stringify(q))
    }, { covers: [] }),
    of('jewel-and-ring-pickers', 60, 'What a jewel or ring can have is picked from a list: typing filters it, a pick goes into the search.', null, async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(ctx.game === 1 ? 'items/unique-forbidden-flame-unnatural-strength.txt' : 'poe2/PrismOfBelief.txt')
      await c.list()
      const before = JSON.stringify(c.stats(c.asked().at(-1)?.query))
      await p.tap(O, 'add-pick')
      if (!finds.check('the list opens', await p.at(O, 'option-1'))) return
      const all = c.names(/^option-/).length
      await p.act(ctx.game === 1 ? 'type corpse' : 'type ice')
      await c.quiet()
      const few = c.names(/^option-/).length
      finds.check('typing filters it', few > 0 && few < all, `${all} became ${few}`)
      await p.keep('list')
      c.mark()
      await p.key('Enter')
      await c.quiet()
      finds.check('Enter picks', p.place(O, 'picked-1') || p.place(O, 'picked-0'))
      if (!c.asked().length && p.place(O, 'search')) await p.tap(O, 'search')
      await p.wait(() => c.asked().length, 5000)
      const now = JSON.stringify(c.stats(c.asked().at(-1)?.query))
      finds.check('and the search asks for it', now !== '[]' && now !== before, `${before} became ${now}`)
      finds.check('the window stays', p.place(O, 'close'))
      await p.keep('picked')
    }),
    of('cluster-jewels', 60, "A cluster jewel's size and type are picked at its title, its notables from a list.", null, async (c, finds, ctx) => {
      const { p } = ctx
      await c.window('items/rare-cluster-large.txt')
      await c.tells('the title', 'cluster-title')
      await p.tap(O, 'cluster-title')
      if (!finds.check('a click on it opens sizes and types', await p.at(O, 'cluster-drop'))) return
      finds.check('all three sizes', c.names(/^cluster-size-/).length === 3)
      await p.keep('types')
      await p.tap(O, 'cluster-size-1')
      await c.quiet()
      const types = c.names(/^cluster-type-/)
      finds.check('another size has types', types.length > 2, String(types.length))
      await p.tap(O, types[1])
      await c.quiet()
      c.mark()
      if (p.place(O, 'search')) await p.tap(O, 'search')
      await p.wait(() => c.asked().length, 5000)
      finds.check('the search asks for the other size', JSON.stringify(c.asked().at(-1)?.query ?? null).includes('Medium Cluster Jewel'), JSON.stringify(c.asked().at(-1)?.query ?? null))
      await p.keep('medium')
      await c.rest()
      await c.window('items/rare-cluster-large.txt')
      const pick = c.names(/^pick-\d/)[2]
      if (!finds.check('notables to pick from', pick)) return
      c.mark()
      await p.tap(O, pick)
      await c.quiet()
      if (!c.asked().length && p.place(O, 'search')) await p.tap(O, 'search')
      await p.wait(() => c.asked().length, 5000)
      finds.check('a picked notable is searched', c.stats(c.asked().at(-1)?.query).length > 0, JSON.stringify(c.asked().at(-1)?.query ?? null))
    }, { games: [1] }),
    of('mageblood', 60, "Mageblood's legacies are changed in their list, and the search follows.", null, async (c, finds, ctx) => {
      const { p } = ctx
      await c.window('poe2/UniqueMageblood.txt')
      await c.list()
      const legacies = q => c.stats(q).filter(f => f.id.startsWith('explicit.stat_264262054|')).map(f => f.id.split('|')[1]).sort().join(',')
      // Another part may have checked this belt just now: then its answer is shown again and nothing is asked.
      const was = legacies(await c.search())
      finds.check("the item's own are searched", was.split(',').length === 4, was)
      await p.tap(O, 'legacies-fold')
      if (!finds.check('its list opens', await p.at(O, 'legacy-1'))) return
      finds.check('with all of them', c.names(/^legacy-\d/).length > 10, String(c.names(/^legacy-\d/).length))
      await p.keep('list')
      // A belt has four: one goes before another comes.
      await p.tap(O, `legacy-${was.split(',')[0]}`)
      await c.quiet()
      c.mark()
      await p.tap(O, 'legacy-1')
      await c.quiet()
      if (!c.asked().length && p.place(O, 'search')) await p.tap(O, 'search')
      await p.wait(() => c.asked().length, 5000)
      const now = legacies(c.asked().at(-1)?.query)
      finds.check('a pick changes the search', now && now !== was, `${was} became ${now}`)
      await p.keep('changed')
    }, { games: [2] }),
    of('keys-in-price-boxes', 60, 'Up and Down change the number in a box, Escape leaves it, and the wheel over a box that is not in use only scrolls.', null, async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(c.of('weapon'))
      const n = () => Number(c.value('min-1')), was = n()
      await p.tap(O, 'min-1')
      await p.key('Up')
      await c.quiet()
      const up = n()
      finds.check('Up raises it', up > was, `${was} became ${up}`)
      await p.key('Down')
      await c.quiet()
      finds.check('Down takes it back', n() === was, String(n()))
      await p.key('Escape')
      await c.quiet()
      finds.check('Escape keeps the window', p.place(O, 'close'))
      await c.away()
      const all = () => c.names(/^(min|max)-\d+$/).map(b => `${b} ${c.value(b)}`), before = all()
      const box = middle(p.place(O, 'min-1')).map(Math.round)
      // A scroll that began beside the boxes goes on over them.
      await sleep(600)
      await p.act(`move ${middle(p.place(O, 'words-9') ?? p.place(O, 'fold')).map(Math.round).join(' ')}`)
      await p.act('wheel -120')
      await p.act(`move ${box.join(' ')}`)
      for (let i = 0; i < 4; i++) await p.act('wheel -120')
      for (let i = 0; i < 6; i++) await p.act('wheel 120')
      await c.quiet()
      finds.check('the wheel over boxes changes none', before.every(b => all().includes(b)), `${before.join(', ')} became ${all().join(', ')}`)
      await c.rest()
      await c.window(c.of('divine'))
      if (!p.place(O, 'bulk-each-0')) await p.tap(O, 'search')
      await p.at(O, 'bulk-each-0', 8000)
      await c.quiet()
      const many = c.names(/^bulk-amount-/).find(n => c.value(n))
      if (!finds.check('an offer has its How many', many)) return
      const had = c.value(many)
      await p.act(`click ${middle(p.place(O, many)).map(Math.round).join(' ')}`)
      await p.act('wheel 120')
      await c.quiet()
      finds.check('the wheel on How many steps it', c.value(many) !== had, `${had} became ${c.value(many)}`)
    }),
    of('exchange-and-bulk-stay', 60, "Bulk stays ticked through a new search, and a map's listings keep the way to the Exchange.", null, async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(ctx.game === 1 ? 'items/map-rare-t16-deadly.txt' : 'poe2/RareWaystoneT15Corrupted.txt')
      await c.list(ctx.game === 1 ? 'listing-0' : 'count')
      finds.check('Exchange is beside the listings', p.place(O, 'exchange-now'))
      await p.keep('exchange')
      const lit = () => c.word(/^Bulk( on)?$/)?.[0]
      await p.tap(O, 'Bulk')
      await c.quiet()
      const on = lit()
      c.mark()
      await p.tap(O, p.place(O, 'search') ? 'search' : 'again')
      await p.wait(() => c.asked().length, 5000)
      await c.quiet()
      finds.check('Bulk is there after the search', p.place(O, 'Bulk') && lit() === on, `${on} and ${lit()}`)
      const first = JSON.stringify(c.asked().at(-1)?.query ?? null)
      c.mark()
      if (p.place(O, 'again')) await p.tap(O, 'again')
      await p.wait(() => c.asked().length, 5000)
      await c.quiet()
      finds.check('the round arrow asks the same again', JSON.stringify(c.asked().at(-1)?.query ?? null) === first, `${first}\n${JSON.stringify(c.asked().at(-1)?.query ?? null)}`)
      await p.keep('bulk')
    }),
    of('kept-tooltips/keyword', 60, "With Alt held a keyword in a mod's text opens its own card, and Alt + click keeps that open.", null, async (c, finds, ctx) => {
      const { p } = ctx
      const tries = ctx.game === 1 ? [['native/belt-vanguard.txt', 'Perseverance']] : [[c.of('unidUnique'), 'unid-name-0'], ['native/poe2-wand-spark.txt', 'chip-9']]
      let word = null
      for (const [file, name] of tries) {
        await c.check(file)
        const at = p.place(O, name) ?? c.word(name)?.[1]
        const t = at && await c.hint(at)
        word = t && p.places(O, 'words').find(a => a[0].startsWith('keyword '))
        if (word) break
        await c.rest()
      }
      if (!finds.check('a text with a keyword', word)) return
      await p.act('down Alt')
      await p.act(`move ${middle(word[1]).map(Math.round).join(' ')}`)
      const card = await p.at(O, 'word-card')
      if (!finds.check('with Alt held its card opens', card, word[0])) { await p.act('up Alt'); return }
      finds.check('whole on the screen', c.whole(card), String(card))
      await p.keep('card')
      await p.act(`click ${middle(word[1]).map(Math.round).join(' ')}`)
      finds.check('Alt + click keeps it', await p.at(O, 'kept-word-0'))
      await p.act('up Alt')
      await c.away()
      finds.check('it stays with Alt up', p.place(O, 'kept-word-0'))
      await p.keep('kept')
      await p.act(`move ${middle(p.place(O, 'kept-word-0')).map(Math.round).join(' ')}`)
      await p.key('Escape')
      await c.quiet()
      finds.check('Escape closes it', !p.place(O, 'kept-word-0'))
    }),
    of('tooltips-by-name/extras', 60, "A Foulborn unique's tooltip has its own line, a Glorious Vanity's its conquerors, a Viscera's a price for each effect.", null, async (c, finds, ctx) => {
      const { p } = ctx
      for (const [what, file, name, says] of [
        ['a Foulborn unique', 'items/unique-carcass-jack-foulborn.txt', 'foul/0', /./],
        ['a card that gives it', 'items/unique-headhunter.txt', 'The Doctor', /Likeliest in/],
        ['a Viscera effect', 'items/viscera-molten-core.txt', 'viscera-0', /./]
      ]) {
        if (!await c.check(file)) { finds.check(`the check on ${what} opens`, false); continue }
        const at = p.place(O, name) ?? c.word(name)?.[1]
        if (!at) { finds.check(`${what} is there`, false, `${name}: ${c.names(/./).join(' ')}`); await c.rest(); continue }
        await c.tells(what, at, says)
        await p.keep(what.replace(/ /g, '-'))
        await c.rest()
      }
    }, { games: [1] }),
    of('tooltips-by-name/gem-level', 60, "The wheel over a gem's name turns the level in its tooltip.", null, async (c, finds, ctx) => {
      const { p } = ctx
      await c.window('native/poe2-wand-spark.txt')
      const t = await c.tells('the skill', 'chip-9', /Level: 1\b/)
      if (!t) return
      const words = () => { const b = p.place(O, 'item-tip'); return b ? c.words(b).join(' | ') : '' }
      const was = words(), list = p.place(O, 'chip-9')
      await p.act('wheel 120')
      await c.quiet()
      const up = words()
      finds.check('the wheel changes it', up && up !== was, `${was}\n${up}`)
      await p.keep('up')
      await p.act('wheel -120')
      await c.quiet()
      finds.check('and back', words() === was, words())
      finds.check("the list behind doesn't scroll", String(p.place(O, 'chip-9')) === String(list))
    }, { games: [2] }),
    of('magic-item-bases', 60, "A magic item's name switches between its base and its whole category, and the pick is remembered.", null, async (c, finds, ctx) => {
      let { p } = ctx
      const typed = q => q && (typeof q.query.type === 'string')
      await c.window(c.of('magic'))
      const first = await c.search()
      c.mark()
      await p.tap(O, 'name')
      const second = await c.search()
      finds.check('a click on the name changes what is searched', first && second && typed(first) !== typed(second), `${JSON.stringify(first?.query.type)} became ${JSON.stringify(second?.query.type)}`)
      await p.keep('base')
      await c.rest()
      if (!ctx.standIn) { c = await ctx.again(); p = c.player }
      await c.window(c.of('magic'))
      const third = await c.search()
      finds.check(`the next check${ctx.standIn ? '' : ', after a restart,'} searches the same way`, third ? typed(third) === typed(second) : p.place(O, 'listing-0'), JSON.stringify(third?.query.type))
      await c.right(p.place(O, 'name'))
      finds.check('a right-click opens when to use the base', await p.at(O, 'magic-menu'))
      await p.keep('menu')
      await p.key('Escape')
      await c.quiet()
      // Round to its whole category, past the base search where it has one.
      await p.tap(O, 'name')
      await c.quiet()
      if (c.word('(base)')) { await p.tap(O, 'name'); await c.quiet() }
    }),
    of('price-check-top', 60, "The name steps through its three searches, and the mod box's edge has its buttons while the mouse is over it.", null, async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(ctx.game === 1 ? 'items/rare-eldritch.txt' : 'poe2/RareRingResLife.txt')
      const top = () => p.place(O, 'name')[1], filters = () => p.place(O, 'filters')
      const steps = ctx.game === 1 ? 3 : 2, seen = [], high = filters()[3]
      for (let i = 0; i < steps; i++) {
        seen.push(c.words(p.place(O, 'name')).join(' '))
        await p.tap(O, 'name')
        await c.quiet()
      }
      finds.check(`the name has ${steps} searches`, new Set(seen).size === steps, seen.join(' | '))
      finds.check('and comes round again', c.words(p.place(O, 'name')).join(' ') === seen[0], c.words(p.place(O, 'name')).join(' '))
      finds.check('no switch for Pseudo or Base item, and no Mod details', !c.word(/^(Pseudo|Base item)$/) && !p.place(O, 'details'))
      const row = p.place(O, c.names(/^row-\d+$/)[0]), was = row[1]
      await p.act(`move ${middle(row).map(Math.round).join(' ')}`)
      await c.quiet()
      await p.keep('edge')
      finds.check('the buttons move nothing', p.place(O, c.names(/^row-\d+$/)[0])[1] === was && filters()[3] === high && top() === p.place(O, 'name')[1])
      await p.tap(O, 'all-Near')
      await c.quiet()
      await c.away()
      // Where the buttons have no room on the edge they stay on their own line, with Near lit.
      finds.check('the edge says Near is on', c.word('Near') || !!p.place(O, 'all-Near'), c.words(filters()).slice(0, 12).join(' | '))
      await p.act(`move ${middle(row).map(Math.round).join(' ')}`)
      await p.tap(O, 'all-Any')
      await c.quiet()
      await p.tap(O, 'fold')
      await c.quiet()
      finds.check('the mods fold away', !c.names(/^row-\d+$/).length && filters()[3] < high, `${filters()[3]} of ${high}`)
      await p.tap(O, 'fold')
      await c.quiet()
      finds.check('and come back', c.names(/^row-\d+$/).length > 0)
    }, { covers: [] }),
    of('filter-chip-menu', 60, "A mod's right-click menu picks when it is searched, and its slider sets its number.", null, async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(ctx.game === 1 ? 'items/magic-ring.txt' : 'poe2/RareRubyJewel.txt')
      const row = c.names(/^row-\d+$/)[0], n = row.slice(4)
      const was = c.value(`min-${n}`), track = p.place(O, `slider-${n}`)
      if (finds.check('the mod has a slider', track, c.names(/slider/).join(' '))) {
        const y = Math.round(track[1] + track[3] / 2)
        await p.act(`drag ${Math.round(track[0] + track[2] * 0.3)} ${y} ${Math.round(track[0] + track[2] * 0.6)} ${y}`)
        await c.quiet()
        finds.check('dragging it changes the number', c.value(`min-${n}`) !== was, `${was} became ${c.value(`min-${n}`)}`)
        await p.keep('slider')
      }
      await c.right(p.place(O, row))
      if (!finds.check('a right-click on the mod opens its menu', await p.at(O, 'menu'))) return
      finds.check('it is whole on the screen', c.whole(p.place(O, 'menu')))
      await p.keep('menu')
      await p.tap(O, 'Never')
      await c.quiet()
      await p.key('Escape')
      await c.quiet()
      finds.check('Escape leaves the window', p.place(O, 'close'))
      await c.rest()
      await c.window(ctx.game === 1 ? 'items/magic-ring.txt' : 'poe2/RareRubyJewel.txt')
      await p.keep('never')
      const q = await c.search()
      const at = c.names(/^row-\d+$/)
      finds.check('Never is remembered for the next check', !at.includes(row) || !p.place(O, `min-${n}`) || c.stats(q).length < at.length, `${at.join(' ')}: ${JSON.stringify(c.stats(q))}`)
      if (p.place(O, row)) { await c.right(p.place(O, row)); if (await p.at(O, 'menu')) await p.tap(O, 'Auto'); await p.key('Escape') }
    }),
    of('small-price-check-bits/kept-currency', 60, 'The currency picked for the listings is still picked when the same item is checked again.', null, async (c, finds, ctx) => {
      const { p } = ctx
      const coin = q => JSON.stringify(q?.query?.filters?.trade_filters?.filters?.price ?? null)
      const pick = async name => {
        await c.away()
        await p.act(`move ${middle(p.place(O, 'who')).map(Math.round).join(' ')}`)
        await p.at(O, 'online-menu')
        await c.quiet()
        await p.tap(O, name)
        await c.quiet()
      }
      await c.window(c.of('rare'))
      const first = coin(await c.search())
      const names = async () => { await p.act(`move ${middle(p.place(O, 'who')).map(Math.round).join(' ')}`); await p.at(O, 'online-menu'); await c.quiet(); const b = p.place(O, 'online-menu'); return p.places(O).filter(a => inBox(b, middle(a[1]))).map(a => a[0]) }
      const all = await names(), other = all.find(n => /Chaos|Divine/.test(n) && !/Any/.test(n))
      await p.keep('coins')
      if (!finds.check('there are currencies to pick', other, all.join(', '))) return
      c.mark()
      await pick(other)
      await c.away()
      const second = coin(await c.search())
      finds.check('the pick is searched', second !== first, `${first} became ${second}`)
      await c.rest()
      await c.window(c.of('rare'))
      const third = coin(await c.search())
      finds.check('the next check of the same item has it too', third === second, `${second} and ${third}`)
      await pick(all.find(n => /Any|Both|Buyout/.test(n)) ?? other)
    }),
    of('item-menu-on-every-name', 60, 'A right-click on an item named in the check opens the same menu wherever the name stands.', null, async (c, finds, ctx) => {
      const { p } = ctx, want = ['Price', 'Trade', 'Wiki', 'Copy', 'Stash', 'More']
      for (const [what, file, name] of [
        ["the small card's name", c.of('divine'), 'instant-name'],
        ['the unidentified list', c.of('unidUnique'), 'unid-name-0'],
        ['a unique in Related', c.of('ring'), UNIQUES[ctx.game - 1][0]],
        ...(ctx.game === 1 ? [['a card in Related', 'items/unique-headhunter.txt', 'The Doctor']] : [])
      ]) {
        await c.check(file)
        const at = p.place(O, name) ?? c.word(name)?.[1]
        if (!finds.check(`${what}: it is there`, at)) { await c.rest(); continue }
        await c.right(at)
        const menu = await p.at(O, 'item-menu') || await p.at(O, 'menu', 500)
        if (finds.check(`${what}: a right-click opens the menu`, menu)) {
          const has = p.places(O).filter(a => inBox(menu, middle(a[1]))).map(a => a[0])
          finds.check(`${what}: with the same buttons`, want.every(w => has.includes(w)), has.join(', '))
          finds.check(`${what}: whole on the screen`, c.whole(menu), String(menu))
          await sleep(700)
          finds.check(`${what}: no tooltip covers it`, !p.place(O, 'item-tip'))
          await p.keep(what.replace(/\W+/g, '-'))
        }
        await p.key('Escape')
        await c.quiet()
        await c.rest()
      }
    }),
    of('prices-in-on-poe-ninja-prices', 60, "A right-click on poe.ninja's price picks the currency every price is shown in.", null, async (c, finds, ctx) => {
      const { p } = ctx
      const file = ctx.game === 1 ? 'items/essence-deafening-misery.txt' : 'poe2/SanguarThread.txt', other = ['Divines', 'Chaos'][ctx.game - 1]
      await c.check(file)
      if (!finds.check('the small card opens', p.place(O, 'instant-price'))) return
      const prices = async () => { const t = await c.hint('instant-name'); await c.away(); return t?.words.find(w => w.startsWith('sells for ')) }
      const was = await prices()
      await c.right(p.place(O, 'instant-price'))
      if (!finds.check('a right-click opens the menu', await p.at(O, 'item-menu'))) return
      finds.check('with the currencies', p.place(O, 'Chaos') && p.place(O, 'Divines'), c.names(/^[A-Z]/).join(', '))
      await p.keep('menu')
      await p.tap(O, other)
      await p.key('Escape')
      await c.quiet()
      if (!p.place(O, 'instant-price')) await c.check(file)
      const now = await prices()
      finds.check('prices follow', now && now !== was, `${was} became ${now}`)
      await p.keep('other')
      await c.right(p.place(O, 'instant-price'))
      await p.at(O, 'item-menu')
      await p.tap(O, ctx.game === 1 ? 'Chaos' : 'Exalted')
      await p.key('Escape')
    }),
    of('uniques-by-name', 60, "A click on a unique's name beside the check checks that unique, without an item copied.", null, async (c, finds, ctx) => {
      const { p } = ctx, name = UNIQUES[ctx.game - 1][0]
      await c.window(c.of('ring'))
      const at = c.word(name)
      if (!finds.check('it is named beside the check', at, name)) return
      c.mark()
      await p.click(middle(at[1]))
      const q = await c.search()
      finds.check('a click searches it', q?.query?.name === name, JSON.stringify(q?.query ?? null)?.slice(0, 200))
      finds.check('nothing went unread', !p.session.log.slice(c.from).some(l => /not priced:/.test(l)))
      await p.keep('checked')
    }),
  ]
}
const DAY = 86400e3
/** The files a player who used it for a while has: their stash, listings, decks and saved prices, all made up. */
const mine = game => kept => {
  const league = LEAGUE[game - 1], two = game === 2, tail = two ? '-poe2' : '', now = Date.now()
  const orb = { name: '', typeLine: 'Divine Orb', baseType: 'Divine Orb', frameType: 5, stack: 34, icon: '' }
  if (two) put(path.join(kept, `woke-personal-poe2/poe2-stash/${league}.json`), { version: 1, league, items: [orb], readAt: now - 2 * 3600e3 })
  else put(path.join(kept, `woke-personal/stash/${league}.json`), { version: 1, tabs: [{ id: 'a', n: 'Currency', i: 0, items: [orb] }] })
  const [name, base] = two ? ['Glyph Turn', 'Gold Ring'] : ['Woe Loop', 'Two-Stone Ring']
  put(path.join(kept, `woke-docs/net-worth${tail}/${league}-pending.json`), {
    league, readAt: now - 3600e3, firstSeen: { a: now - 2 * DAY },
    listings: [{ id: 'a', at: now - 2 * DAY, name, typeLine: base, baseType: base, frameType: 2, icon: '', stack: 1, price: { amount: 90, currency: two ? 'exalted' : 'chaos' }, tab: { name: 'Sell', x: 2, y: 0 } }]
  })
  const market = path.join(kept, `woke-market${tail}`, league)
  for (let i = 1; i <= 50; i++) { const ts = now - i * 1800e3; put(path.join(market, `snapshots/${ts}.json`), { league, ts, divine: 150, items: [{ type: 'Currency', name: 'Divine Orb', variant: '', chaos: 100 + i }] }) }
  // Every day far under the price of today.
  for (let i = 1; i <= 7; i++) put(path.join(market, `daily/${day(i)}.json`), [{ type: 'DivinationCard', name: 'The Doctor', variant: '', date: day(i), chaos: 10, league }])
  if (!two) put(path.join(kept, `woke-deck-sessions/${league}/made-up.json`), { id: 'made-up', league, decks: 500, cards: [{ name: 'Rain of Chaos', qty: 480 }, { name: 'The Doctor', qty: 20 }] })
}
const own = {
  name: 'price-check-own', page: true, start: 60000,
  open: open(ctx => ({
    // PoE 2's stash is read by the stash sync, and counts while that is on.
    before: kept => { mine(ctx.game)(kept); if (ctx.game === 2) put(path.join(kept, 'apt-data/woke-app.json'), { stashReader: true, stashReaderChosen: true, poe2StashSync: true }) },
    change: c => {
      settings(c)
      wants(c, WORTH)
      if (ctx.game === 2) return
      c.woke.disenchantVerdict = { ...c.woke.disenchantVerdict, on: true, line: 100 }
      c.widgets.push({ wmId: 91, wmType: 'woke-boss-runs', wmTitle: '', wmWants: 'hide', wmZorder: null, wmFlags: ['invisible-on-blur'], anchor: { pos: 'tl', x: 10, y: 12 }, customPrices: { 'Decaying Fragment': 5000, 'Reality Fragment': 5000, 'Awakening Fragment': 5000 } })
    }
  })),
  parts: [
    of('tooltips-by-name/you-have', 30, "A currency's tooltip says how many the saved stash holds.", 'The stash is made up.', async (c, finds, ctx) => {
      if (!finds.check('the check opens', await c.check(c.of('divine')))) return
      await c.tells('the orb', 'instant-name', /You have 34/)
      await ctx.p.keep('you-have')
    }),
    of('24-h-prices', 30, "The small card's 24h line is drawn from the prices the app saved itself.", 'The saved prices are made up.', async (c, finds, ctx) => {
      const { p } = ctx
      if (!finds.check('the check opens', await c.check(c.of('divine')))) return
      if (!finds.check('it has a 24h line', p.place(O, '24h'), c.names(/./).join(' '))) return
      await p.tap(O, '24h')
      await c.quiet()
      finds.check('with its change', p.place(O, 'instant-change'))
      await c.tells('the change', 'instant-change', /24 hours[^]*this app saves|this app saves/)
      await p.keep('day')
    }),
    of('your-listed-price', 60, 'Checking an item you have for sale shows your listing and suggests a new price for it.', 'The listing is made up.', async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(c.of('ring'))
      await c.list()
      if (!finds.check('your listing is shown', await p.at(O, 'listed-bar'))) return
      finds.check('by its name', p.place(O, 'listed-name'))
      finds.check('with where it is', p.place(O, 'listed-tab'))
      await c.tells('where it is', 'listed-tab', /Sell/)
      await p.keep('listed')
    }),
    of('disenchant-verdict', 60, 'With the switch on a unique worth its dust says so; with it off nothing does.', null, async (c, finds, ctx) => {
      await c.window('items/unique-kaoms-heart.txt')
      finds.check('on: the verdict is there', ctx.p.place(O, 'dust-verdict'), c.names(/dust/).join(' '))
      await ctx.p.keep('on')
      await c.rest()
      c = await ctx.again({ before: kept => edit(kept, all => { all.woke.disenchantVerdict.on = false }) })
      await c.window('items/unique-kaoms-heart.txt')
      finds.check('off: it is not', !c.player.place(O, 'dust-verdict'))
      await c.player.keep('off')
    }, { games: [1] }),
    of('nightmare-by-your-numbers', 60, "Worth running on a nightmare map goes by the player's own numbers in Boss runs.", null, async (c, finds, ctx) => {
      const worth = () => c.word(/^worth running /)?.[0]
      await c.window('items/map-nightmare-330.txt')
      const theirs = worth()
      if (!finds.check('Worth running is there', theirs)) return
      await ctx.p.keep('own')
      await c.rest()
      c = await ctx.again({ before: kept => edit(kept, all => { delete widget(all, 'woke-boss-runs').customPrices }) })
      await c.window('items/map-nightmare-330.txt')
      finds.check('without them it says something else', worth() && worth() !== theirs, `${theirs} and ${worth()}`)
      await c.player.keep('plain')
    }, { games: [1] }),
    of('your-own-stacked-deck-results', 30, "A Stacked Deck's verdict goes by the player's own results once they opened enough.", 'The 500 decks are made up.', async (c, finds, ctx) => {
      if (!finds.check('the check opens', await c.check('items/currency-stacked-deck.txt'))) return
      await c.tells('the verdict', 'deck', /your (own )?500|your own|500 decks/i)
      await ctx.p.keep('verdict')
    }, { games: [1] }),
    of('your-prices-as-a-check', 30, "A poe.ninja price far over what the app saved on the days before is marked as doubtful.", 'The saved days are made up.', async (c, finds, ctx) => {
      if (!finds.check('the check opens', await c.check('items/card-the-doctor.txt'))) return
      finds.check('it says what it usually costs', c.word(/^doubt Usually /), c.word(/^doubt /)?.[0])
      await ctx.p.keep('doubt')
    }, { games: [1] }),
  ]
}
const limit = {
  name: 'price-check-limit', page: true, start: 60000,
  // The made-up trade site lets 12 searches through a minute.
  open: open(() => ({ env: { WOKE_SAVED_LIMIT: '12:60:60' } })),
  parts: [
    of('trade-allowance', 90, "Once half of the trade site's allowance is used a bar says how much, and resting on it opens the card with every tool's share.", 'The limit is made up: 12 searches a minute.', async (c, finds, ctx) => {
      const { p } = ctx
      const files = ctx.game === 1 ? ['rare-ring', 'rare-sword-local-phys', 'rare-body-armour-ar-ev', 'magic-ring', 'rare-jewel-cobalt', 'rare-cluster-large', 'unique-kaoms-heart'].map(n => `items/${n}.txt`) : ['RareRingResLife', 'RareItem', 'RareBuckler', 'MagicItem', 'RareRubyJewel', 'RareSpear', 'RareStaffSanctified'].map(n => `poe2/${n}.txt`)
      const used = []
      for (const f of files) {
        await c.window(f)
        await c.search()
        const a = await p.wait(() => c.word(/^allowance /)?.[0], 1200)
        if (a) used.push(Number(/\d+/.exec(a)?.[0]))
        if (f !== files.at(-1)) await c.rest()
      }
      finds.check('the bar comes after half of them', used.length > 0 && used.length < files.length, used.join(', '))
      finds.check('and counts on', used.length > 1 && used.at(-1) !== used[0], used.join(', '))
      await p.act(`move ${middle(p.place(O, 'allowance')).map(Math.round).join(' ')}`)
      const card = await p.at(O, 'allowance-card')
      if (!finds.check('resting on it opens the card', card)) return
      await c.quiet()
      finds.check('whole on the screen', c.whole(card), String(card))
      finds.check('it says how many of how many', /used \d+\/12/.test(c.words(card).join(' ')), c.words(card).join(' | '))
      await p.keep('card')
    }),
    of('small-price-check-bits', 90, 'A check past the limit is not sent, and the window says when it may be; a group with nothing ticked asks for a tick.', 'The colour of the tick box is only in the pictures.', async (c, finds, ctx) => {
      const { p } = ctx
      const files = ctx.game === 1 ? ['rare-belt-catalysed', 'rare-eldritch', 'rare-fractured', 'rare-murderous-eye-jewel', 'rare-onyx-amulet-anointed', 'rare-ring-fractured', 'rare-shield-fractured-res', 'rare-sword-ele-chaos', 'rare-viridian-jewel', 'rare-body-armour-es', 'rare-body-armour-ar-ev-es', 'unique-headhunter', 'unique-dawnbreaker', 'unique-watchers-eye'].map(n => `items/${n}.txt`)
        : ['RareAmuletInstilled', 'RareBlazonCrestShield', 'RareFlail', 'RareFocus', 'RareGoldenTarge', 'RareGraspingMail', 'RareTalisman', 'RareTrap', 'RareWithImplicit', 'CharmQuality', 'SvalinnTowerShield', 'UniqueRelic', 'UniqueItem', 'UniqueVariantRing'].map(n => `poe2/${n}.txt`)
      for (const f of files) {
        if (await c.check(f) !== 'window') { await c.rest(); continue }
        if (p.place(O, 'search')) await p.tap(O, 'search')
        await sleep(250)
        if (f !== files.at(-1)) await c.rest()
      }
      finds.check('past it the window counts down until it may ask again', await p.at(O, 'trade-wait'), c.word(/^failed/)?.[0])
      await p.keep('waiting')
      const at = p.session.log.filter(l => /app: asked: .*\/search\//.test(l)).map(l => parseFloat(l)).filter(Number.isFinite)
      const most = Math.max(0, ...at.map(t => at.filter(o => o >= t && o < t + 60).length))
      finds.check('never more than 12 in a minute', most <= 12, `${most} of ${at.length}`)
      await c.rest()
      await c.window(c.of('weapon'))
      await p.tap(O, 'new-group')
      await c.quiet()
      for (const n of [1, 2, 3]) { await p.keep(`group-${n}`); await sleep(200) }
      await p.key('Escape')
      await c.quiet()
      finds.check('Escape shuts its menu, not the window', p.place(O, 'close'))
    }),
  ]
}
/** Signed in as nobody real, with PoE 2's stash sync on: both ask only the made-up trade site. */
const signedIn = kept => {
  put(path.join(kept, 'woke-personal/account.json'), { account: 'MadeUp#0001' })
  const file = path.join(kept, 'apt-data/woke-app.json'), had = fs.existsSync(file) ? JSON.parse(fs.readFileSync(file, 'utf8')) : {}
  put(file, { ...had, stashReader: true, stashReaderChosen: true, stashSignedIn: true, poe2StashSync: true, poe2StashExclude: [], poe2StashExcludeChosen: true })
}
const sync = {
  name: 'price-check-sync', page: true, games: [2], start: 60000,
  // Signed in as someone who doesn't exist, told only to saved answers (crates/signin/tests/made_up.rs).
  open: open(() => ({ env: { WOKE_SAVED_LIMIT: '12:300:60', WOKE_SAVED_ACCOUNT: 'MadeUp#0001' }, before: signedIn, change: c => { settings(c); wants(c, WORTH, { poe2View: 'stash' }) } })),
  parts: [
    of('undo-after-exclude', 150, "Exclude on the trade allowance's card leaves that kind out of the stash sync, and Undo brings it back.", 'The account and what it lists are made up.', async (c, finds, ctx, s) => {
      const { p } = ctx, kept = () => JSON.parse(fs.readFileSync(path.join(s.kept, 'apt-data/woke-app.json'), 'utf8')).poe2StashExclude ?? []
      const synced = () => p.session.log.filter(l => /app: asked: .*\/search\/.*"account":/.test(l)).length
      await mustWindow(p, WORTH, 'net worth')
      // Another button once it has read something.
      await tapIn(p, WORTH, await spot(p, WORTH, 'sync-tabs', 1500) ? 'sync-tabs' : 'refresh')
      // A third of the limit is the sync's: there it waits.
      if (!finds.check('the stash sync searches', await p.wait(() => synced() >= 4, 40000, 300), `${synced()} searches: ${wordsIn(p, windowOf(p, WORTH)).join(' ').slice(0, 200)}`)) return
      await p.overlay(false)
      // Three checks bring it past half, where the bar shows.
      for (const f of ['RareRingResLife', 'RareBuckler', 'MagicItem']) { await c.rest(); await c.window(`poe2/${f}.txt`); await c.search() }
      const card = await p.wait(async () => {
        const bar = p.place(O, 'allowance')
        if (!bar) { await sleep(1000); return null }
        await c.away()
        await p.act(`move ${middle(bar).map(Math.round).join(' ')}`)
        return await p.wait(() => c.names(/^exclude-/).length && p.place(O, 'allowance-card'), 1500)
      }, 20000, 200)
      if (!finds.check('the card has the sync, with Exclude', card, c.names(/allowance|clude/).join(' '))) return
      const name = c.names(/^exclude-(?!top)/)[0] ?? 'exclude-top'
      const before = kept().length
      await p.keep('card')
      await p.tap(O, name)
      finds.check('Exclude is kept', await p.wait(() => kept().length === before + 1, 4000), JSON.stringify(kept()))
      const key = kept().at(-1)
      if (!finds.check('with an Undo', await p.at(O, 'note-undo'))) return
      await p.keep('excluded')
      await p.tap(O, 'note-undo')
      finds.check('Undo brings it back', await p.wait(() => kept().length === before && !kept().includes(key), 4000), JSON.stringify(kept()))
    }, { app: true })
  ]
}
/** Something Net worth has to show: the site signs nobody in here, and without it the window only asks for that. */
const worth = (kept, game) => {
  const league = LEAGUE[game - 1], now = Date.now()
  const orb = { name: '', typeLine: 'Divine Orb', baseType: 'Divine Orb', frameType: 5, stack: 34, icon: '' }
  if (game === 2) {
    // A stash read an hour ago, its tab picked: before the first read Net worth shows no allowance.
    const sync = path.join(kept, `woke-personal-poe2/poe2-stash/${league}`), account = 'MadeUp#0001'
    put(`${sync}.json`, { version: 1, league, account, items: [{ id: 'b', category: 'currency', tab: 'Sell', x: 0, y: 0, ...orb }], listedAt: now - 3600e3, listed: 1, readAt: now - 3600e3 })
    put(`${sync}.tabs.json`, { version: 1, league, account, out: [], known: ['Sell'] })
  }
  if (game === 2) return put(path.join(kept, `woke-personal-poe2/sales/${league}.json`), { version: 1, league, readAt: now - 3600e3, sales: [{ id: 'a', at: now - 7200e3, ...orb, stack: 1, price: { amount: 90, currency: 'exalted' } }] })
  leaveReads(kept, league)
  const file = path.join(kept, `woke-personal/stash/${league}.json`), stash = JSON.parse(fs.readFileSync(file, 'utf8'))
  stash.tabs[0].items = [orb]
  put(file, stash)
}
const tools = {
  name: 'price-check-tools', page: true, start: 60000,
  open: open(ctx => ({
    // The searches of the last ten minutes count, not only the last second's.
    env: { WOKE_SAVED_LIMIT: '100:600:60' },
    before: kept => { signedIn(kept); worth(kept, ctx.game); fs.mkdirSync(gameFolder(kept, ctx.game), { recursive: true }) },
    // Tools a player has had for a while: without them the check offers no bookmark and its menus no Watch.
    change: c => { settings(c); withFilter(c); wants(c, SEARCHES, { entries: [], poe2: { entries: [] } }); wants(c, WORTH); wants(c, MARKET, { view: 'watchlist', period: '24h', minChaos: 5, typeFilter: '', watchlist: [] }) }
  })),
  parts: [
    of('craft-button', 60, "Craft on a rare's window opens the Craft tool with that item in it.", null, async (c, finds, ctx) => {
      const { p } = ctx, base = ctx.game === 1 ? /two-stone ring/i : /gold ring/i
      await c.window(c.of('ring'))
      if (!finds.check('the button is there', p.place(O, 'craft'), c.names(/./).join(' '))) return
      await p.tap(O, 'craft')
      if (!finds.check('Craft opens', await p.at(O, CRAFT, 10000))) return
      const its = () => { const w = p.place(O, CRAFT), card = w && p.inside(O, w, 'card'); return card ? wordsIn(p, card).join(' | ') : '' }
      finds.check('with the item in it', await p.wait(() => base.test(its()), 8000, 200), its() || c.names(/./).join(' '))
      await p.keep('craft')
    }, { app: true }),
    of('save-search', 90, 'The bookmark saves the search under a name, and Trade searches has it.', null, async (c, finds, ctx, s) => {
      const { p } = ctx, name = 'made up search'
      await c.window(c.of('rare'))
      await c.search()
      if (!finds.check('the bookmark is there', p.place(O, 'save-search'))) return
      await p.tap(O, 'save-search')
      if (!finds.check('it opens a box', await p.at(O, 'save-box'))) return
      await p.key('Ctrl+A')
      await p.act(`type ${name}`)
      finds.check('the box holds the name typed', await p.wait(() => c.word(name), 2000), c.words(p.place(O, 'save-box') ?? [0, 0, 0, 0]).join(' / '))
      await p.keep('box')
      await p.key('Enter')
      finds.check('Enter saves and shuts it', await p.gone(O, 'save-box'))
      await c.quiet()
      await p.keep('saved')
      const list = () => { try { const t = widget(JSON.parse(fs.readFileSync(path.join(s.kept, 'apt-data/config.json'), 'utf8')), SEARCHES); return (ctx.game === 2 ? t?.poe2 : t)?.entries } catch { return null } }
      finds.check('the settings have it', await p.wait(() => list()?.some(e => e.name === name), 5000), `saved: ${JSON.stringify(list()?.map(e => e.name))}`)
      await c.rest()
      await mustWindow(p, SEARCHES, 'trade searches')
      finds.check('Trade searches has it', await p.wait(() => says(p, SEARCHES, name), 8000, 200), wordsIn(p, windowOf(p, SEARCHES)).join(', '))
      await p.keep('trade-searches')
      await shutWindow(p, SEARCHES)
    }, { app: true }),
    of('shared-trade-limit', 120, "Net worth's trade allowance counts the price check's searches.", "That nothing goes past the limit is in small-price-check-bits.", async (c, finds, ctx) => {
      const { p } = ctx
      const files = ctx.game === 1 ? ['rare-ring', 'rare-belt-catalysed', 'rare-body-armour-es', 'rare-eldritch', 'rare-fractured', 'magic-ring', 'rare-jewel-cobalt', 'rare-viridian-jewel'].map(n => `items/${n}.txt`)
        : ['RareRingResLife', 'RareItem', 'RareBuckler', 'MagicItem', 'RareRubyJewel', 'RareSpear', 'RareFlail', 'RareFocus'].map(n => `poe2/${n}.txt`)
      let made = 0
      for (const f of files) { await c.window(f); if (await c.search()) made++; await c.rest() }
      finds.check('eight checks searched', made === files.length, String(made))
      await mustWindow(p, WORTH, 'net worth')
      const used = () => { const b = p.inside(O, windowOf(p, WORTH), 'allowance-search'); return b ? wordsIn(p, b).join(' ') : null }
      const count = t => Number(/(\d+)\s*\//.exec(t ?? '')?.[1] ?? -1)
      const said = await p.wait(() => { const t = used(); return count(t) >= made && t }, 10000, 300) || used()
      if (!finds.check('Net worth shows the allowance', said, wordsIn(p, windowOf(p, WORTH)).join(' ').slice(0, 300))) return
      finds.check("and counts the price check's searches", count(said) >= made, said)
      await p.keep('net-worth')
    }, { app: true }),
    of('wiki-in-item-info', 60, "Wiki on an item's menu opens the wiki inside the overlay.", 'What the wiki says: nothing of the internet is asked.', async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(c.of('ring'))
      const at = c.word(UNIQUES[ctx.game - 1][0])
      if (!finds.check('a unique is named beside the check', at)) return
      await c.right(at[1])
      await p.tap(O, 'Wiki')
      const site = await p.wait(() => WIKI.test(pageOf(p) ?? '') && pageOf(p), 10000, 200)
      finds.check('its wiki page opens in the overlay', site, String(pageOf(p)))
      finds.check("of that unique", site && decodeURIComponent(site).replace(/[_+]/g, ' ').includes(UNIQUES[ctx.game - 1][0]), site)
      await p.keep('wiki')
      await shutOwn(p, INFO)
    }, { app: true }),
    of('ctrl-w', 90, "Ctrl + W shuts the price check and the filter's window, goes back to the game from a tool, and the game gets no key.", null, async (c, finds, ctx) => {
      const { p } = ctx
      const none = async what => { const got = await p.got(); finds.check(`${what}: the game got no Ctrl + W`, !got.includes('W'), got) }
      await c.window(c.of('rare'))
      // Its keyboard: a click on its title.
      await p.click(middle(p.place(O, 'name') ?? p.place(O, 'bar')))
      await p.got()
      await p.key('Ctrl+W')
      finds.check('it shuts the price check', await p.gone(O, 'close'))
      await none('the price check')
      await p.key('Alt+Shift+F')
      if (finds.check("the filter's window opens", await p.at(O, 'loot-filter', 8000))) {
        await c.quiet()
        await p.got()
        await p.key('Ctrl+W')
        finds.check("it shuts the filter's window", await p.gone(O, 'loot-filter'))
        await none("the filter's window")
      }
      // The game has just come to the front: its hotkeys are there a moment later.
      await sleep(400)
      await mustWindow(p, SEARCHES, 'trade searches')
      await must(p, CRAFT, 'craft')
      await p.got()
      await p.key('Ctrl+W')
      finds.check('from a tool it goes back to the game', await p.wait(() => p.front(), 3000))
      finds.check('with no tool left over it', await p.wait(async () => !p.place(O, CRAFT) && !p.tools().length && !windowOf(p, SEARCHES), 3000), [...p.tools(), ...[SEARCHES, CRAFT].filter(t => p.place(O, t))].join(', '))
      await none('a tool')
      await p.overlay(true)
      finds.check('with the overlay Trade searches is there again, and Craft, not pinned, stays shut', await p.wait(() => windowOf(p, SEARCHES), 3000) && !p.place(O, CRAFT), [...p.tools(), ...[SEARCHES, CRAFT].filter(t => p.place(O, t))].join(', '))
      await shutWindow(p, SEARCHES)
      await p.overlay(false)
    }, { app: true }),
    of('uniques-by-name/search', 60, "A unique picked in Ctrl + Space is checked, without an item copied.", null, async (c, finds, ctx) => {
      const { p } = ctx, name = ctx.game === 1 ? 'Headhunter' : 'Andvarius'
      await openSearch(p, name.toLowerCase())
      if (!finds.check('it finds the unique', await p.wait(() => searchRow(p, name), 8000), searchSays(p).slice(0, 300))) return
      await p.keep('search')
      c.mark()
      const on = await pressIn(p, 'check')
      if (!finds.check('Price check opens the check', await p.at(O, 'close', 8000), `pressed at ${on}: ${p.session.log.slice(c.from).filter(l => !/overlay where/.test(l)).slice(-6).join(' | ') || 'nothing in the log'}`)) return
      const q = await c.search()
      finds.check('of that unique', q?.query?.name === name, JSON.stringify(q?.query ?? null)?.slice(0, 200))
      finds.check('nothing went unread', !p.session.log.slice(c.from).some(l => /not priced:/.test(l)))
      await p.keep('check')
    }, { app: true, covers: [] }),
    of('travel-and-whispers/whisper', 60, 'Whisper on a bulk listing types one line into the game: Enter, the whisper, Enter.', null, async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(c.of('divine'))
      if (!p.place(O, 'bulk-each-0')) await p.tap(O, 'search')
      const at = await p.wait(() => c.names(/^bulk-whisper-/)[0], 8000)
      if (!finds.check('a bulk listing has Whisper', at)) return
      // Pinned, or it goes away as the game comes to the front.
      await p.key('Ctrl+P')
      await p.got()
      await p.tap(O, at)
      let got = ''
      await p.wait(async () => { got += ` ${await p.got()}`; return /paste.*Esc/.test(got) }, 4000, 200)
      // After it, as today: the chat opened once more brings back the line before.
      finds.check('the game got Enter, the whisper, Enter, and its last chat back', /^\s*(click )?Enter .*paste\[@SellerChar Hi, .*a made-up whisper\] Enter\s+Enter Up Up Esc\s*$/.test(got), got)
      finds.check('it says so', await p.wait(() => c.word(/^Whispered /), 1500), c.word(/^Seller$/)?.[0])
      await p.keep('whispered')
      // Again, and another program comes to the front right after the click.
      await sleep(1500)
      if (!p.place(O, 'bulk-each-0')) { await c.rest(); await c.window(c.of('divine')); await p.tap(O, 'search') }
      const once = await p.wait(() => c.names(/^bulk-whisper-/)[0], 8000)
      if (!finds.check('it has Whisper a second time', once)) return
      await p.got()
      p.mark()
      await p.tap(O, once)
      const over = await p.act('other')
      await sleep(2500)
      const beside = await p.act('other-got'), game = (await p.got()).replace('click', '').trim()
      await p.act('game')
      if (over !== 'true') throw new NotReached(`the other program's window didn't come to the front: ${over}`)
      finds.check('another program that came to the front gets no key', beside === '', beside)
      if (game) finds.unproven(`the whisper was in the game before the other program came, so nothing was held back: ${game}`)
      else finds.check('the whisper is dropped, and it says so', p.said('note: Not sent: your whisper to SellerChar'), p.session.log.slice(-5).join(' | '))
    }, { app: true }),
    of('filter-step-on-uniques', 60, "A unique's check shows the filter's step for it, and resting on it says why.", null, async (c, finds, ctx) => {
      const { p } = ctx
      // A filter nobody ever opened has no step to show.
      await p.key('Alt+Shift+F')
      if (!await p.at(O, 'loot-filter', 8000)) throw new NotReached("the filter's window didn't open")
      await c.quiet()
      await p.key('Ctrl+W')
      await p.gone(O, 'loot-filter')
      await c.window('items/unique-bubonic-trail.txt')
      if (!finds.check('the step is there', await p.at(O, 'filter-tier', 8000), c.names(/tier$|^filter/).join(' '))) return
      await c.tells('the step', 'filter-tier', /Loot filter: \S/)
      await p.keep('step')
    }, { games: [1], app: true }),
    of('small-price-check-bits/watch', 40, "The menu of a currency's small card has no Watch, as in today's app; a divination card's has it, says so, and Market has the card.", null, async (c, finds, ctx, s) => {
      const { p } = ctx
      const menu = async item => {
        if (!finds.check(`the small card opens: ${item}`, await c.check(item) === 'card')) return false
        await c.right(p.place(O, 'instant-name'))
        return finds.check(`and its menu: ${item}`, await p.at(O, 'item-menu') && await p.at(O, 'More'), c.names(/^[A-Z]/).join(', '))
      }
      if (!await menu(c.of('divine'))) return
      finds.check("a currency's has no Watch", !p.place(O, 'Watch'))
      await p.keep('currency')
      // PoE 2 has no divination cards.
      if (ctx.game === 2) return
      await c.rest()
      if (!await menu('items/card-the-doctor.txt')) return
      if (!finds.check("a divination card's has Watch", await p.at(O, 'Watch'), c.names(/^[A-Z]/).join(', '))) return
      await p.tap(O, 'Watch')
      finds.check('it says Watching', await p.wait(() => p.said('Watching The Doctor') || c.word(/Watching The Doctor/), 3000))
      await p.keep('watching')
      const list = () => { try { return widget(JSON.parse(fs.readFileSync(path.join(s.kept, 'apt-data/config.json'), 'utf8')), MARKET)?.watchlist } catch { return null } }
      finds.check('Market has it', await p.wait(() => list()?.some(w => w.name === 'The Doctor'), 5000), JSON.stringify(list()))
    }, { app: true, covers: [] })
  ]
}
/** The rows of a check are there: what a search that fails must leave alone. */
const rows = c => c.names(/^(min|max|tick|row)[- ]/).length
const down = {
  name: 'price-check-down', page: true, start: 60000,
  open: open(() => ({ env: { WOKE_SAVED_SILENT: '/search/' } })),
  parts: [
    of('trade-site-down', 60, "While the trade site doesn't answer the window says so: Try again after 5 s, stopped at 10 s, the mods still there.", null, async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(c.of('rare'))
      const had = rows(c)
      if (!finds.check('its mods are there', had > 2, c.names(/./).slice(0, 30).join(' '))) return
      if (p.place(O, 'search')) await p.tap(O, 'search')
      const from = Date.now(), since = () => (Date.now() - from) / 1000
      await sleep(1000)
      finds.check('at 1 s it only waits', !p.place(O, 'slow-answer') && !p.place(O, 'no-answer'))
      await p.keep('1s')
      finds.check('at about 5 s Try again is there', await p.at(O, 'ask-again', 7000) && since() > 2.5 && since() < 7, `${since().toFixed(1)} s`)
      await p.keep('6s')
      if (p.place(O, 'ask-again')) await p.tap(O, 'ask-again')
      finds.check('it stops at about 10 s', await p.at(O, 'no-answer', 14000) && since() > 7 && since() < 17, `${since().toFixed(1)} s`)
      await c.quiet()
      finds.check('with Try again', p.place(O, 'try-again'))
      finds.check('and the mods still there', rows(c) === had, `${had} then ${rows(c)}`)
      await p.keep('11s')
    })
  ]
}
/** What one seller asks for three different rings, among sellers with one ring each. In the order the site has them: cheapest first. */
const THREE = [['Three#1111', 11, 'First Ring'], ['Two#2222', 12, 'Another Ring'], ['Three#1111', 13, 'Second Ring'], ['One#3333', 14, 'Other Ring'], ['Three#1111', 15, 'Third Ring']]
const COIN = ['chaos', 'exalted']
/** The trade site's answers: those five, then more sellers with one each. */
const threeOfOne = (web, game) => {
  const file = path.join(web, game === 2 ? 'poe2-trade2/fetch-gold-rings.json' : 'http/www.pathofexile.com/api/trade/fetch/_any.json')
  const one = JSON.parse(fs.readFileSync(file, 'utf8')).result[0]
  const item = game === 2 ? one.item : { ...one.item, typeLine: 'Gold Ring', baseType: 'Gold Ring', rarity: 'Rare', frameType: 2, identified: true, explicitMods: ['+40 to maximum Life'] }
  const rows = Array.from({ length: 40 }, (_, i) => THREE[i] ?? [`Single${i}#4444`, 20 + i, `Ring ${i}`])
  put(file, { result: rows.map(([who, amount, name]) => ({ ...one, item: { ...item, name }, listing: { ...one.listing, price: { ...one.listing.price, amount, currency: COIN[game - 1] }, account: { ...one.listing.account, name: who } } })) })
}
const sellers = {
  name: 'price-check-sellers', page: true, start: 60000,
  // Also a settings file from before: it still has the switch that is gone.
  open: open(() => ({ saved: threeOfOne, change: c => { settings(c); widget(c, 'price-check').collapseListings = 'app' } })),
  parts: [
    of('seller-row-opens', 90, "A seller with three different listings has one row with their count. A click shows the others, each with its own price and item, and another folds them. Bulk keeps that seller and hides those with one listing.", 'The listings are made up. How the real site answers.', async (c, finds, ctx) => {
      const { p } = ctx, coin = COIN[ctx.game - 1]
      await c.window(c.of('ring'))
      await c.list()
      /** What the rows ask, from the top. */
      const asks = () => p.places(O, 'words').filter(a => a[0].startsWith('asks ')).sort((a, b) => a[1][1] - b[1][1]).map(a => a[0].slice(5))
      const are = async (...want) => { const w = want.map(n => `${n} ${coin}`); return [await p.wait(() => { const now = asks(); return w.every((x, i) => now[i] === x) }, 4000), `wanted ${w.join(', ')}, there is ${asks().slice(0, 6).join(', ')}`] }
      const counts = () => p.places(O, 'words').filter(a => /^×/.test(a[0])).map(a => a[0]).join(' ')
      finds.check('each seller has one row, their cheapest', ...await are(11, 12, 14, 25))
      finds.check('the one with three says so, and no other has a count', counts() === '×3', counts())
      await p.keep('folded')
      await p.tap(O, 'listing-0')
      if (!finds.check('a click shows the others under it', ...await are(11, 13, 15, 12))) return
      await c.quiet()
      await c.away()
      await p.keep('open')
      for (const [i, name, who] of [[0, 'First Ring', 'Three'], [1, 'Second Ring', 'Three'], [2, 'Third Ring', 'Three'], [3, 'Another Ring', 'Two']]) {
        const t = await c.hint(`listing-${i}`)
        finds.check(`row ${i + 1} has its own item's tooltip`, t?.words.includes(`item ${name}`) && t.words.some(w => w.startsWith(`Sold by ${who}`)), `wanted ${name} of ${who}, there is ${t?.words.join(' | ')}`)
        if (i === 1) await p.keep('second-item')
      }
      await c.away()
      await p.tap(O, 'listing-0')
      finds.check('another click folds them', ...await are(11, 12, 14, 25))
      await p.tap(O, 'bulk-only')
      finds.check('Bulk keeps that seller and hides those with one listing', await p.wait(() => asks().join() === `11 ${coin}`, 6000), asks().slice(0, 6).join(', '))
      await c.quiet()
      finds.check('also with all of them loaded', asks().join() === `11 ${coin}`, asks().slice(0, 6).join(', '))
      await p.keep('bulk')
      await p.tap(O, 'listing-0')
      finds.check('the seller opens there too', ...await are(11, 13, 15))
      finds.check('and nobody else is there', asks().length === 3, asks().join(', '))
      await p.tap(O, 'bulk-only')
      finds.check('without Bulk the others are back', await p.wait(() => asks().length > 3, 4000), asks().slice(0, 6).join(', '))
    }, { covers: [] })
  ]
}
const errors = {
  name: 'price-check-errors', page: true, start: 60000,
  open: open(() => ({ saved: web => { for (const f of ['http/www.pathofexile.com/api/trade/fetch/_any.json', 'poe2-trade2/fetch-gold-rings.json']) fs.rmSync(path.join(web, f)) } })),
  parts: [
    of('search-errors', 60, "A search that fails says so with a Retry, the mods stay, and the next check works.", null, async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(c.of('rare'))
      const had = rows(c)
      if (p.place(O, 'search')) await p.tap(O, 'search')
      const said = await p.wait(() => c.word(/^failed /), 8000)
      if (!finds.check('the window says it failed', said, c.names(/./).slice(0, 30).join(' '))) return
      await c.quiet()
      finds.check('with Retry', p.place(O, 'retry'))
      finds.check('the mods are still there', had > 2 && rows(c) === had, `${had} then ${rows(c)}`)
      await p.keep('failed')
      await p.tap(O, 'retry')
      finds.check('Retry asks again', await p.wait(() => c.asked('/fetch/').length > 1 || c.asked().length > 1, 5000), String(c.asked('/fetch/').length))
      await c.rest()
      await c.window(c.of('weapon'))
      finds.check('the next key still checks', rows(c) > 2)
    })
  ]
}
/** The longest items of each game: the most rows to read, sort and draw. */
const HEAVY = [
  ['items/rare-body-armour-tiers.txt', 'items/rare-sword-ele-chaos.txt', 'items/map-rare-t16-deadly.txt', 'items/unique-impresence-fire.txt', 'items/rare-cluster-large.txt'],
  ['poe2/ItemAllTheModifierTypes.txt', 'poe2/RareTrap.txt', 'poe2/RareWaystoneT15Corrupted.txt', 'poe2/BowThreeAugments.txt', 'poe2/UniqueScreamcatcher.txt']
]
const MOST = 150
/** What the app itself takes for a check, from its line "steps:", ms: when its first picture was handed to Windows, and
 * the drawing of all of them together. Windows' own wait between two pictures is in neither. Null: no such line. */
export const drawingOf = lines => {
  const line = lines.findLast(l => l.includes('app: steps: '))
  let from = null, first = null, drawing = 0
  for (const [, what, ms] of line?.matchAll(/(render|painted) ([\d.]+)/g) ?? []) {
    if (what === 'render') from = +ms
    else if (from !== null) { first ??= +ms; drawing += ms - from; from = null }
  }
  return first === null ? null : { first, drawing: Math.round(drawing * 10) / 10 }
}
const speed = {
  name: 'price-check-speed', page: true, start: 60000,
  // As in tools/compare: nothing fades, and no search starts by itself while it's timed.
  open: open(() => ({ env: { READS: '1', WOKE_FADE: '0' }, change: c => { settings(c); c.animations = false; Object.assign(widget(c, 'price-check'), { smartInitialSearch: false, lockedInitialSearch: false }) } })),
  parts: [
    of('price-check-window/speed', 120, `The heaviest items are readable within ${MOST} ms of the key, the first check after the start too.`, "Today's app beside it: tools/compare.", async (c, finds, ctx) => {
      const { p } = ctx, { w, h } = ctx.screen, times = [], owns = []
      const black = await p.act(`scene ${w}x${h} 0,0 ${path.join(ctx.repo, 'testing/fixtures/unid-art', fs.readdirSync(path.join(ctx.repo, 'testing/fixtures/unid-art')).find(f => f.endsWith('.png')))}`)
      if (black.startsWith('none')) throw new NotReached(`the game shows no picture: ${black}`)
      for (let pass = 0; pass < 3; pass++) {
        for (const f of HEAVY[ctx.game - 1]) {
          await p.item(f)
          await p.act(`move ${Math.round(w * 0.8)} ${Math.round(h * 0.55)}`)
          await sleep(500)
          c.mark()
          const [ms, other] = (await p.act('watch 1200 Ctrl+D')).split(' ').map(Number)
          // Nothing drawn, or something else, is no time at all.
          const up = p.said('check: copied') && c.up() && other > 10000
          if (!finds.check(`${f}: it comes and is timed`, up && Number.isFinite(ms) && ms > 0, `${ms} ms, ${other} pixels`)) return
          times.push([f, pass, ms])
          // Said some pictures later.
          await p.wait(() => drawingOf(p.since()), 1000)
          owns.push([f, drawingOf(p.since())])
          await c.rest()
        }
      }
      const slow = times.toSorted((a, b) => b[2] - a[2])
      finds.check(`none takes ${MOST} ms`, slow[0][2] < MOST, slow.map(t => `${path.basename(t[0], '.txt')} ${t[2]}`).join(', '))
      fs.appendFileSync(path.join(ctx.results, 'check-times.md'), `PoE ${ctx.game}, key to readable, ms: ${times.map(t => `${path.basename(t[0], '.txt')} ${t[2]}`).join(', ')}\n\n`)
      // Beside it, never in its place: a slow screen makes the time above longer, and not these.
      fs.appendFileSync(path.join(ctx.results, 'check-times.md'), `PoE ${ctx.game}, the app's own part, ms to its first picture / all its drawing: ${owns.map(([f, o]) => `${path.basename(f, '.txt')} ${o ? `${o.first} / ${o.drawing}` : 'not said'}`).join(', ')}\n\n`)
    }, { app: true, covers: [] })
  ]
}
/** Trade searches as a player has had it a while, with one search saved in the played game: a page of this PC. */
const beside = {
  name: 'price-check-beside', page: true, start: 60000,
  open: async ctx => {
    const web = await site(), entries = [{ id: 1, name: 'Ring', url: web.url, category: '', pinned: false, tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null }]
    // Enough that fit one letter to make the list longer than its window, in a folded folder: till then one row more.
    const more = Array.from({ length: 40 }, (_, i) => ({ ...entries[0], id: 2 + i, name: `Spare ${i + 1}`, category: 'Spare' }))
    // The ready-made Levelling folder counts as added: without it here there is none.
    const list = mine => ({ levelling: true, entries: mine ? [...entries, ...more] : [], folders: mine ? [{ name: 'Spare' }] : [], closedFolders: mine ? ['Spare'] : [] })
    try {
      const s = await open(() => ({ env: { WOKE_PAGE_DONE: 'all' }, change: c => { settings(c); wants(c, SEARCHES, { anchor: { pos: 'tl', x: 4, y: 8 }, liveAlert: true, followLeague: false, ...list(ctx.game === 1), poe2: list(ctx.game === 2) }) } }))(ctx)
      const { after } = s
      s.site = web
      s.after = () => { web.shut(); after?.() }
      return s
    } catch (e) { web.shut(); throw e }
  },
  parts: [
    of('price-check-window/pinned-beside', 120, "A check that isn't pinned has the overlay to itself. Pinned, the toolbar is beside it, also when the overlay is opened again: All tools lies over the check and opens a tool, whose site takes a click, and Ctrl + W there goes back to the game. That window shut, the check and the toolbar stay. Unpinned, the toolbar goes.", 'The trade site itself: the page is one of this PC.', async (c, finds, ctx, s) => {
      const { p } = ctx, said = s.site.said
      // By what only this window has: a tool's has a cross too.
      const check = () => p.place(O, 'league'), bar = () => p.place(O, 'all-tools')
      const there = () => `check ${check()}, toolbar ${bar()}, searches ${windowOf(p, SEARCHES)}`
      const both = what => finds.check(`${what}: the check and the toolbar are there`, check() && bar(), there())
      await c.window(c.of('rare'))
      if (!finds.check("not pinned, there's no toolbar", check() && !bar(), there())) return
      await p.key('Ctrl+P')
      await p.at(O, 'all-tools')
      if (!both('pinned')) return
      await c.away()
      await p.key('Escape')
      finds.check('Escape gives the game the keyboard', await p.wait(() => p.front(), 2000))
      await p.gone(O, 'all-tools')
      finds.check('over the game the check stays, without the toolbar', check() && !bar(), there())
      if (!await p.overlay(true)) throw new NotReached("the overlay didn't open")
      await p.at(O, 'all-tools')
      await c.quiet()
      if (!both('the overlay opened again')) return
      await p.keep('toolbar')

      const without = await p.shot('before'), frame = c.frame()
      await p.tap(O, 'all-tools')
      const list = await p.at(O, 'popup')
      if (!finds.check('All tools opens', list, there())) return
      await c.quiet()
      const over = cross(list, frame), v = over[2] * over[3] > 4000 && (await p.shot('all-tools')).changed(without, over).share
      if (v === false) finds.unproven(`All tools and the check weren't at the same place: ${list}, ${frame}`)
      else finds.check('and lies over the check', v > 0.12, /* Both are dark: most of what changes is their words. */ `${Math.round(v * 100)} % of ${over} changed`)
      await p.key('Escape')
      finds.check('Escape shuts All tools', await p.gone(O, 'popup'))
      both('and nothing else')

      await mustWindow(p, SEARCHES, 'trade searches')
      both('with a tool opened from it')
      await p.keep('tool')
      await tapIn(p, SEARCHES, 'saved-1')
      const at = await spot(p, SEARCHES, 'beside', 6000)
      if (!at || !await p.wait(() => said.includes('up'), 20000)) throw new NotReached(`no page beside the saved searches: ${there()}; the page: ${said}`)
      await sleep(500)
      both('with a site beside it')
      // Where the check doesn't lie over it.
      const box = c.frame(), free = [0.5, 0.3, 0.7, 0.1, 0.9].flatMap(a => [0.6, 0.8, 0.95].map(b => [at[0] + at[2] * a, at[1] + at[3] * b])).find(q => !inBox(box, q))
      if (!free) throw new NotReached(`the check covers the page: ${box}, ${at}`)
      said.length = 0
      await p.click(free)
      if (!finds.check('a click reaches the site', await p.wait(() => said.includes('click'), 2000), String(said))) return
      both('after a click in it')
      await p.keep('site')
      await p.got()
      await p.key('Ctrl+W')
      finds.check('Ctrl + W in the site goes back to the game', await p.wait(() => p.front(), 2000))
      const got = await p.got()
      finds.check('the game got no Ctrl + W', !got.includes('W'), got)
      if (!await p.overlay(true)) throw new NotReached("the overlay didn't open")
      if (!finds.check("the tool's window shuts", await shutWindow(p, SEARCHES), there())) return
      await c.quiet()
      both('and only that')
      finds.check('the overlay still has the keyboard', !await p.front())

      await p.tap(O, 'pin')
      finds.check('unpinned, the toolbar goes and the check stays', await p.gone(O, 'all-tools') && check(), there())
      await p.key('Escape')
      finds.check('and Escape shuts it', await p.gone(O, 'league'), there())
      finds.check('the game is in front at the end', await p.wait(() => p.front(), 2000))
    }, { app: true, covers: [] }),
    of('price-check-window/alone', 120, "A check that isn't pinned hides the tool windows that are open, with a site in one. It closed, they are there as they were: the same rows of a list that was scrolled, what was typed, and the site, not loaded again. Pinned they are beside it.", 'The trade site itself: the page is one of this PC.', async (c, finds, ctx, s) => {
      const { p } = ctx, said = s.site.said
      const check = () => p.place(O, 'league'), tool = () => windowOf(p, SEARCHES)
      const there = () => `check ${check()}, toolbar ${p.place(O, 'all-tools')}, searches ${tool()}`
      const pane = () => tool() && p.inside(O, tool(), 'beside')
      /** What the window shows, and where. */
      const seen = () => JSON.stringify(p.places(O, 'words').filter(a => tool() && inBox(tool(), middle(a[1]))))
      await mustWindow(p, SEARCHES, 'trade searches')
      const top = seen()
      await tapIn(p, SEARCHES, 'saved-1')
      if (!await spot(p, SEARCHES, 'beside', 6000) || !await p.wait(() => said.includes('up'), 20000)) throw new NotReached(`no page beside the saved searches: ${there()}; the page: ${said}`)
      // A letter that fits the search opened and the spare ones.
      await tapIn(p, SEARCHES, 'filter')
      await p.key('Ctrl+A')
      await p.act('type r')
      await c.quiet()
      const list = await spot(p, SEARCHES, 'list'), typed = seen()
      if (!list || typed === top) throw new NotReached(`nothing came of typing r: ${there()}`)
      await p.act(`move ${middle(list).map(Math.round).join(' ')}`)
      for (let i = 0; i < 2; i++) await p.act('wheel -120')
      await p.act('move 5 5')
      await c.quiet()
      const was = seen()
      if (was === typed) throw new NotReached(`the list has nothing to scroll: ${was.slice(0, 600)}`)
      const [x, y] = middle(pane()), hits = () => p.act(`hits ${Math.round(x)} ${Math.round(y)}`), site = await hits()
      await p.keep('before')
      const same = async what => {
        await p.wait(() => seen() === was, 3000)
        await c.quiet()
        finds.check(`${what}: the window is as it was left`, seen() === was, `${was.slice(0, 300)} is now ${seen().slice(0, 300)}`)
        finds.check(`${what}: its site is there again`, await p.wait(async () => await hits() === site, 3000), `${await hits()}, before ${site}`)
      }
      const gone = async what => finds.check(`${what}: no tool and no site is beside the check`, await p.wait(async () => check() && !tool() && await hits() !== site, 3000), `${there()}; at the site's place: ${await hits()}`)

      if (!await p.overlay(false)) throw new NotReached("the overlay doesn't shut")
      said.length = 0
      await c.window(c.of('rare'))
      await gone('a check opened')
      await p.keep('alone')
      // The mouse's Back shuts the check and leaves the overlay.
      await p.act(`move ${middle(check()).map(Math.round).join(' ')}`)
      await p.act('back')
      if (!finds.check('Back shuts the check', await p.gone(O, 'league'), there())) return
      finds.check('the overlay is still open', !await p.front())
      await p.act('move 5 5')
      await same('the check closed')
      await p.keep('after')

      await p.overlay(false)
      await c.window(c.of('rare'))
      await gone('a second check')
      await p.key('Ctrl+P')
      finds.check('pinned, the tool and the toolbar are beside it', await p.wait(() => check() && tool() && p.place(O, 'all-tools'), 3000), there())
      await p.key('Ctrl+P')
      await gone('unpinned')
      await p.key('Escape')
      finds.check('Escape goes back to the game', await p.wait(() => p.front(), 3000) && await p.gone(O, 'league'), there())
      if (!await p.overlay(true) || !await p.wait(tool, 3000)) throw new NotReached(`the window isn't there with the overlay: ${there()}`)
      await same('the overlay opened again')
      finds.check('and the site was never loaded again', !said.includes('up'), String(said))
      const free = pane()
      await p.click([free[0] + free[2] / 2, free[1] + free[3] * 0.6])
      finds.check('a click reaches it', await p.wait(() => said.includes('click'), 2000), String(said))
      await shutWindow(p, SEARCHES)
      await p.overlay(false)
    }, { app: true, covers: [] })
  ]
}
export default [speed, window, own, limit, down, sellers, errors, sync, tools, beside]
