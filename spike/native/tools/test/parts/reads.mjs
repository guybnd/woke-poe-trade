// The on-screen reads: saved screenshots as the game, by `press reads`, with
// tools/reads/scenes.mjs's scenes and settings.
import fs from 'node:fs'
import path from 'node:path'
import { NotReached } from '../runner.mjs'
import { SCENES, TOOLS, put } from '../../reads/scenes.mjs'

const part = (id, no, which, shows) => ({
  id, covers: [], games: [no], names: SCENES[`poe${no}`].map(s => s[0]).filter(n => which.test(n)),
  get limit () { return 20000 + 25000 * this.names.length },
  proves: { shows, not: "That each mark is in the right place with the right words: the pictures of it are in files/reads-..., for a person to look at." },
  async run (s, finds) {
    let skipped = [], under = []
    for (const name of this.names) {
      const r = s.rows.shift() ?? await s.until(l => (l === null ? 'ended' : l.startsWith('{') ? s.rows.shift() : undefined))
      if (r === 'ended') { finds.check(`${name}: the test program ended before it, with ${s.code}`, false); return 'it ended' }
      if (r.read !== name) { finds.check(`${name} was up, and ${r.read} was read`, false); return 'out of step' }
      if (r.skipped) { skipped.push(`${name}, ${r.skipped}`); continue }
      const saw = JSON.stringify(r)
      if (!finds.check(`${name}: marks show`, r.marks != null && r.changed > 40, saw)) continue
      // The solver's icon comes to the dock with Watch, as in today's app: that row is counted apart.
      if (r.moved != null) finds.check(`${name}: read again, the marks stay the same${r.under ? `, but for ${r.under} under the dock's icons` : ''}`, r.moved <= 40, saw)
      if (r.under) under.push(`${name}, ${r.under}`)
      finds.check(`${name}: they go`, r.cleared, saw)
    }
    if (skipped.length === this.names.length) throw new NotReached(`the pictures are bigger than the screen: ${skipped.join('; ')}`)
    if (skipped.length) finds.unproven(`not all were played, the picture is bigger than the screen: ${skipped.join('; ')}`)
    if (under.length && !skipped.length) finds.unproven(`marks lie under the dock's icons, so they weren't compared there: ${under.join('; ')}`)
    return 'rested'
  }
})

export default [{
  name: 'reads', start: 60000,
  open: async (ctx, parts) => {
    const kept = ctx.folder(ctx.name), title = `Woke reads ${ctx.game}`, list = path.join(kept, 'scenes.txt'), items = path.join(kept, 'items')
    const mine = parts.flatMap(p => p.names)
    fs.mkdirSync(items)
    fs.writeFileSync(list, SCENES[`poe${ctx.game}`].filter(s => mine.includes(s[0])).map(([name, png, ...more]) => [name, path.join(ctx.repo, 'testing/fixtures/screens', `${png}.png`), ...more].join('\t')).join('\n'))
    ctx.settings(kept, ctx.game, c => put(c, TOOLS[`poe${ctx.game}`]))
    const s = ctx.start({
      run: 'reads', kept, program: ctx.tool('examples/press'), app: ['--log', '--offline', '--title', title],
      args: app => [title, items, path.join(kept, 'shots'), 'reads', '20000', '--', ...app],
      env: { READS: list, PRESS_PASSES: '1', WOKE_FADE: '0' }
    })
    s.rows = []
    ctx.opened(s)
    s.until(l => { if (l?.startsWith('{')) try { s.rows.push(JSON.parse(l)) } catch {} return l === null ? null : undefined })
    if (await s.until(l => (l === null ? 'ended' : l.startsWith('screen ') ? 'up' : undefined)) === 'ended') throw new Error('the stand-in game never came up')
    return s
  },
  parts: [
    part('essence-marks', 1, /^essence/, 'Essence scan: marks show on five saved screenshots, stay when read again, and go.'),
    part('tree-marks', 1, /^(passive|atlas)/, "A build's marks on the passive tree and an atlas strategy's on the atlas."),
    part('runes-marks', 2, /./, 'Expedition Solver on saved screenshots: combinations, rumours, the map and the island panel.')
  ]
}]
