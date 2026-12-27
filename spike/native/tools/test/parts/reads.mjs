// The on-screen reads: saved screenshots as the game, by `press reads`, with
// tools/reads/scenes.mjs's scenes and settings. What each mark says is held against
// what today's app read off the same picture. Each scene is read twice, for the time
// of the first read and of a later one. What `drive` plays of them is in looks.mjs.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { SCENES, TOOLS, put } from '../../reads/scenes.mjs'
import { PRICES, drawn, golden, heard, picture, saved, time, truth } from './over.mjs'
import looks from './looks.mjs'
import tab from './tab.mjs'

const png = name => SCENES.poe1.concat(SCENES.poe2).find(s => s[0] === name)[1]
const near = (a, b, by) => Math.abs(a - b) <= by
const show = v => JSON.stringify(v)

/** The marks of one read, from the lines the app said meanwhile: the last, since prices and names come a moment after the first. */
const last = (lines, kind, ok = () => true) => lines.findLast(l => l.kind === kind && ok(l))?.is

function essence (name, lines, finds, ctx) {
  const say = last(lines, 'say', l => l.is.essence?.pins?.length)?.essence, is = truth(ctx, png(name)), told = golden(ctx, `${png(name)} (all labels)`)
  const pins = say?.pins ?? [], names = pins.map(p => p.rows.map(r => r[0]).sort())
  const want = (is.labels ?? [is.essences]).map(l => [...l].sort())
  const same = (a, b) => show([...a].sort((a, b) => show(a).localeCompare(show(b)))) === show([...b].sort((a, b) => show(a).localeCompare(show(b))))
  if (!finds.check(`${name}: a pin for each monolith, with its essences`, same(names, want), `${show(names)}, there are ${show(want)}`)) return
  finds.check(`${name}: each pin is where today's app has it`, pins.every(p => told.some(t => near(p.at[0], t.at.x, 0.004) && near(p.at[1], t.at.y, 0.004))), show(pins.map(p => p.at)))
  const prices = pins.flatMap(p => p.rows.map(r => [r[0], r[1]]))
  finds.check(`${name}: with the prices of poe.ninja`, prices.every(([n, chaos]) => chaos === PRICES[n.split(' ')[0]]) && pins.every(p => near(p.total, p.rows.reduce((n, r) => n + r[1], 0), 0.01)), show(prices))
  finds.check(`${name}: "Corrupt" only where a flagged essence is`, pins.every(p => (p.verdict.toLowerCase() === 'corrupt') === p.rows.some(r => /(Misery|Envy|Dread|Scorn)$/.test(r[0]))), show(pins.map(p => p.verdict)))
}

const GOLDEN = { island: 'runeshape-island-panel 684,961' }
function expedition (name, lines, finds, ctx) {
  const read = last(lines, 'read', l => l.is.data)?.data, say = last(lines, 'say', l => l.is.expedition)?.expedition, want = golden(ctx, GOLDEN[name] ?? png(name)).data
  if (!finds.check(`${name}: it was read, and drawn`, read && say, `${lines.length} lines about the marks`)) return
  const placed = (a, b) => ['x', 'y', 'width', 'height'].every(k => near(a[k], b[k], 0.004))
  if (want.kind === 'combos') {
    const rows = r => r.map(r => [r.text, r.keys.length])
    finds.check(`${name}: the same rows in the same order as today's app`, show(rows(read.rows)) === show(rows(want.rows)), `${show(rows(read.rows))}, today ${show(rows(want.rows))}`)
    finds.check(`${name}: the same gilded runes, at the same places`, read.rows.every((r, i) => r.keys.every((k, n) => k.cellIndex === want.rows[i]?.keys[n]?.cellIndex && placed(k.rect, want.rows[i].keys[n].rect))), show(read.rows.map(r => r.keys.map(k => k.cellIndex))))
    const keys = say.rows.flatMap(r => r.keys)
    finds.check(`${name}: each has its mark, and one is the best pick`, keys.length === want.rows.reduce((n, r) => n + r.keys.length, 0) && keys.some(k => k.top), show(keys.map(k => k.says)))
    finds.check(`${name}: rows that pay say what`, say.rows.some(r => r.pays && r.chaos > 0) && say.best > 0, show(say.rows.map(r => [r.pays?.name, r.pays?.quantity, r.chaos])))
  } else if (want.kind === 'rumours') {
    finds.check(`${name}: the same lines as today's app`, show(read.lines.map(l => l.text)) === show(want.lines.map(l => l.text)), `${show(read.lines.map(l => l.text))}, today ${show(want.lines.map(l => l.text))}`)
    finds.check(`${name}: rated, and the best starred`, say.rumours.length === want.lines.length && say.rumours.filter(Boolean).length > 1 && say.rumours[say.best], show(say))
  } else {
    finds.check(`${name}: the same island as today's app`, read.title === want.title && placed(read.rect, want.rect), `${show(read.title)}, today ${show(want.title)}`)
    finds.check(`${name}: it says how good that is`, say.map === want.title && say.rumour?.[2], show(say))
  }
}

const tree = (of, kind) => (name, lines, finds, ctx) => {
  const say = last(lines, 'say', l => l.is.trees?.[of])?.trees[of], { fit } = golden(ctx, `${png(name)} (${kind})`)
  if (!finds.check(`${name}: its marks were drawn`, say && say.rings > 0 && say.lines > 0, show(say))) return
  // In the picture's own pixels, however wide it was told.
  const k = 2560 / say.width
  finds.check(`${name}: in line with the picture`, near(say.zoom * k, fit.zoom, fit.zoom * 0.005) && near(say.ox * k, fit.ox, 8) && near(say.oy * k, fit.oy, 8), `${show(say)}, today ${show(fit)}`)
  finds.check(`${name}: it says what's left to take`, say.note.trim(), show(say.note))
}

const area = (id, no, which, facts, shows, more = {}) => {
  const names = SCENES[`poe${no}`].map(s => s[0]).filter(n => which.test(n))
  return {
    name: id, games: [no], start: 90000,
    open: async ctx => {
      const kept = ctx.folder(ctx.name), title = `Woke reads ${ctx.game}`, list = path.join(kept, 'scenes.txt'), items = path.join(kept, 'items')
      fs.mkdirSync(items)
      fs.writeFileSync(list, SCENES[`poe${ctx.game}`].filter(s => names.includes(s[0])).map(([name, png, ...more]) => [name, picture(ctx, png), ...more].join('\t')).join('\n'))
      ctx.settings(kept, ctx.game, c => put(c, TOOLS[`poe${ctx.game}`]))
      const s = ctx.start({
        run: 'reads', kept, program: ctx.tool('examples/press'), app: ['--log', '--title', title],
        args: app => [title, items, path.join(kept, 'shots'), 'reads', '20000', '--', ...app],
        env: { READS: list, PRESS_PASSES: '2', WOKE_FADE: '0', WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: '--host-resolver-rules="MAP * ~NOTFOUND , EXCLUDE 127.0.0.1"', ...saved(ctx, kept) }
      })
      s.rows = []
      let said = []
      ctx.opened(s)
      // A read's lines come before its row.
      s.until(l => {
        const h = l && heard(l)
        if (h) said.push(h)
        else if (l?.startsWith('{')) { try { s.rows.push({ ...JSON.parse(l), said }) } catch {} said = [] }
        return l === null ? null : undefined
      })
      if (await s.until(l => (l === null ? 'ended' : l.startsWith('screen ') ? 'up' : undefined)) === 'ended') throw new Error('the stand-in game never came up')
      return s
    },
    parts: [{
      id, games: [no], ...more, limit: 30000 + 2 * 25000 * names.length,
      proves: { shows, not: "Colours and looks of the marks: their pictures are in files/, for a person to look at. How long each read took is in read-times.md." },
      async run (s, finds, ctx) {
        const skipped = [], under = [], times = new Map(names.map(n => [n, []]))
        for (const pass of [0, 1]) for (const name of names) {
          const r = s.rows.shift() ?? await s.until(l => (l === null ? 'ended' : l.startsWith('{') ? s.rows.shift() : undefined))
          if (r === 'ended') { finds.check(`${name}: the test program ended before it, with ${s.code}`, false); return 'it ended' }
          if (r.read !== name) { finds.check(`${name} was up, and ${r.read} was read`, false); return 'out of step' }
          if (r.skipped) { if (!pass) skipped.push(`${name}, ${r.skipped}`); continue }
          const { said, ...told } = r, saw = show(told), nth = pass ? `${name}, the second time` : name
          if (!finds.check(`${nth}: marks show`, r.marks != null && r.changed > 40 && said.some(l => l.kind === 'say' && drawn(l.is)), saw)) continue
          times.get(name).push(r.marks, ...(pass ? [r.blink] : []))
          if (!pass) facts(name, said, finds, ctx)
          // The solver's icon comes to the dock with Watch, as in today's app: that row is counted apart.
          if (r.moved != null) finds.check(`${nth}: read again, the marks stay the same${r.under ? `, but for ${r.under} under the dock's icons` : ''}`, r.moved <= 40, saw)
          if (r.under && !pass) under.push(`${name}, ${r.under}`)
          finds.check(`${nth}: they go`, r.cleared, saw)
        }
        for (const [name, t] of times) if (t.length) time(ctx, no, name === names[0] ? `${name} (the reader starts)` : name, t)
        if (skipped.length === names.length) throw new NotReached(`the pictures are bigger than the screen: ${skipped.join('; ')}`)
        const less = [skipped.length ? `not all were played, the picture is bigger than the screen: ${skipped.join('; ')}` : '', under.length ? `marks lie under the dock's icons, so they weren't compared there: ${under.join('; ')}` : ''].filter(Boolean)
        if (less.length) finds.unproven(less.join('. '))
        return 'rested'
      }
    }]
  }
}

export default [
  area('essence-scan', 1, /^essence/, essence, 'Essence scan on five saved screenshots: every essence by name with its price, a pin at each monolith, Corrupt only where one is flagged. Read again the marks stay, and they go.'),
  area('build-on-the-tree', 1, /^passive/, tree('build', 'passive'), "A build's points on the passive tree, in line with the picture, and gone at the second press. PoE 1 only, as in today's app."),
  area('atlas-tree', 1, /^atlas/, tree('atlas', 'atlas'), "An atlas strategy's points on the atlas tree, zoomed out and in, in line with the picture, and gone at the second press."),
  area('expedition-solver', 2, /./, expedition, "Expedition Solver on five saved screenshots: the same rows, runes, rumours and islands as today's app reads, with what each pays or is worth."),
  ...looks, ...tab
]
