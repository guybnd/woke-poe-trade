// A picture of the screen with the overlay in it. None is ever taken here: this is somebody's own PC. Only
// Windows' snipping bar is opened, and shut again with Escape. See `snip` in crates/app/examples/press.rs.
// Last of all areas: a bar that stays open would turn the next click into a picture.
import { Halt, NotReached } from '../runner.mjs'
import { of, open } from './price-check.mjs'

const O = 'overlay'
/** Opens the bar and shuts it: true if it came. */
async function snip (p, finds, keys, how) {
  p.mark()
  const told = JSON.parse(await p.act(`snip ${how}`))
  if (told.no) { finds.unproven(`${keys} wasn't pressed: ${told.no}`); return false }
  // A bar that comes late would be over the next click.
  if (!told.came) throw new Halt(`Windows' snipping bar didn't come on ${keys}, or not in 8 s. In front: ${told.front || 'nothing'}. If it's open, shut it with Escape.`)
  if (!told.shut) throw new Halt("Windows' snipping bar is still open after Escape: shut it by hand. Nothing more is clicked.")
  finds.check(`${keys}: the overlay stays while the snipping bar is open`, told.before && told.during, JSON.stringify(told))
  finds.check(`${keys}: the app knows it for a snip`, p.said('a screen snip: the overlay stays'), p.session.log.slice(-4).join(' | '))
  finds.check(`${keys}: after it the overlay is still there`, told.after, JSON.stringify(told))
  finds.check(`${keys}: no picture came of it, on the clipboard or in the screenshot folders`, told.clipboard && told.files === 0, JSON.stringify(told))
  return true
}

export default [{
  name: 'screenshots', page: true, start: 60000, open: open(),
  parts: [
    of('screenshots', 90, "A price check pinned over the game stays on the screen while Windows' snipping bar is open, by Win + Shift + S and by Print Screen, and is hidden behind another program.", 'The picture itself, for none is taken here; and that it hides when another program follows straight on the snip.', async (c, finds, ctx) => {
      const { p } = ctx
      await c.window(c.of('rare'))
      await p.key('Ctrl+P')
      await c.quiet()
      await c.away()
      await p.key('Escape')
      if (!await p.wait(() => p.front(), 2000) || !c.up() || await p.act('over') !== 'true') throw new NotReached('no pinned check stands over the game')
      await snip(p, finds, 'Win + Shift + S', 'win')
      await p.wait(() => p.front(), 3000)
      const behind = await p.act('other')
      if (behind !== 'true') throw new NotReached(`the other program's window didn't come to the front: ${behind}`)
      finds.check('behind another program it is hidden', await p.wait(async () => await p.act('over') === 'false', 2000))
      finds.check('and back over the game', await p.act('game') === 'true' && await p.wait(async () => await p.act('over') === 'true', 2000))
      await snip(p, finds, 'Print Screen', 'print')
      if (!await p.wait(() => p.front(), 3000)) throw new NotReached('the game is not in front after the snip')
      await p.key('Ctrl+P')
      finds.check('the hotkeys work after it: the pin key closes the check', await p.gone(O, 'close'))
    }, { app: true })
  ]
}]
