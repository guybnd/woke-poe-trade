// A tool's page that is stuck: its script runs on and on. The app's own windows answer all the while, so the
// game has to have everything back at the rescue key, and the page is as before once it is done.
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'

const LIB = 'woke-regex-library', NAME = 'regex library', RESCUE = 'Ctrl+Shift+Alt+Space'
const FOR = 7000

const stuck = part('hung-page', 60, "A tool's page is stuck for 7 s: the rescue key gives the game its front back, and a click where the tool was and a chat key are the game's meanwhile. Once the page answers nothing opens over the game, and the overlay's key brings the tool back.", "With the keyboard in the stuck page the overlay's own key may come to nothing, for the page is asked about it: the rescue key isn't.", async (p, finds) => {
  await p.must(LIB, NAME)
  const at = await p.box('.w-surface', LIB)
  if (!at) throw new NotReached(`${NAME} has no place on the page`)
  await p.press('input', LIB)
  if (await p.front()) throw new NotReached("the overlay isn't in front to begin with")
  await p.got()
  let over = false
  const busy = p.js(`(() => { const end = Date.now() + ${FOR}; while (Date.now() < end); return 'done' })()`).then(v => { over = true; return v })
  await sleep(300)
  const from = Date.now()
  await p.key(RESCUE)
  const back = await p.wait(() => p.front(), 1500, 20)
  finds.check('the rescue key gives the game its front back', back, `${Date.now() - from} ms`)
  await p.got()
  await p.click(middle(at))
  await sleep(150)
  const click = await p.got()
  finds.check("a click where the tool was is the game's", click.split(' ').includes('click'), click)
  await p.key('F5')
  await sleep(700)
  const line = await p.got()
  finds.check('a chat key types in the game, once', line.split('paste[/hideout]').length === 2, line)
  finds.check('the game still has the front', await p.front())
  // Else nothing of the above says anything.
  if (over) throw new NotReached('the page was done before the keys were')
  if (await busy !== 'done') throw new Error("the page didn't go on")
  let rose = false
  for (const end = Date.now() + 1500; Date.now() < end;) { if (!await p.front()) rose = true; await sleep(30) }
  finds.check('nothing opens over the game once the page answers', !rose)
  finds.check("the overlay's key opens it again", await p.overlay(true))
  finds.check('with the tool in it', await p.wait(() => p.shows(LIB), 3000))
}, { covers: [] })

export default [{
  name: 'hung-page', page: true, start: 60000, parts: [stuck],
  open: start(ctx => ({ run: 'tools', title: `Woke hung page ${ctx.game}`, saved: true }))
}]
