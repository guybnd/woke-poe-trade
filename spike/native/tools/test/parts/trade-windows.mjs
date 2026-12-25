// Trades and Trade searches, drawn by the app itself: the offers in the card over the game and in the window, the
// sales log, an item's menu while the game has the keyboard, and the saved searches with a page beside them.
// The offers are made up, and so is every page: the real trade site is never asked, with --live neither.
import { NotReached } from '../runner.mjs'
import { middle, part, player } from '../player.mjs'
import { site } from '../site.mjs'
import { sleep } from '../session.mjs'
import { O, SEARCHES, SOLD, TRADES, cardOf, chat, inBox, menuLine, mustWindow, nextOf, noted, offerOf, offersIn, openCard, openWindow, pressStep, says, shutWindow, spot, tapIn, whisper, windowOf, wordsIn } from './trades-read.mjs'
import { LIB, moveWindow, withSite } from './library-window.mjs'
import { wants } from './windows.mjs'

const show = v => JSON.stringify(v), names = (p, box) => inBox(p, box).map(a => a[0]).join(', ') || 'nothing'
const right = (p, at) => p.act(`right ${middle(at).map(Math.round).join(' ')}`)
const hover = (p, at) => p.act(`move ${middle(at).map(Math.round).join(' ')}`)
const step = async (p, who, box) => nextOf(offerOf(p, who, box))
/** The menu that is up: an item's, or a row's. */
const menuBox = p => p.place(O, 'menu') ?? p.place(O, 'item-menu')

const offers = part('trades-window', 330, 'Whispers that come with every window shut are in the card and in the window, with their buyer, item and price. Invite, Trade and Thanks write one line each. A trade is in the log once with its price, can be removed, and comes back with Undo. One that was dismissed is in History. All of it is there after the window was shut and after a restart.', 'The game is a stand-in: nobody is invited. Whether the real game takes the lines.', async (p, finds, ctx, s) => {
  const g = ctx.game, [a, b] = ['Window_buyer', 'Window_second'], unit = g === 1 ? 'c' : 'ex'
  const win = (q = p) => windowOf(q, TRADES)
  await p.got()
  s.lines(whisper(g, a), whisper(g, b))
  if (!finds.check('both whispers are on the card, with no window opened', await openCard(p) && await p.wait(() => offerOf(p, a) && offerOf(p, b), 4000), show(offersIn(p, cardOf(p)).map(o => o.words)))) return
  await p.keep('trades-card')
  await mustWindow(p, TRADES, 'trades')
  await p.wait(() => offerOf(p, a, win()) && offerOf(p, b, win()), 3000)
  for (const who of [a, b]) {
    const o = offerOf(p, who, win())
    finds.check(`the window has ${who} once, with item and price`, o?.listed === 1 && o.words.some(w => w.includes(SOLD[g].name)) && o.words.includes(`5 ${unit}`), show(o?.words))
  }
  await p.keep('trades-offers')

  // The first who came is on top and shows its steps.
  finds.check('Invite is next', await step(p, a, win()) === 'invite', show(offerOf(p, a, win())))
  await p.got()
  const press = async (word, line, then) => {
    if (!win()) await mustWindow(p, TRADES, 'trades')
    if (!offerOf(p, a, win())) throw new NotReached(`${a} isn't in the window: ${names(p, win())}`)
    await pressStep(p, word, offerOf(p, a, win()).at)
    await sleep(1500)
    const { lines, clicks, got } = await chat(p)
    finds.check(`${word} in the window writes "${line}" once`, show(lines) === show([line]), got || 'nothing')
    finds.check(`the click on ${word} doesn't reach the game`, !clicks, got)
    await openWindow(p, TRADES, 'trades')
    if (then) finds.check(`after ${word}, ${then} is next`, await p.wait(async () => await step(p, a, win()) === then.toLowerCase(), 3000), show(offerOf(p, a, win())))
  }
  await press('Invite', `/invite ${a}`, 'Trade')
  s.lines(`: ${a} has joined the area.`)
  finds.check('the buyer is seen to be here', await p.wait(() => offerOf(p, a, win())?.here, 3000), show(offerOf(p, a, win())))
  await press('Trade', `/tradewith ${a}`)
  s.lines(': Trade accepted.')
  finds.check('the accepted trade moves it on to Thanks', await p.wait(async () => await step(p, a, win()) === 'thanks', 3000), show(offerOf(p, a, win())))
  await press('Thanks', `@${a} Thanks, have fun!`)
  s.lines(`: ${a} has left the area.`)

  // The other one is dismissed, brought back by Undo, and dismissed again.
  const second = () => offerOf(p, b, win())
  if (!await p.wait(() => Object.keys(second()?.steps ?? {}).length, 3000)) await p.click(middle(p.inside(O, second().at, 'item') ?? second().at))
  const dismiss = async () => {
    const at = await p.wait(() => second() && p.inside(O, second().at, 'dismiss'), 3000)
    if (!at) throw new NotReached(`no way to dismiss ${b}: ${names(p, win())}`)
    await p.click(middle(at))
    return p.wait(() => second() && !Object.keys(second().steps).length, 3000)
  }
  finds.check('a click dismisses the other', await dismiss(), show(second()))
  await p.tap(O, 'note-undo')
  finds.check('Undo brings it back', await p.wait(() => Object.keys(second()?.steps ?? {}).length, 3000), show(second()))
  finds.check('and it can be dismissed again', await dismiss(), show(second()))
  const dismissed = Date.now()

  await tapIn(p, TRADES, 'tab-Log')
  const sales = (q = p) => inBox(q, win(q)).filter(x => x[0].startsWith('sale-')).map(([, at]) => ({ at, words: wordsIn(q, at) }))
  const sums = (q = p) => Object.fromEntries(['Today', 'League net', 'Sold', 'Spent'].map(n => [n, wordsIn(q, q.inside(O, win(q), n) ?? undefined)[0] ?? null]))
  finds.check('the log has the trade once, with its price', await p.wait(() => sales().length === 1, 4000) && [a, `+5 ${unit}`].every(w => sales()[0].words.includes(w)) && sales()[0].words.some(w => w.includes(SOLD[g].name)), show(sales().map(x => x.words)))
  const had = sums()
  finds.check('its sums are those of that trade', /^\+.*[1-9]/.test(had.Today ?? '') && had.Today === had['League net'] && had.Today === `+${had.Sold}` && /^0\b/.test(had.Spent ?? ''), show(had))
  await p.keep('trades-log')
  if (sales().length === 1) {
    const [x, y, , h] = sales()[0].at
    await right(p, [x + 10, y, 20, h])
    await menuLine(p, () => menuBox(p), 'Remove from the log')
    finds.check('a trade is removed by its menu', await p.wait(() => !sales().length && spotNow(p, 'no-sales'), 3000), show(sales().map(x => x.words)))
    finds.check('and with it its part of the sums', !/[1-9]/.test(sums().Today ?? '') || !sums().Today, show(sums()))
    await p.tap(O, 'note-undo')
    finds.check('Undo puts it and the sums back', await p.wait(() => sales().length === 1 && show(sums()) === show(had), 3000), show([sales().map(x => x.words), sums()]))
  }

  finds.check('the window shuts by its own button', await shutWindow(p, TRADES))
  if (!finds.check('and opens again', await openWindow(p, TRADES, 'trades'))) return
  finds.check('still on the log, with the trade', await p.wait(() => sales().length === 1, 3000), names(p, win()))
  await tapIn(p, TRADES, 'tab-Offers')
  // An offer that ended stays in its place for a minute and a half.
  const fold = await spot(p, TRADES, 'history', Math.max(5000, 100_000 - (Date.now() - dismissed)))
  if (!finds.check('the dismissed one goes to History', fold && !second(), names(p, win()))) return
  await tapIn(p, TRADES, 'history')
  finds.check('History opens, with it and not with the one that traded', await p.wait(() => second(), 3000) && !offerOf(p, a, win()), show(offersIn(p, win()).map(o => o.words)))
  await p.keep('trades-history')
  await p.overlay(false)
  // What was picked is written a moment later.
  await sleep(2000)

  const p2 = await ctx.again()
  if (!finds.check('after a restart the window opens', await openWindow(p2, TRADES, 'trades'))) return
  await tapIn(p2, TRADES, 'tab-Offers')
  finds.check('after a restart History is still open, with the same one', await p2.wait(() => offerOf(p2, b, win(p2)), 5000) && offerOf(p2, b, win(p2)).listed === 1, names(p2, win(p2)))
  await tapIn(p2, TRADES, 'tab-Log')
  finds.check('and the log has its trade, with the same sums', await p2.wait(() => sales(p2).length === 1 && show(sums(p2)) === show(had), 5000), show([sales(p2).map(x => x.words), sums(p2)]))
  await shutWindow(p2, TRADES)
}, { covers: [] })
const spotNow = (p, name) => { const w = windowOf(p, TRADES); return w && p.inside(O, w, name) }

const menu = part('trades-item-menu', 90, "While the game has the keyboard, a right-click on an item in the offers' card opens the item's menu there. A click in it does what it says, the game stays in front and gets neither click, and its keys go on to it.", "What Price, Trade and Wiki open: that is the price check's own test.", async (p, finds, ctx, s) => {
  const g = ctx.game, who = 'Menu_buyer', before = 'Woke test words'
  s.lines(whisper(g, who))
  await openCard(p)
  const o = await p.wait(() => offerOf(p, who), 3000), item = o && p.inside(O, o.at, 'item')
  if (!item) throw new NotReached(`no item in ${who}'s offer: ${names(p, cardOf(p))}`)
  await p.got()
  if (await p.act(`clip ${before}`) !== 'true') throw new NotReached("the clipboard can't be set")
  await right(p, item)
  if (!finds.check("the item's menu opens", await p.wait(() => menuBox(p) && p.inside(O, menuBox(p), 'Copy'), 3000), names(p, menuBox(p) ?? cardOf(p)))) return
  finds.check('it has all it has elsewhere', ['Price', 'Trade', 'Wiki', 'Copy'].every(n => p.inside(O, menuBox(p), n)), names(p, menuBox(p)))
  finds.check('the game is still in front', await p.front())
  await p.keep('item-menu')
  await p.click(middle(p.inside(O, menuBox(p), 'Copy')))
  finds.check('Copy copies its name', await p.wait(async () => (await p.act('clip')).includes(SOLD[g].name), 2000), await p.act('clip'))
  const got = await p.got()
  finds.check('the game got no click of it', !/click|right|wheel/.test(got), got)
  await p.key('K')
  await sleep(300)
  const keys = await p.got()
  finds.check('a key pressed after goes to the game', keys.includes('K') && await p.front(), keys || 'nothing')
  await p.act('move 5 5')
}, { covers: [] })

const typing = part('trade-searches-window', 150, 'The saved searches of the game are listed, and typing leaves those that fit. A click opens one beside the list. What is typed after a click in the page reaches only the page, and after a click in the filter only the list. Escape in the page goes back to the game. Close shuts the page and leaves the list.', "The trade site itself: the page is one of this PC. A real search stays for a player's own session.", async (p, finds, ctx, s) => {
  const row = id => { const w = windowOf(p, SEARCHES); return w && p.inside(O, w, `saved-${id}`) }, said = s.site.said
  await mustWindow(p, SEARCHES, 'trade searches')
  if (!finds.check('the three searches are listed', await p.wait(() => row(1) && row(2) && row(3), 4000), names(p, windowOf(p, SEARCHES)))) return
  finds.check('and none of the other game', !says(p, SEARCHES, 'Of the other game'), wordsIn(p, windowOf(p, SEARCHES)).join(', '))
  await p.keep('searches')
  await tapIn(p, SEARCHES, 'filter')
  await p.act('type belt')
  finds.check('typing leaves the one that fits', await p.wait(() => row(2) && !row(1) && !row(3), 3000), names(p, windowOf(p, SEARCHES)))
  await p.key('Ctrl+A'); await p.key('Delete')
  finds.check('and without it all are back', await p.wait(() => row(1) && row(2) && row(3), 3000), names(p, windowOf(p, SEARCHES)))

  said.length = 0
  const alone = windowOf(p, SEARCHES)
  await tapIn(p, SEARCHES, 'saved-1')
  if (!finds.check('a click opens the page beside the list', await spot(p, SEARCHES, 'beside', 6000) && await p.wait(() => said.includes('up'), 12000), `${names(p, windowOf(p, SEARCHES))}; the page: ${show(said)}`)) return
  finds.check('the window is as much wider, and the list still there', windowOf(p, SEARCHES)[2] > alone[2] * 1.2 && row(1) && row(3), show([alone, windowOf(p, SEARCHES)]))
  await sleep(1500)
  await p.keep('searches-beside')
  const page = () => p.inside(O, windowOf(p, SEARCHES), 'beside')
  const inPage = async () => { const [x, y, w, h] = page(); await p.click([x + w / 2, y + h * 0.6]); await sleep(500) }
  const keys = () => said.filter(l => l.startsWith('key ')).map(l => l.slice(4))
  await inPage()
  finds.check('a click in the page reaches it', said.includes('click'), show(said))
  await p.act('type belt')
  finds.check('typing there reaches the page', await p.wait(() => show(keys()) === show(['KeyB', 'KeyE', 'KeyL', 'KeyT']), 3000), show(keys()))
  finds.check('and not the filter', row(1) && row(3), names(p, windowOf(p, SEARCHES)))
  said.length = 0
  await tapIn(p, SEARCHES, 'filter')
  await p.act('type belt')
  finds.check('typing in the list filters again', await p.wait(() => row(2) && !row(1) && !row(3), 3000), names(p, windowOf(p, SEARCHES)))
  // What it hears, it says over the network: a while later on a busy PC.
  await sleep(1000)
  finds.check('and the page hears none of it', !said.length, show(said))
  await p.key('Ctrl+A'); await p.key('Delete')
  await p.wait(() => row(1) && row(3), 3000)

  await inPage()
  finds.check('the overlay has the keyboard', !await p.front())
  await p.key('Escape')
  finds.check('Escape in the page goes back to the game', await p.wait(() => p.front(), 3000))
  finds.check('the window opens again with its page', await openWindow(p, SEARCHES, 'trade searches') && await spot(p, SEARCHES, 'beside', 4000), names(p, windowOf(p, SEARCHES)))
  await tapIn(p, SEARCHES, 'site-close')
  finds.check('Close shuts the page', await p.wait(() => !page(), 3000), names(p, windowOf(p, SEARCHES)))
  finds.check('and leaves the list, as wide as before', row(1) && Math.abs(windowOf(p, SEARCHES)[2] - alone[2]) < 8, show([alone, windowOf(p, SEARCHES)]))
  finds.check('the window shuts', await shutWindow(p, SEARCHES))
}, { covers: [] })

/** What a player without any tool of the tools' page has: nothing starts it before a window shows a site. */
export const ENDS = 20
const alone = part('site-without-the-page', 150, "With nothing that needs the tools' page and the overlay opened first, a saved search still shows its page beside the list: clicks and typing reach it. The overlay's key and Escape in it go back to the game, whose clicks it leaves alone then, and Ctrl + W shuts its window. Some time after that the browser ends.", "The trade site itself: the page is one of this PC. That the browser stays 5 minutes for a player: here 20 s.", async (p, finds, ctx, s) => {
  const said = s.site.said, there = async () => { try { return (await p.pages()).length > 0 } catch { return false } }
  if (!s.log.some(l => l.includes('app: tools: '))) throw new NotReached('the app says nothing of the page: a build from before PAGE-NEEDS.md')
  finds.check('the app finds nothing that needs the page', s.log.some(l => l.includes('tools: nothing needs the page with no tool open')), s.log.filter(l => l.includes('needed with no tool open')).at(-1))
  await mustWindow(p, SEARCHES, 'trade searches')
  await sleep(3000)
  finds.check('with the overlay up and the list there, no browser runs', !await there() && !said.length)
  const page = () => { const w = windowOf(p, SEARCHES); return w && p.inside(O, w, 'beside') }
  let at = null
  const inPage = async () => { at = page(); if (!at) throw new NotReached(`no page beside the list: ${names(p, windowOf(p, SEARCHES))}`); said.length = 0; await p.click([at[0] + at[2] / 2, at[1] + at[3] * 0.6]); return p.wait(() => said.includes('click'), 2000) }
  const back = async () => await openWindow(p, SEARCHES, 'trade searches') && await spot(p, SEARCHES, 'beside', 4000)
  p.mark()
  await tapIn(p, SEARCHES, 'saved-1')
  const clicked = Date.now()
  if (!finds.check('a click opens the page beside the list', await spot(p, SEARCHES, 'beside', 6000) && await p.wait(() => said.includes('up'), 20000), `${names(p, windowOf(p, SEARCHES))}; the page: ${show(said)}`)) return
  // From no browser at all to a site that runs: its start and the site, nothing of ours in between.
  finds.check('soon after the click', Date.now() - clicked < 5000, `${Date.now() - clicked} ms`)
  finds.check("without today's page", p.said("tools: a window for sites opens, without today's page"), p.since().filter(l => l.includes('tools: ')).join(' | '))
  let all
  const inBrowser = async () => all = await p.pages().then(all => all.filter(t => t.type === 'page').map(t => t.url), () => [])
  const byItself = async () => (await inBrowser()).length === 1 && all[0].startsWith(s.site.url)
  finds.check('and with no empty page beside it', await byItself(), show(all))
  // After the browser's own first rest, which is when it once went out of sight.
  await sleep(3000)
  await p.keep('beside')
  if (!finds.check('a click in it reaches it', await inPage(), show(said))) return
  await p.act('type belt')
  const keys = () => said.filter(l => l.startsWith('key ')).map(l => l.slice(4))
  finds.check('and so does what is typed', await p.wait(() => show(keys()) === show(['KeyB', 'KeyE', 'KeyL', 'KeyT']), 3000), show(keys()))

  await p.key('Shift+Space')
  finds.check("the overlay's key in it goes back to the game", await p.wait(() => p.front(), 3000))
  await sleep(500)
  said.length = 0
  await p.got()
  await p.click([at[0] + at[2] / 2, at[1] + at[3] * 0.6])
  await sleep(700)
  const got = await p.got()
  finds.check('where it was, a click is the game\'s', /click/.test(got) && !said.length, `the game got "${got}", the page ${show(said)}`)
  finds.check('the overlay opened again, it is there and takes clicks', await back() && await inPage(), show(said))
  await p.key('Escape')
  finds.check('Escape in it goes back to the game', await p.wait(() => p.front(), 3000))
  // More than once: the overlay goes to the top each time, and the browser's window has to follow it.
  let times = 0
  while (times < 3 && await back() && await inPage()) { times++; if (!await p.overlay(false)) throw new NotReached("the overlay doesn't shut") }
  if (!finds.check('and so it is three times more', times === 3, `${times} times, then the page heard ${show(said)}`)) return
  if (!await back()) throw new NotReached('the page is not there to be closed')
  await tapIn(p, SEARCHES, 'site-close')
  // The next one doesn't wait for a browser: what a player closes to look at another.
  await p.wait(async () => show(await inBrowser()) === show(['about:blank']), 10000, 300)
  await sleep(2000)
  finds.check('its page closed, an empty one keeps the browser', show(await inBrowser()) === show(['about:blank']), show(all))
  said.length = 0
  p.mark()
  await tapIn(p, SEARCHES, 'saved-1')
  finds.check('and asked for again it comes back', await p.wait(() => said.includes('up'), 20000) && await spot(p, SEARCHES, 'beside', 2000) && await inPage(), show(said))
  finds.check('in the same browser, and by itself again', !p.said('its browser is up') && await p.wait(byItself, 5000, 300), `${show(all)}; ${p.since().filter(l => l.includes('its browser is up')).join(' / ')}`)
  if (!await inPage()) throw new NotReached('the page is not there for Ctrl + W')
  p.mark()
  await p.key('Ctrl+W')
  finds.check('Ctrl + W in it shuts its window', await p.gone(O, SEARCHES))
  await p.overlay(false)
  finds.check('some time after, the browser ends', await p.wait(async () => p.said('tools: nothing needs the page any more, it ends') && !await there(), (ENDS + 20) * 1000, 300), p.since().filter(l => l.includes('tools: ')).slice(-4).join(' / '))
}, { covers: [] })
const crashes = part('site-keeps-crashing', 120, "A site's page beside a list that crashes loads again by itself, twice. After a third time in a row it isn't asked for any more: its place says that the page didn't load, and Try again brings it back.", 'A crash by the page itself: here the browser is told to end it.', async (p, finds, ctx, s) => {
  const said = s.site.said, up = () => p.wait(() => said.includes('up'), 15000), lines = () => p.since().filter(l => l.includes('ended by itself')).join(' / ')
  const click = async () => { const at = await spot(p, SEARCHES, 'beside', 3000); if (!at) return false; said.length = 0; await p.click([at[0] + at[2] / 2, at[1] + at[3] * 0.6]); return !!await p.wait(() => said.includes('click'), 3000) }
  const crash = async () => {
    const t = (await p.pages().catch(() => [])).find(t => t.type === 'page' && t.url.startsWith(s.site.url))
    if (!t) throw new NotReached('the browser has no page of the site')
    said.length = 0
    const ws = new WebSocket(t.webSocketDebuggerUrl)
    await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = () => reject(new NotReached("the site's page can't be told to crash")) })
    ws.send(JSON.stringify({ id: 1, method: 'Page.crash' }))
    await sleep(500)
    ws.close()
  }
  await mustWindow(p, SEARCHES, 'trade searches')
  await tapIn(p, SEARCHES, 'saved-1')
  if (!await spot(p, SEARCHES, 'beside', 6000) || !await up() || !await click()) throw new NotReached(`the page never came up beside the list: ${show(said)}`)
  p.mark()
  for (const nth of ['once', 'twice']) {
    await crash()
    if (!finds.check(`crashed ${nth}, it loads again by itself, and takes clicks`, await up() && await click(), `${show(said)}; ${lines() || 'the app said nothing of it'}`)) return
  }
  await crash()
  await sleep(4000)
  finds.check('the third time it is not asked for again', !said.length && p.said('again and again: it is closed'), `${show(said)}; ${lines()}`)
  const again = await spot(p, SEARCHES, 'site-again', 3000)
  await p.keep('crashed')
  if (!finds.check("its place says so, with a button", again, names(p, windowOf(p, SEARCHES)))) return
  await tapIn(p, SEARCHES, 'site-again')
  finds.check('which brings it back, and it takes clicks', await up() && await click(), show(said))
}, { covers: [] })
const under = part('site-ends-overlay-up', 180, "The tools' browser ends though the overlay is left open: some time after a saved search's page was closed, and opening or shutting the overlay in between doesn't make it later. A page that is open holds it. Asked for again right then, the page comes back. When its window was shut from inside the page, the overlay keeps the keyboard as the browser goes.", 'That a sign-in, a live search or a page with unsaved work holds it. For a player it is 5 minutes: here 20 s.', async (p, finds, ctx, s) => {
  const said = s.site.said, ENDED = 'tools: nothing needs the page any more, it ends', ended = () => p.said(ENDED)
  const there = async () => { try { return (await p.pages()).length > 0 } catch { return false } }
  const last = () => p.since().filter(l => l.includes('tools: ')).slice(-4).join(' / ') || 'the app said nothing of it'
  if (!s.log.some(l => l.includes('tools: nothing needs the page with no tool open'))) throw new NotReached('something needs the page with no tool open')
  const click = async () => { const w = windowOf(p, SEARCHES), at = w && p.inside(O, w, 'beside'); if (!at) return false; said.length = 0; await p.click([at[0] + at[2] / 2, at[1] + at[3] * 0.6]); return !!await p.wait(() => said.includes('click'), 2000) }
  const opens = async () => { said.length = 0; await tapIn(p, SEARCHES, 'saved-1'); return !!await spot(p, SEARCHES, 'beside', 6000) && !!await p.wait(() => said.includes('up'), 20000) }
  await mustWindow(p, SEARCHES, 'trade searches')
  if (!await opens()) throw new NotReached(`the page never came up beside the list: ${show(said)}`)

  p.mark()
  await sleep((ENDS + 8) * 1000)
  if (!finds.check('while its page is open, the browser stays', !ended() && await click(), last())) return

  // Shut and opened half way: were that a use, it would end 10 s later than it may.
  p.mark()
  await tapIn(p, SEARCHES, 'site-close')
  const from = Date.now(), took = () => (Date.now() - from) / 1000
  await sleep(ENDS * 400)
  if (!await p.overlay(false)) throw new NotReached("the overlay doesn't shut")
  await sleep(1000)
  if (!await openWindow(p, SEARCHES, 'trade searches')) throw new NotReached("the list doesn't open again")
  const on = await p.wait(ended, (ENDS + 6) * 1000 - (Date.now() - from), 100), after = took()
  finds.check('the page closed and the overlay left open, the browser ends in time', on && after > ENDS - 1, on ? `after ${after.toFixed(1)} s` : `not in ${after.toFixed(1)} s; ${last()}`)
  if (!on) return
  finds.check('the overlay is still open', !await p.front() && !!windowOf(p, SEARCHES), names(p))
  finds.check('asked for right then, the page comes back', await opens() && await click(), `${names(p, windowOf(p, SEARCHES))}; the page: ${show(said)}`)

  // Its window shut from inside: the keyboard was on the browser.
  const [x, y, w, h] = p.inside(O, windowOf(p, SEARCHES), 'beside')
  p.mark()
  await p.key('Ctrl+W')
  if (!await p.gone(O, SEARCHES)) throw new NotReached("Ctrl + W in the page doesn't shut its window")
  if (!finds.check('its window shut from inside the page, it ends too', await p.wait(async () => ended() && !await there(), (ENDS + 8) * 1000, 300), last())) return
  await sleep(1000)
  finds.check('the overlay still has the keyboard', !await p.front())
  await p.got()
  await p.key('Escape')
  finds.check('Escape goes back to the game, once', await p.wait(() => p.front(), 3000) && !/Escape/.test(await p.got()))
  await p.click([x + w / 2, y + h * 0.6])
  await sleep(300)
  const got = await p.got()
  finds.check('and a click is the game\'s', /click/.test(got), got || 'it got nothing')
}, { covers: [] })

const signed = part('trade-site-alone', 80, "A saved search at the trade site shows its page beside the list, with no browser running before: the time from the click is in the results. Only the trade site's own browser starts for it, the page fills its pane, also when the window is dragged and made smaller, and a click reaches it.", 'The trade site itself: a page of this PC has its place, without a login.', async (p, finds, ctx, s) => {
  const said = s.site.said, pages = async () => { try { return (await p.pages()).filter(t => t.type === 'page').map(t => t.url) } catch { return [] } }
  await mustWindow(p, SEARCHES, 'trade searches')
  await sleep(3000)
  finds.check('no browser runs before', !(await pages()).length && !said.length, show(said))
  p.mark()
  await tapIn(p, SEARCHES, 'saved-1')
  const clicked = Date.now()
  if (!finds.check('a click opens the page beside the list', await p.wait(() => said.includes('up'), 20000) && await spot(p, SEARCHES, 'beside', 2000), `${names(p, windowOf(p, SEARCHES))}; the page: ${show(said)}`)) return
  finds.check('soon after the click', Date.now() - clicked < 5000, `${Date.now() - clicked} ms`)
  finds.check('in the browser that has the login', p.said('the trade site in a tool: its browser is up'), p.since().filter(l => /trade site|tools: /.test(l)).join(' | '))
  await sleep(2000)
  await p.keep('trade-site')
  const all = await pages()
  finds.check('and no other browser started for it', all.length === 1 && all[0].startsWith(s.site.url) && !p.said('tools: its browser is up'), show(all))
  const [x, y, w, h] = p.inside(O, windowOf(p, SEARCHES), 'beside')
  await p.click([x + w / 2, y + h * 0.6])
  finds.check('a click in it reaches it', await p.wait(() => said.includes('click'), 2000), show(said))
  // Too small, or beside its pane, it still has the middle.
  const fills = async name => {
    const [x, y, w, h] = p.inside(O, windowOf(p, SEARCHES), 'beside'), on = []
    for (const at of [[x + 16, y + h * 0.1], [x + w - 24, y + h - 24]]) { said.length = 0; await p.click(at); on.push(!!await p.wait(() => said.includes('click'), 2000)) }
    finds.check(name, on.every(Boolean), `a click near its top left ${on[0] ? 'reaches' : 'misses'} it, one near its bottom right ${on[1] ? 'reaches' : 'misses'} it`)
  }
  await fills('and it fills its pane')
  const was = windowOf(p, SEARCHES), now = await moveWindow(p, SEARCHES, was[0] + ctx.screen.w * 0.02, was[1] + ctx.screen.h * 0.1)
  if (show(now) === show(was)) throw new NotReached("the window doesn't move")
  await fills('it goes along with its window')
  await p.act(`drag ${[now[0] + now[2] - 5, now[1] + now[3] - 5, now[0] + now[2] - 205, now[1] + now[3] - 105].map(Math.round).join(' ')}`)
  await sleep(600)
  if (windowOf(p, SEARCHES)[2] > now[2] - 100) throw new NotReached("the window doesn't get smaller by its corner")
  await fills('and gets smaller with it')
  await p.keep('trade-site-smaller')
  let times = 0
  for (; times < 3; times++) {
    if (!await p.overlay(false)) throw new NotReached("the overlay doesn't shut")
    const at = await openWindow(p, SEARCHES, 'trade searches') && await spot(p, SEARCHES, 'beside', 4000)
    if (!at) break
    said.length = 0
    await p.click([at[0] + at[2] / 2, at[1] + at[3] * 0.6])
    if (!await p.wait(() => said.includes('click'), 2000)) break
  }
  finds.check('and so it does each time the overlay was shut and opened, three times', times === 3, `${times} times, then the page heard ${show(said)}`)
}, { covers: [] })
const two = part('sites-in-two-windows', 240, "Trade searches and the Regex library each have a page open. Both are there and take clicks where the other window doesn't lie over them, and again each of three times that the overlay was shut and opened. Right after a click from one page into the other the overlay's key, Escape and Ctrl + W work, also after clicks back and forth, and after one of the two windows was shut. So they do after a click back into the list.", 'Both pages are made up, and in the same browser: the trade site has its own (trade-site-alone).', async (p, finds, ctx, s) => {
  await mustWindow(p, SEARCHES, 'trade searches')
  await tapIn(p, SEARCHES, 'saved-1')
  if (!await spot(p, SEARCHES, 'beside', 6000) || !await p.wait(() => s.site.said.includes('up'), 20000)) throw new NotReached('no page beside the saved searches')
  const page = await withSite(p, ctx.game)
  try {
    // Each smaller, by its corner, and the library lower and further right: so each has a part the other doesn't cover.
    const { w: W, h: H } = ctx.screen
    const lay = async (type, x, y) => {
      const at = await moveWindow(p, type, x, y), to = [Math.min(at[2], W * 0.62), Math.min(at[3], H * 0.55)]
      await p.act(`drag ${[at[0] + at[2] - 5, at[1] + at[3] - 5, at[0] + to[0] - 5, at[1] + to[1] - 5].map(Math.round).join(' ')}`)
      await sleep(600)
      return moveWindow(p, type, x, y)
    }
    // The library was opened last and lies in front; the other's title bar shows once it is away.
    await lay(LIB, W * 0.3, H * 0.34)
    await lay(SEARCHES, W * 0.06, H * 0.06)
    const within = (b, w) => !!w && b[0] >= w[0] - 2 && b[1] >= w[1] - 2 && b[0] + b[2] <= w[0] + w[2] + 2 && b[1] + b[3] <= w[1] + w[3] + 2
    // Where they overlap, the middle of the other's page can be in this window: its own is all in it.
    const own = (type, what) => { const w = windowOf(p, type); return w && (p.places(O).find(([name, b]) => name === what && within(b, w) && (type === LIB || !within(b, windowOf(p, LIB))))?.[1] ?? null) }
    const pane = type => own(type, 'beside')
    /** A click in the page where the other's window isn't. Answers whether that page heard it, and the other didn't. */
    const free = (type, other) => {
      const at = pane(type), over = windowOf(p, other)
      if (!at || !over) return null
      const all = []
      for (const a of [0.1, 0.3, 0.5, 0.7, 0.9]) for (const b of [0.06, 0.15, 0.3, 0.5, 0.7, 0.85, 0.94]) { const c = [at[0] + at[2] * a, at[1] + at[3] * b]; if (c[0] < over[0] - 10 || c[0] > over[0] + over[2] + 10 || c[1] < over[1] - 10 || c[1] > over[1] + over[3] + 10) all.push(c) }
      if (!all.length) throw new NotReached(`one window covers the other: ${show(at)}, ${show(over)}`)
      return all[all.length >> 1]
    }
    const hears = async (type, other, mine, others) => {
      const at = free(type, other)
      if (!at) return false
      mine.length = others.length = 0
      await p.click(at)
      return !!await p.wait(() => mine.includes('click'), 2000) && !others.includes('click')
    }
    const both = async () => await hears(SEARCHES, LIB, s.site.said, page.said) && await hears(LIB, SEARCHES, page.said, s.site.said)
    if (!finds.check('a click reaches each of the two pages', await both(), `${show(s.site.said)}, ${show(page.said)}`)) return
    await p.keep('two-sites')
    let times = 0
    for (; times < 3; times++) {
      if (!await p.overlay(false)) throw new NotReached("the overlay doesn't shut")
      if (!await p.overlay(true) || !await spot(p, LIB, 'beside', 4000) || !await spot(p, SEARCHES, 'beside', 4000) || !await both()) break
    }
    finds.check('and so it does each time the overlay was shut and opened, three times', times === 3, `${times} times, then they heard ${show(s.site.said)} and ${show(page.said)}`)
    // The keyboard goes from one page to the other with the click, and the key comes right behind it.
    const back = async () => { if (!await p.overlay(true) || !await spot(p, LIB, 'beside', 4000) || !await spot(p, SEARCHES, 'beside', 4000)) throw new NotReached("the two pages aren't there again") }
    await back()
    for (const key of ['Shift+Space', 'Escape']) for (const [type, other, name] of [[LIB, SEARCHES, 'the library'], [SEARCHES, LIB, 'the saved searches']]) {
      let went = 0
      for (; went < 3; went++) {
        s.site.said.length = page.said.length = 0
        await p.click(free(other, type))
        await p.click(free(type, other))
        p.mark()
        await p.key(key)
        if (!await p.wait(() => p.front(), 2000)) break
        // Only that proves anything: both pages had the click before it.
        if (![s.site.said, page.said].every(l => l.includes('click'))) throw new NotReached(`a click missed its page: ${show(s.site.said)}, ${show(page.said)}`)
        await back()
      }
      finds.check(`${key} right after a click from the other page into that of ${name} goes back to the game`, went === 3, `${went} of 3 times; ${p.since().filter(l => !/ where |^did front/.test(l)).slice(-4).join(' / ')}`)
      if (went < 3) { await p.click([W / 2, 5]); await p.key(key); await p.wait(() => p.front(), 2000); await back() }
    }
    await p.click(free(LIB, SEARCHES))
    const box = own(SEARCHES, 'filter')
    if (!box) throw new NotReached(`no filter in the list: ${names(p)}`)
    await p.click([box[0] + box[2] * 0.3, box[1] + box[3] / 2])
    await p.key('Shift+Space')
    finds.check('and the first right after a click from a page into the list', await p.wait(() => p.front(), 2000))
    await back()
    const lines = () => p.since().filter(l => !/ where |^did front/.test(l)).slice(-4).join(' / ')
    /** The overlay's key right after `what`, with these pages having heard their clicks. */
    const goes = async (name, pages, what) => {
      s.site.said.length = page.said.length = 0
      p.mark()
      await what()
      await p.key('Shift+Space')
      const on = await p.wait(() => p.front(), 2000)
      if (!pages.every(l => l.includes('click'))) throw new NotReached(`a click missed its page: ${show(s.site.said)}, ${show(page.said)}`)
      finds.check(name, on, lines())
      // The next one starts from the game as well.
      if (!on) { await p.click([W / 2, 5]); await p.key('Shift+Space'); await p.wait(() => p.front(), 2000) }
    }
    await goes("the overlay's key works after clicks back and forth twice", [s.site.said, page.said], async () => { for (let i = 0; i < 2; i++) { await p.click(free(SEARCHES, LIB)); await p.click(free(LIB, SEARCHES)) } })
    await back()
    await goes('and with the saved searches shut while the keyboard was on the library\'s page', [page.said], async () => {
      await p.click(free(LIB, SEARCHES))
      if (!await shutWindow(p, SEARCHES)) throw new NotReached("the saved searches don't shut")
    })
    if (!await p.overlay(true) || !await spot(p, LIB, 'beside', 4000)) throw new NotReached("the library's page isn't there again")
    const whole = type => { const [x, y, w, h] = pane(type); return [x + w / 2, y + h * 0.6] }
    await goes('and after the next click in that page', [page.said], () => p.click(whole(LIB)))
    // Both once more: the list comes back with its page, or with the click on its search.
    if (!await openWindow(p, SEARCHES, 'trade searches')) throw new NotReached("the saved searches don't open again")
    if (!await spot(p, SEARCHES, 'beside', 3000)) await tapIn(p, SEARCHES, 'saved-1')
    await back()
    if (!await p.wait(both, 10000, 500)) throw new NotReached(`the two pages don't take clicks again: ${show(s.site.said)}, ${show(page.said)}`)
    await p.click(free(SEARCHES, LIB))
    await p.click(free(LIB, SEARCHES))
    await p.key('Ctrl+W')
    if (!finds.check('Ctrl + W right after a click shuts the window of the page clicked, and no other', await p.gone(O, LIB) && !!windowOf(p, SEARCHES), names(p))) return
    await goes('with the library shut from inside its page, the key still works', [], async () => {})
    if (!await p.overlay(true) || !await spot(p, SEARCHES, 'beside', 4000)) throw new NotReached("the saved searches' page isn't there again")
    await goes('and after a click in the page that is left', [s.site.said], () => p.click(whole(SEARCHES)))
  } finally { page.shut() }
}, { covers: [] })

/** The loudest the app was in that time. */
const heard = async (p, ms) => { let top = 0; for (const end = Date.now() + ms; Date.now() < end;) top = Math.max(top, +await p.act('sound 200') || 0); return top }
const live = part('alert-live-search', 120, 'A new result of a live search is counted on its icon and heard, once, with the overlay shut and its window too. Its card names it, and is seen after that. Stop ends it. One whose site can\'t be shown says that it stopped, and stays in the list.', 'Its results are a page of this PC. The real trade site is never asked.', async (p, finds, ctx, s) => {
  const g = ctx.game, icon = () => p.place('dock', 'icon trade-live'), card = () => p.place('dock', 'card trade-live'), found = SOLD[g].item
  await mustWindow(p, SEARCHES, 'trade searches')
  finds.check('no live search runs by itself', !icon() && !s.pages.said.length, show(s.pages.said))
  // A start with saved answers has no browser for the trade site (crates/signin), as on a PC where that can't start.
  await tapIn(p, SEARCHES, 'saved-10')
  finds.check("one at the trade site, whose browser can't start: it says that it stopped", await p.wait(() => noted(p).some(t => t.includes('The live search stopped')), 6000) && !icon(), `its note: ${noted(p).join(', ') || 'none'}; the window: ${wordsIn(p, windowOf(p, SEARCHES)).join(', ')}`)
  finds.check('and it is still in the list, to be opened again', await spot(p, SEARCHES, 'saved-10'), names(p, windowOf(p, SEARCHES)))
  await tapIn(p, SEARCHES, 'saved-9')
  if (!await p.wait(() => s.pages.said.includes('up'), 12000)) throw new NotReached("the page of this PC never came up beside the list")
  // What is there at first isn't new.
  await sleep(3500)
  await p.keep('live-beside')
  await shutWindow(p, SEARCHES)
  await p.overlay(false)
  if (!finds.check('its icon is there while you play', await p.wait(icon, 5000), p.places('dock').map(a => a[0]).join(', '))) return
  const sounds = await p.act('sound 300') !== 'none', quiet = sounds ? await heard(p, 1000) : 0
  s.pages.fresh.push({ id: 1, name: found, price: SOLD[g].price })
  const loud = sounds ? await heard(p, 6000) : await sleep(6000), after = sounds ? await heard(p, 4000) : 0
  if (sounds) {
    finds.check('nothing is heard before', quiet <= 2, `${quiet} of 1000`)
    finds.check('the new one is heard', loud > 2, `${loud} of 1000`)
    finds.check('and not again', after <= 2, `${after} of 1000`)
  } else finds.unproven('this PC has nothing to play sound on')
  await openCard(p, 'trade-live')
  const inCard = name => card() && p.inside(O, card(), name)
  finds.check('its card says there is a new one', await p.wait(() => inCard('new-results'), 2000), names(p, card()))
  finds.check('and names it', inCard('result-0') && wordsIn(p, card()).includes(found), wordsIn(p, card()).join(', '))
  await p.keep('live-card')
  await p.act('move 5 5')
  if (!await p.gone('dock', 'card trade-live')) throw new NotReached("the live search's card doesn't shut")
  await openCard(p, 'trade-live')
  finds.check('looked at once, it is seen', await p.wait(() => inCard('seen') && !inCard('new-results'), 2000), names(p, card()))
  await right(p, icon())
  await menuLine(p, () => p.place('dock', 'menu trade-live'), 'Stop live search')
  finds.check('Stop ends it: the icon goes', await p.wait(() => !icon(), 4000), p.places('dock').map(a => a[0]).join(', '))
  s.pages.fresh.push({ id: 2, name: found, price: SOLD[g].price })
  await sleep(3000)
  finds.check('and its page is asked no more', s.pages.fresh.length === 1, 'the page still takes new results')
  await p.act('move 5 5')
}, { covers: [] })

// ---- the starts ----

/** Both tools as a player has had them a while. `entries`: the saved searches of the played game. */
const settings = (c, game, entries, more) => {
  more?.(c)
  wants(c, TRADES, { anchor: { pos: 'tr', x: 98, y: 15 }, stepHotkey: null, busyHotkey: null, skipHotkey: null, ping: true, trackBuying: true, tab: 'offers' })
  const other = [saved(5, 'Of the other game', 'http://127.0.0.1:9/')], list = l => ({ levelling: true, entries: l })
  wants(c, SEARCHES, { anchor: { pos: 'tl', x: 4, y: 8 }, liveAlert: true, followLeague: false, ...list(game === 1 ? entries : other), poe2: list(game === 2 ? entries : other) })
}
const saved = (id, name, url) => ({ id, name, url, category: '', pinned: false, tags: [], notes: '', hotkeyOverlay: null, hotkeyExternal: null })
/** `own`: a server of this PC's page, that lives as long as the start. `more`: what the app is told of it. */
const open = (own, entries, env = {}, more = () => ({}), change) => async ctx => {
  const web = await own?.()
  try {
    const s = await player(ctx, { run: 'tools', title: `Woke trades ${ctx.game}`, saved: true, page: false, env: { ...env, ...more(web) }, change: c => settings(c, ctx.game, entries?.(web, ctx.game) ?? [], change) })
    s.lines = (...said) => ctx.logged(s.kept, ctx.game, said)
    Object.assign(s, { site: web, pages: web })
    const { after } = s
    s.after = () => { web?.shut(); after?.() }
    return s
  } catch (e) { web?.shut(); throw e }
}
/** From the list of tool-windows.mjs, which names the parts of this file too: asked for at the start only. */
const livePage = async () => (await import('./tool-windows.mjs')).pages()

const three = w => [saved(1, 'Ring', w.url), saved(2, 'Belt', `${w.url}#belt`), saved(3, 'Amulet', `${w.url}#amulet`)]
export default [
  { name: 'trade-windows', page: true, start: 60000, open: open(), parts: [offers, menu] },
  { name: 'trade-searches', page: true, start: 60000, open: open(site, three), parts: [typing] },
  { name: 'site-without-the-page', page: true, start: 60000, open: open(site, three, { WOKE_PAGE_DONE: 'all', WOKE_PAGE_ENDS: String(ENDS) }), parts: [alone, under] },
  { name: 'site-keeps-crashing', page: true, start: 60000, open: open(site, three, { WOKE_PAGE_DONE: 'all' }), parts: [crashes] },
  { name: 'trade-site-alone', page: true, start: 60000, open: open(site, three, { WOKE_PAGE_DONE: 'all' }, w => ({ WOKE_TRADE_SITE: w.url.slice(0, -1) })), parts: [signed] },
  { name: 'sites-in-two-windows', page: true, start: 60000, open: open(site, three, { WOKE_PAGE_DONE: 'all' }, undefined, c => wants(c, LIB, { anchor: undefined, wmTitle: 'Regex library' })), parts: [two] },
  { name: 'trade-live', page: true, start: 60000, open: open(livePage, (w, game) => [saved(9, 'Live one', w.url('live', '', '/live')), saved(10, 'At the trade site', `https://www.pathofexile.com/${game === 2 ? 'trade2/search/poe2' : 'trade/search'}/Standard/a/live`)]), parts: [live] }
]
