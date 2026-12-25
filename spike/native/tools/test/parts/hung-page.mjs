// A site in one of our windows that is stuck: its script runs on and on. The app's own windows answer all the while,
// so the game has to have everything back at the rescue key, and the site is as before once it is done.
import { NotReached } from '../runner.mjs'
import { middle, part, start } from '../player.mjs'
import { sleep } from '../session.mjs'
import { LIB, siteIn, withSite } from './library-window.mjs'
import { windowOf } from './trades-read.mjs'

const RESCUE = 'Ctrl+Shift+Alt+Space'
const FOR = 7000

/** A site with the keyboard in it, and where it is. The tests of this part have their own. */
async function onSite (p, ctx) {
  const page = await withSite(p, ctx.game), at = siteIn(await p.shot('stuck-site'))
  if (!at) throw new NotReached("the site isn't drawn")
  await p.click(middle(at))
  if (!await p.wait(() => page.said.includes('click'), 2000)) throw new NotReached("the site had no click, so the keyboard isn't in it")
  return { page, at }
}

const stuck = part('hung-page', 60, "A site in one of our windows is stuck for 7 s, with the keyboard in it: the rescue key gives the game its front back, and a click where the site was and a chat key are the game's meanwhile. Once the site answers nothing opens over the game, and the overlay's key brings the window back.", "With the keyboard in the stuck site the overlay's own key may come to nothing, for the site is asked about it: the rescue key isn't. The site is a made-up page at its own address.", async (p, finds, ctx) => {
  const { page, at } = await (ctx.onSite ?? onSite)(p, ctx)
  if (await p.front()) throw new NotReached("the overlay isn't in front to begin with")
  await p.got()
  let over = false
  const busy = page.js(`(() => { const end = Date.now() + ${FOR}; while (Date.now() < end); return 'done' })()`).then(v => { over = true; return v })
  await sleep(300)
  const from = Date.now()
  await p.key(RESCUE)
  const back = await p.wait(() => p.front(), 1500, 20)
  finds.check('the rescue key gives the game its front back', back, `${Date.now() - from} ms`)
  await p.got()
  await p.click(middle(at))
  await sleep(150)
  const click = await p.got()
  finds.check("a click where the site was is the game's", click.split(' ').includes('click'), click)
  await p.key('F5')
  await sleep(700)
  const line = await p.got()
  finds.check('a chat key types in the game, once', line.split('paste[/hideout]').length === 2, line)
  finds.check('the game still has the front', await p.front())
  // Else nothing of the above says anything.
  if (over) throw new NotReached('the site was done before the keys were')
  if (await busy !== 'done') throw new Error("the site didn't go on")
  let rose = false
  for (const end = Date.now() + 1500; Date.now() < end;) { if (!await p.front()) rose = true; await sleep(30) }
  finds.check('nothing opens over the game once the site answers', !rose)
  finds.check("the overlay's key opens it again", await p.overlay(true))
  finds.check('with the window in it', await p.wait(() => !!windowOf(p, LIB), 3000))
  page.shut()
}, { covers: [] })

export default [{
  name: 'hung-page', page: true, start: 60000, parts: [stuck],
  open: start(ctx => ({ run: 'tools', title: `Woke hung page ${ctx.game}`, saved: true }))
}]
