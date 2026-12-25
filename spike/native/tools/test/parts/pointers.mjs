// The game's mouse cursors, as Windows says it shows them: over the toolbar while you play, and over a
// window of a tool with the overlay open. Drawn in crates/ui/src/cursors.rs.
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { LIB, mustLibrary } from './library-window.mjs'
import { withFilter } from './loot-filter.mjs'
import { folder } from './toolbar.mjs'
import { spot, tapIn, windowOf } from './trades-read.mjs'

/** The gold of the line round what the mouse is on, over whatever lies under it. */
const GOLD = (r, g, b) => r > 120 && r > b + 30 && g > b + 15 && r >= g

export default [{
  name: 'pointers', page: true, start: 60000,
  open: start(ctx => ({ run: 'tools', title: `Woke pointers ${ctx.game}`, saved: true, page: false, change: withFilter, before: kept => folder(kept, ctx) })),
  parts: [
    part('mouse-pointers', 90, "Windows shows the game's own mouse pointers, as big as this display has them: dark, gold over what can be clicked, two ways on a window's sides, a hand on the toolbar's handle. In a field it's Windows' text one. What the mouse is on has a gold line round it.",
      'How they look: a picture of the screen has no pointer in it.', async (p, finds, ctx) => {
        const side = Math.round(32 * ctx.screen.dpi / 96), z = ctx.screen.dpi / 96
        const move = at => p.act(`move ${at.map(Math.round).join(' ')}`)
        /** The mouse goes there once, and rests. */
        const shows = async (what, want, at) => {
          if (!at) throw new NotReached(`no place for: ${what}`)
          await move(at)
          let now = ''
          const ok = await p.wait(async () => (now = await p.act('pointer')) === want, 1500)
          finds.check(what, !!ok, `Windows shows "${now}", wanted "${want}"`)
        }
        const icon = await p.wait(() => p.place('dock', 'icon loot-filter'), 10000)
        await move([5, 5]); await sleep(300)
        const game = await p.act('pointer')
        finds.check("over the game it is the game's", /^(windows|none|another)/.test(game), game)
        await shows('dark on an icon of the toolbar', `dark ${side}`, icon && middle(icon))
        const level = await p.wait(() => p.place('overlay', 'level-2'), 3000)
        await shows('gold on a button of its card, the game in front', `gold ${side}`, level && middle(level))
        finds.check('the game is still in front', await p.front())
        await move([5, 5]); await sleep(600)

        await mustLibrary(p)
        const box = windowOf(p, LIB), [x, y, w, h] = box
        const bar = await spot(p, LIB, 'title'), close = await spot(p, LIB, 'close'), field = await spot(p, LIB, 'filter'), make = await spot(p, LIB, 'generate')
        await shows('dark on its title bar', `dark ${side}`, bar && [bar[0] + bar[2] * 0.3, bar[1] + bar[3] / 2])
        await shows('gold on its cross', `gold ${side}`, close && middle(close))
        await shows("Windows' text pointer in its field", 'windows text', field && middle(field))
        await shows('two ways across on its side', `across ${side}`, [x + w - 2 * z, y + h / 2])
        await shows('up and down on its foot', `down ${side}`, [x + w / 2, y + h - 2 * z])
        await shows("Windows' slanted one on its corner", 'windows corner', [x + w - 4 * z, y + h - 4 * z])
        await shows('a hand on the handle of the toolbar', `a hand ${side}`, (b => b && middle(b))(p.place('overlay', 'grip')))

        if (!make) throw new NotReached('no button to look at in the library')
        // A line of the screen's pixels can lie half a pixel off: the best of three.
        const line = pic => Math.max(...[-1, 0, 1].map(d => pic.share([make[0] + 6 * z, make[1] + d, make[2] - 12 * z, 1].map(Math.round), GOLD).share))
        const before = line(await p.shot('button-alone'))
        await move(middle(make)); await sleep(400)
        const after = line(await p.shot('button-under-the-mouse'))
        await p.keep('the-gold-line')
        finds.check('a gold line goes round the button under the mouse', after > 0.9, `${Math.round(before * 100)} % of its top edge was gold, ${Math.round(after * 100)} % with the mouse on it`)
        await tapIn(p, LIB, 'close')
      }, { covers: [] })
  ]
}]
