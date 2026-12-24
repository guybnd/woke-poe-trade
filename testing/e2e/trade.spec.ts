// Trades, driven by a recorded hideout session in Client.txt: the
// trade icon and its peek, one key walking a trade (one chat line per press),
// the clickable card, and the sales log feeding Sessions.
import fs from 'fs'
import path from 'path'
import type { Locator } from '@playwright/test'
import { test, expect, logFixture, openWindow, type FakeApp, type Overlay } from './harness'

// Each test boots its own overlay: the file's tests can spread over workers
// and shards (one file alone otherwise sets how short a shard can be).
test.describe.configure({ mode: 'parallel' })

const LINES = logFixture('client-logs/trade-hideout.txt')
const upTo = (text: string) => LINES.slice(0, LINES.findIndex(l => l.includes(text)) + 1)
// A worker's tests share one user data folder, and a reopened offer comes back.
const clearHistory = (userData: string) => {
  // PoE 2 keeps its own (main/src/woke/data-files.ts gameStoreName).
  for (const dir of ['woke-offer-history', 'woke-offer-history-poe2']) fs.rmSync(path.join(userData, dir), { recursive: true, force: true })
}
const TRADE = { wmType: 'woke-trade', stepHotkey: 'F3', busyHotkey: 'F4', ping: false }

test('a buyer whispers: the trade icon peeks, and one key invites, trades, thanks and kicks', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [TRADE] })
  const icon = overlay.dockIcon('trade')
  await expect(icon).toHaveCount(0)

  // Two buyers whisper (Kaltenhalt twice).
  const whispers = upTo('Kaltenhalt: Hi, I would like to buy your Headhunter')
  await overlay.log(whispers)
  await expect(icon).toBeVisible()
  await expect(overlay.shelfLines('trade')).toContainText('Kaltenhalt: Headhunter Leather Belt · 120 div')
  // The line is in the shelf: the icon itself doesn't grow.
  await expect(icon).not.toContainText('Kaltenhalt')
  await overlay.snap('trade icon peeks with the new offer')
  await overlay.log(upTo('#Spammer').slice(whispers.length))
  await expect(icon).toContainText('2')

  // F3: invite the first buyer. Each press types exactly one chat line.
  await overlay.pressHotkey('F3')
  await expect.poll(() => fakeApp.game.chat).toEqual(['/invite Kaltenhalt'])
  // They join: the next press asks to trade.
  const joined = upTo('Kaltenhalt has joined the area.')
  await overlay.log(joined.slice(upTo('#Spammer').length))
  await overlay.pressHotkey('F3')
  await expect.poll(() => fakeApp.game.chat).toEqual(['/invite Kaltenhalt', '/tradewith Kaltenhalt'])

  // The trade goes through: logged, and the key moves on to thanks, then kick.
  await overlay.log(upTo('Trade accepted.').slice(joined.length))
  const logFile = path.join(fakeApp.opts.userData, 'woke-trades', 'Testleague.json')
  await expect.poll(() => fs.existsSync(logFile) && fs.readFileSync(logFile, 'utf8')).toContain('Headhunter Leather Belt')
  await overlay.pressHotkey('F3')
  // Presses closer than half a second are ignored (the app would drop the line).
  await overlay.page.waitForTimeout(600)
  await overlay.pressHotkey('F3')
  await expect.poll(() => fakeApp.game.chat.slice(2)).toEqual(['@Kaltenhalt Thanks, have fun!', '/kick Kaltenhalt'])

  // The bulk buyer is next. Busy key answers them.
  await overlay.page.waitForTimeout(600)
  await overlay.pressHotkey('F4')
  await expect.poll(() => fakeApp.game.chat.at(-1)).toBe("@xXLeagueStartXx Busy right now, I'll invite you in a minute.")
})

test('the trade card lists offers with the stash spot, and its buttons send replies', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [TRADE] })
  await overlay.log(upTo('#Spammer'))
  await overlay.hoverDockIcon('trade')
  const icon = overlay.dockIcon('trade')
  await expect(icon).toContainText('xXLeagueStartXx', { timeout: 5000 })
  await expect(icon).toContainText('10 × Divine Orb')
  await expect(icon).toContainText('"Sale"')
  await expect(icon).toContainText('left 3, top 5')
  await overlay.snap('trade card with two offers')

  // tr-steps: the steps as a path, the next one lit with the key; replies are chips.
  const top = icon.locator('[data-offer="Kaltenhalt"]')
  await expect(top.locator('[data-reply="invite"]')).toHaveAttribute('data-step-state', 'now')
  await expect(top.locator('[data-step-state="now"] kbd')).toHaveText('F3')
  await expect(top.locator('[data-reply="trade"]')).toHaveAttribute('data-step-state', 'todo')
  for (const r of ['busy', 'still', 'sold']) await expect(top.locator(`[data-reply="${r}"]`)).toHaveClass(/w-chip/)

  // The card's buttons (clickable once the mouse rests on it).
  await icon.locator('[data-reply="invite"]').first().click()
  await expect.poll(() => fakeApp.game.chat).toEqual(['/invite Kaltenhalt'])
  // Invite is done: ticked, and Trade is the lit step now. Invite can still be sent again.
  await expect(top.locator('[data-reply="invite"]')).toHaveAttribute('data-step-state', 'done')
  await expect(top.locator('[data-reply="invite"] i.fa-check')).toBeVisible()
  await expect(top.locator('[data-reply="trade"]')).toHaveAttribute('data-step-state', 'now')
  await overlay.snap('trade card, steps as a path')
  // Open the bulk buyer's row and tell them it's sold.
  await icon.locator('[data-offer="xXLeagueStartXx"] button').first().click()
  await overlay.page.waitForTimeout(600)
  await icon.locator('[data-offer="xXLeagueStartXx"] [data-reply="sold"]').click()
  await expect.poll(() => fakeApp.game.chat.at(-1)).toBe('@xXLeagueStartXx Sorry, 10 × Divine Orb is already sold.')
})

// Clicks that land while another program is in front: the app drops their
// lines by itself and tells Trades.
async function whileAway (overlay: Overlay, fakeApp: FakeApp, clicks: Locator[]) {
  for (const c of clicks) await expect(c).toBeVisible()
  // A reply right after another is ignored.
  await overlay.page.waitForTimeout(600)
  fakeApp.focusGame(false)
  for (const c of clicks) {
    await c.evaluate((el: HTMLElement) => { el.click() })
    await overlay.page.waitForTimeout(600)
  }
  fakeApp.focusGame(true)
  await overlay.hoverDockIcon('trade')
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`a line the game didn't take leaves its step to do (${game})`, async ({ overlay, fakeApp }) => {
    await overlay.boot({ game, widgets: [TRADE] })
    const whisper = '2026/11/04 21:40:00 1 2 [INFO Client 1] @From Kaltenhalt: Hi, I would like to buy your Tabula Rasa Simple Robe listed for 5 chaos in Standard (stash tab "Sale"; position: left 1, top 1)'
    await overlay.log([game === 'poe2' ? whisper.replace('Tabula Rasa Simple Robe listed for 5 chaos', 'Tabula Rasa Garment listed for 5 exalted') : whisper])
    await overlay.hoverDockIcon('trade')
    const row = overlay.dockIcon('trade').locator('[data-offer="Kaltenhalt"]')
    const invite = row.locator('[data-reply="invite"]')
    const sent = fakeApp.game.chat.length
    await whileAway(overlay, fakeApp, [invite])
    await expect(row.locator('[data-unsent]')).toBeVisible()
    await expect(invite).toHaveAttribute('data-step-state', 'now')
    await overlay.snap(`trade card, a line that wasn't sent (${game})`)
    // Nothing goes out by itself once the game is back; a click sends it.
    await overlay.page.waitForTimeout(700)
    expect(fakeApp.game.chat.length).toBe(sent)
    await invite.click()
    await expect.poll(() => fakeApp.game.chat.slice(sent)).toEqual(['/invite Kaltenhalt'])
    await expect(row.locator('[data-unsent]')).toHaveCount(0)
    // Another tool's line is no news here, even the very same words.
    fakeApp.sendToOverlay({ name: 'MAIN->CLIENT::woke-event', payload: { topic: 'chat-dropped', data: { text: '/invite Kaltenhalt' } } } as never)
    await overlay.page.waitForTimeout(300)
    await expect(invite).toHaveAttribute('data-step-state', 'done')
    // One that closed the offer: it's open again, and out of the history.
    await whileAway(overlay, fakeApp, [row.locator('[data-reply="sold"]')])
    await expect(row.locator('[data-unsent]')).toBeVisible()
    await expect(row.locator('[data-reply="trade"]')).toHaveAttribute('data-step-state', 'now')
    const histories = () => ['woke-offer-history', 'woke-offer-history-poe2'].map(d => path.join(fakeApp.opts.userData, d))
      .filter(d => fs.existsSync(d)).flatMap(d => fs.readdirSync(d).map(f => fs.readFileSync(path.join(d, f), 'utf8'))).join()
    await expect.poll(histories).not.toContain('Kaltenhalt')
    // The offer moved on by itself: nothing left to say.
    await overlay.log(['2026/11/04 21:41:00 1 2 [INFO Client 1] : Kaltenhalt has joined the area.'])
    await expect(row.locator('[data-unsent]')).toHaveCount(0)
  })
}

for (const game of ['poe1', 'poe2'] as const) {
  test(`an early step the game didn't take isn't ticked when a later one goes out (${game})`, async ({ overlay, fakeApp }) => {
    await overlay.boot({ game, widgets: [TRADE] })
    const whisper = '2026/11/04 21:40:00 1 2 [INFO Client 1] @From Kaltenhalt: Hi, I would like to buy your Tabula Rasa Simple Robe listed for 5 chaos in Standard (stash tab "Sale"; position: left 1, top 1)'
    await overlay.log([game === 'poe2' ? whisper.replace('Tabula Rasa Simple Robe listed for 5 chaos', 'Tabula Rasa Garment listed for 5 exalted') : whisper])
    await overlay.hoverDockIcon('trade')
    const row = overlay.dockIcon('trade').locator('[data-offer="Kaltenhalt"]')
    const step = (id: string) => row.locator(`[data-reply="${id}"]`)
    const sent = fakeApp.game.chat.length
    await whileAway(overlay, fakeApp, [step('invite')])
    await step('trade').click()
    await expect.poll(() => fakeApp.game.chat.slice(sent)).toEqual(['/tradewith Kaltenhalt'])
    await expect(step('invite')).toHaveAttribute('data-step-state', 'missed')
    await expect(step('trade')).toHaveAttribute('data-step-state', 'done')
    await expect(step('thanks')).toHaveAttribute('data-step-state', 'now')
    await overlay.snap(`trade card, an early step that was not sent (${game})`)
    // It can still be sent, and nothing else moves.
    await overlay.page.waitForTimeout(600)
    await step('invite').click()
    await expect.poll(() => fakeApp.game.chat.slice(sent)).toEqual(['/tradewith Kaltenhalt', '/invite Kaltenhalt'])
    await expect(step('invite')).toHaveAttribute('data-step-state', 'done')
    await expect(step('thanks')).toHaveAttribute('data-step-state', 'now')
  })
}

test('two lines on their way when the game never comes: both steps are taken back, folded rows say so', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [TRADE] })
  await overlay.log(upTo('#Spammer'))
  await overlay.hoverDockIcon('trade')
  const row = overlay.dockIcon('trade').locator('[data-offer="Kaltenhalt"]')
  const invite = row.locator('[data-reply="invite"]')
  await whileAway(overlay, fakeApp, [invite, invite])
  await expect(invite).toHaveAttribute('data-step-state', 'now')
  await expect(row.locator('[data-status="unsent"]')).toBeVisible()
  // Folded, the row still says it.
  await row.locator('button').first().click()
  await expect(invite).toHaveCount(0)
  await expect(row.locator('[data-status="unsent"]')).toHaveAttribute('title', 'not sent')
  await overlay.snap('trade card, folded row that was not sent')
})

test('replies on their way together all go out, in the order clicked', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [TRADE] })
  const sent = fakeApp.game.chat.length
  // As when their wait for the game ends at the same moment.
  await overlay.page.evaluate(async () => {
    const ws = new WebSocket(`ws://${location.host}/events`)
    await new Promise(resolve => { ws.onopen = resolve })
    for (const text of ['/invite Kaltenhalt', '/tradewith Kaltenhalt', '/kick Kaltenhalt']) {
      ws.send(JSON.stringify({ name: 'CLIENT->MAIN::user-action', payload: { action: 'paste-in-chat', text, immediate: true, id: text } }))
    }
  })
  await expect.poll(() => fakeApp.game.chat.slice(sent)).toEqual(['/invite Kaltenhalt', '/tradewith Kaltenhalt', '/kick Kaltenhalt'])
})

test('offers close on click, show the next step on hover, and a dismissed one can be reopened', async ({ overlay, fakeApp }) => {
  await overlay.boot({ widgets: [TRADE] })
  await overlay.log(upTo('#Spammer'))
  await overlay.hoverDockIcon('trade')
  const icon = overlay.dockIcon('trade')
  const row = icon.locator('[data-offer="Kaltenhalt"]')
  const dismiss = row.locator('[data-reply="dismiss"]')
  await expect(dismiss).toBeVisible({ timeout: 5000 })
  await overlay.snap('trade card, top offer open')

  // The top offer closes, and they all stay closed.
  await row.locator('button').first().click()
  await expect(dismiss).toHaveCount(0)
  await expect(icon.locator('[data-reply="dismiss"]')).toHaveCount(0)

  // The next step waits for the mouse.
  const next = row.locator('[data-next]')
  await icon.locator('[data-offer="xXLeagueStartXx"]').hover()
  await expect(next).toHaveCSS('opacity', '0')
  await row.hover()
  await expect(next).toHaveCSS('opacity', '1')
  await overlay.snap('trade card, one-line rows with the next step on hover')
  await next.click()
  await expect.poll(() => fakeApp.game.chat).toEqual(['/invite Kaltenhalt'])

  // Dismissed: dimmed with a way back, and saved.
  await row.locator('button').first().click()
  await dismiss.click()
  const reopen = row.locator('[data-reopen]')
  await expect(reopen).toBeVisible()
  const saved = path.join(fakeApp.opts.userData, 'woke-offer-history', 'offers.json')
  await expect.poll(() => fs.existsSync(saved) && fs.readFileSync(saved, 'utf8')).toContain('Kaltenhalt')
  await overlay.snap('dismissed offer with Reopen')

  // Back where it left off: Trade is next, not Invite.
  await row.hover()
  await reopen.click()
  await expect(row.locator('[data-reply="trade"]')).toBeVisible()
  await expect(reopen).toHaveCount(0)
  // Kept, marked reopened, so a restart can't lose it.
  await expect.poll(() => fs.readFileSync(saved, 'utf8')).toContain('reopenedAt')
})

test('the row style setting: next step always shown, or two lines', async ({ overlay }) => {
  await overlay.boot({ widgets: [{ ...TRADE, rowStyle: 'button' }] })
  await overlay.log(upTo('#Spammer'))
  await overlay.hoverDockIcon('trade')
  const icon = overlay.dockIcon('trade')
  const second = icon.locator('[data-offer="xXLeagueStartXx"]')
  await expect(second.locator('[data-next]')).toHaveCSS('opacity', '1', { timeout: 5000 })
  await overlay.snap('next step always shown')
})

test('two-line rows have no next step button and close on click too', async ({ overlay }) => {
  await overlay.boot({ widgets: [{ ...TRADE, rowStyle: 'full' }] })
  await overlay.log(upTo('#Spammer'))
  await overlay.hoverDockIcon('trade')
  const icon = overlay.dockIcon('trade')
  const row = icon.locator('[data-offer="Kaltenhalt"]')
  await expect(row.locator('[data-reply="dismiss"]')).toBeVisible({ timeout: 5000 })
  await row.locator('button').first().click()
  await expect(row.locator('[data-reply="dismiss"]')).toHaveCount(0)
  await expect(icon.locator('[data-next]')).toHaveCount(0)
  await expect(row).toContainText('Headhunter Leather Belt')
  await overlay.snap('two-line rows')
})

test('the bubble stays past the old five seconds and through a hover', async ({ overlay, fakeApp }) => {
  clearHistory(fakeApp.opts.userData)
  await overlay.page.clock.install()
  await overlay.boot({ widgets: [TRADE] })
  await overlay.log(upTo('Kaltenhalt: Hi, I would like to buy your Headhunter'))
  const bubble = overlay.shelfLines('trade')
  await expect(bubble).toContainText('Kaltenhalt: Headhunter Leather Belt · 120 div')
  await overlay.hoverDockIcon('trade')
  await overlay.page.clock.fastForward(5500)
  await expect(bubble).toContainText('Kaltenhalt: Headhunter')
})

test('with a short bubble time the bubble ends, and the icon stays while offers are open', async ({ overlay, fakeApp }) => {
  clearHistory(fakeApp.opts.userData)
  await overlay.boot({ widgets: [{ ...TRADE, bubbleSeconds: 4 }] })
  await overlay.log(upTo('Kaltenhalt: Hi, I would like to buy your Headhunter'))
  const icon = overlay.dockIcon('trade')
  await expect(overlay.shelfLines('trade')).toContainText('Kaltenhalt: Headhunter')
  await expect(overlay.shelfLines('trade')).toHaveCount(0, { timeout: 10_000 })
  await expect(icon).toBeVisible()
})

test('by default the bubble counts down 30 seconds, and the icon stays', async ({ overlay, fakeApp }) => {
  clearHistory(fakeApp.opts.userData)
  await overlay.page.clock.install()
  await overlay.boot({ widgets: [TRADE] })
  await overlay.log(upTo('Kaltenhalt: Hi, I would like to buy your Headhunter'))
  const icon = overlay.dockIcon('trade')
  const bubble = overlay.shelfLines('trade')
  await expect(bubble).toContainText('Kaltenhalt: Headhunter')
  await overlay.page.clock.fastForward(20_000)
  await expect(bubble).toContainText('Kaltenhalt: Headhunter')
  // The countdown shows what's left.
  await expect(bubble.locator('[data-shelf-secs]')).toHaveText(/^(9|10|11)s$/)
  await overlay.page.clock.fastForward(15_000)
  await expect(bubble).toHaveCount(0)
  await expect(icon).toBeVisible()
})

// The bubble times out, and an offer you never looked at leaves a "!" on the
// icon until you open its card.
for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: an offer you haven't looked at leaves a ! on the icon once the bubble ends`, async ({ overlay, fakeApp }) => {
    clearHistory(fakeApp.opts.userData)
    const whisper = game === 'poe2'
      ? logFixture('client-logs/poe2-lines.txt').filter(l => l.includes('Buyer_one: Hi, I would like to buy'))
      : upTo('Kaltenhalt: Hi, I would like to buy your Headhunter')
    await overlay.boot({ game, widgets: [{ ...TRADE, bubbleSeconds: 8 }] })
    await overlay.log(whisper)
    const icon = overlay.dockIcon('trade')
    const badge = icon.locator('[data-layout-ok^="the badge"]')
    // While the bubble is out it names the offer, with the count.
    await expect(overlay.shelfLines('trade')).toBeVisible()
    await expect(badge).toHaveText('1')
    await expect(overlay.shelfLines('trade')).toHaveCount(0, { timeout: 15_000 })
    await expect(badge).toHaveText('!')
    await overlay.snap(`${game} trade icon unseen mark`)
    // Opening the card counts as seen: back to the count.
    await overlay.hoverDockIcon('trade')
    await expect(badge).toHaveText('1')
  })
}

test('an offer open since before a restart shows the bubble', async ({ overlay, fakeApp }) => {
  clearHistory(fakeApp.opts.userData)
  const d = new Date()
  const p = (n: number) => String(n).padStart(2, '0')
  const stamp = `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`
  const whisper = LINES.find(l => l.includes('Kaltenhalt: Hi, I would like to buy your Headhunter'))!
  await overlay.boot({ widgets: [TRADE], logBefore: [whisper.replace(/^\d{4}\/\d\d\/\d\d \d\d:\d\d:\d\d/, stamp)] })
  // A restart, now the app follows this test's log: the first load may have read
  // the tail of the previous test's.
  await expect.poll(() => fakeApp.logFollowed).toBe(true)
  await overlay.page.reload()
  await expect(overlay.shelfLines('trade')).toContainText('Kaltenhalt: Headhunter', { timeout: 15_000 })
})

test('each open offer gets a line, the newest on top, and reopening brings one back', async ({ overlay, fakeApp }) => {
  clearHistory(fakeApp.opts.userData)
  await overlay.page.clock.install()
  await overlay.boot({ widgets: [{ ...TRADE, skipHotkey: 'F5' }] })
  await overlay.log(upTo('Kaltenhalt: Hi, I would like to buy your Headhunter'))
  const icon = overlay.dockIcon('trade')
  const bubble = overlay.shelfLines('trade')
  await expect(bubble).toContainText('Kaltenhalt')
  await overlay.page.clock.fastForward(1000)
  await overlay.log(upTo('#Spammer').slice(upTo('Kaltenhalt: Hi, I would like to buy your Headhunter').length))
  await expect(bubble).toHaveCount(2)
  await expect(bubble.first()).toContainText('xXLeagueStartXx')
  await overlay.pressHotkey('F5')
  // Past the old short peek: they stay.
  await overlay.page.clock.fastForward(3000)
  await expect(bubble.filter({ hasText: 'xXLeagueStartXx' })).toHaveCount(1)

  await overlay.hoverDockIcon('trade')
  for (const who of ['xXLeagueStartXx', 'Kaltenhalt']) {
    const row = icon.locator(`[data-offer="${who}"]`)
    if (!await row.locator('[data-reply="dismiss"]').count()) await row.locator('button').first().click()
    await row.locator('[data-reply="dismiss"]').click()
  }
  await expect(bubble).toHaveCount(0)
  // The bubble ending shrinks the icon back, so the cursor that opened the card
  // can be left off it and the card closes under the click (the rows detach).
  // Rest on the icon as it is now, then reopen; again if the card was redrawn.
  await expect(async () => {
    await overlay.hoverDockIcon('trade')
    const row = icon.locator('[data-offer="Kaltenhalt"]')
    await row.hover({ timeout: 3000 })
    await row.locator('[data-reopen]').click({ timeout: 3000 })
  }).toPass({ timeout: 20_000 })
  await expect(bubble.filter({ hasText: 'Kaltenhalt' })).toHaveCount(1)
})

test('the card hints link to Settings and close for good', async ({ overlay, fakeApp }) => {
  clearHistory(fakeApp.opts.userData)
  await overlay.boot({ widgets: [{ wmType: 'woke-trade', ping: false }] })
  await overlay.log(upTo('Kaltenhalt: Hi, I would like to buy your Headhunter'))
  await overlay.hoverDockIcon('trade')
  const icon = overlay.dockIcon('trade')
  const stepTip = icon.locator('[data-tip="trade-step-key"]')
  // tr-hints: a keyboard chip, its sentence in the hover.
  const setKey = stepTip.locator('[data-open-settings]')
  await expect(setKey).toContainText('set key', { timeout: 5000 })
  await expect(setKey).toHaveAttribute('title', /Set it in Settings/)
  await expect(setKey.locator('i.fa-keyboard')).toBeVisible()
  await overlay.snap('card hints with Settings link')

  await stepTip.getByRole('button', { name: "Don't show this again" }).click()
  await expect(stepTip).toHaveCount(0)
  await expect.poll(() => JSON.stringify(overlay.savedWidget('woke-trade') && fakeApp.readConfig()?.woke?.dock?.closedTips)).toContain('trade-step-key')
  await overlay.snap('card with hints closed')
})

test('the Settings link opens the Trades page', async ({ overlay, fakeApp }) => {
  clearHistory(fakeApp.opts.userData)
  await overlay.boot({ widgets: [{ wmType: 'woke-trade', ping: false }] })
  await overlay.log(upTo('Kaltenhalt: Hi, I would like to buy your Headhunter'))
  await overlay.hoverDockIcon('trade')
  await overlay.dockIcon('trade').locator('[data-open-settings]').click({ timeout: 5000 })
  await expect(overlay.page.getByText('Track whispers I send')).toBeVisible()
})

test('the history keeps old offers across restarts and reopens them', async ({ overlay, fakeApp }) => {
  const dir = path.join(fakeApp.opts.userData, 'woke-offer-history')
  fs.mkdirSync(dir, { recursive: true })
  const at = Date.now() - 3 * 86_400_000
  fs.writeFileSync(path.join(dir, 'offers.json'), JSON.stringify([{
    id: 'old-1', dir: 'sell', who: 'Ignithor', body: 'x', item: "Doedre's Damning, Paua Ring", qty: 1, bulk: false,
    price: { amount: 10, currency: 'Chaos Orb' }, league: 'Testleague', tab: { name: '~b/o 10 chaos', left: 20, top: 3 }, note: '',
    at, lastAt: at, repeats: 2, step: 0, inArea: false, traded: false, offline: false, messages: [],
    skippedAt: null, actedAt: null, closedAt: at + 60_000, closed: 'dismissed'
  }]))
  await overlay.boot({ widgets: [{ ...TRADE, wmWants: 'show' as const, tab: 'offers' }], overlayActive: true })
  const trade = overlay.widget('woke-trade')
  const toggle = trade.locator('[data-offer-history] > button').first()
  await expect(toggle).toContainText('History')
  await expect(trade.locator('[data-offer="Ignithor"]')).toHaveCount(0)
  await toggle.click()
  await overlay.snap('offer history open')
  await trade.locator('[data-offer="Ignithor"]').hover()
  await trade.locator('[data-offer="Ignithor"] [data-reopen]').click()
  await expect(trade.locator('[data-offer="Ignithor"] [data-reply="invite"]')).toBeVisible()
  await expect(trade.locator('[data-offer-history]')).toHaveCount(0)
})

test('a history row shows its age until hovered, and its × removes it with an undo', async ({ overlay, fakeApp }) => {
  const dir = path.join(fakeApp.opts.userData, 'woke-offer-history')
  const file = path.join(dir, 'offers.json')
  fs.mkdirSync(dir, { recursive: true })
  const at = Date.now() - 3 * 86_400_000
  const offer = (id: string, who: string) => ({
    id, dir: 'sell', who, body: 'x', item: 'Windscream, Reinforced Greaves', qty: 1, bulk: false,
    price: { amount: 10, currency: 'Chaos Orb' }, league: 'Testleague', tab: null, note: '',
    at, lastAt: at, repeats: 0, step: 0, inArea: false, traded: false, offline: false, messages: [],
    skippedAt: null, actedAt: null, closedAt: at + 60_000, closed: 'dismissed'
  })
  fs.writeFileSync(file, JSON.stringify([offer('h-1', 'Ignithor'), offer('h-2', 'Kaltenhalt')]))
  await overlay.boot({ widgets: [{ ...TRADE, wmWants: 'show' as const, tab: 'offers' }], overlayActive: true })
  const trade = overlay.widget('woke-trade')
  await trade.locator('[data-offer-history] > button').first().click()
  const row = trade.locator('[data-offer="Ignithor"]')
  const other = trade.locator('[data-offer="Kaltenhalt"]')
  const reopen = row.locator('[data-reopen]')
  const remove = row.locator('[data-remove]')
  const actions = reopen.locator('..')

  await other.hover()
  await expect(actions).toHaveCSS('opacity', '0')
  await expect(row).toContainText('2d')
  await row.hover()
  await expect(actions).toHaveCSS('opacity', '1')
  await overlay.snap('history row on hover with Reopen and remove')

  await remove.click()
  await expect(row).toHaveCount(0)
  await expect.poll(() => fs.readFileSync(file, 'utf8')).not.toContain('Ignithor')
  await overlay.snap('history row removed with undo')

  await overlay.page.getByRole('button', { name: 'Undo' }).click()
  await expect(row).toHaveCount(1)
  await expect.poll(() => fs.readFileSync(file, 'utf8')).toContain('Ignithor')
})

test('an offer reopened before a restart comes back open, old as it is', async ({ overlay, fakeApp }) => {
  const dir = path.join(fakeApp.opts.userData, 'woke-offer-history')
  fs.mkdirSync(dir, { recursive: true })
  const at = Date.now() - 3 * 86_400_000
  fs.writeFileSync(path.join(dir, 'offers.json'), JSON.stringify([{
    id: 'old-2', dir: 'sell', who: 'Ignithor', body: 'x', item: "Doedre's Damning, Paua Ring", qty: 1, bulk: false,
    price: { amount: 10, currency: 'Chaos Orb' }, league: 'Testleague', tab: null, note: '',
    at, lastAt: at, repeats: 0, step: 0, inArea: false, traded: false, offline: false, messages: [],
    skippedAt: null, actedAt: null, closedAt: at + 60_000, closed: 'dismissed', reopenedAt: Date.now() - 60_000
  }]))
  await overlay.boot({ widgets: [{ ...TRADE, wmWants: 'show' as const, tab: 'offers' }], overlayActive: true })
  const trade = overlay.widget('woke-trade')
  await expect(trade.locator('[data-offer="Ignithor"] [data-reply="invite"]')).toBeVisible()
  await expect(trade.locator('[data-offer-history]')).toHaveCount(0)
})

test('whispers you send show under the offers; the sales log shows the sale', async ({ overlay }) => {
  await overlay.boot({
    widgets: [{ ...TRADE, wmWants: 'show' as const, tab: 'log' }],
    patch: openWindow('woke-session-analytics'),
    overlayActive: true
  })
  await overlay.log(LINES)
  const trade = overlay.widget('woke-trade')
  await expect(trade).toContainText('Headhunter Leather Belt')
  await expect(trade).toContainText('+120 div')
  // tr-log: the totals as a stat strip, a head per day, item art on rows.
  const strip = trade.locator('[data-stat-strip]')
  for (const cell of ['Today', 'League net', 'Sold', 'Spent']) await expect(strip.locator(`[data-stat="${cell}"]`)).toBeVisible()
  await expect(trade).not.toContainText('League: sold')
  await expect(trade.locator('[data-day-head]').first()).toBeVisible()
  const sale = trade.locator('[data-log-row]').filter({ hasText: 'Headhunter Leather Belt' })
  await expect(sale.locator('img.w-game-icon')).toBeVisible()
  // tr-hints: the foot is a glyph, its sentence the hover.
  await expect(trade.locator('[data-foot-cues] [data-cue="right"]')).toHaveAttribute('title', 'Right-click a trade to remove it')
  await overlay.snap('trades log with strip and day heads')
  // The analytics window sits over the tabs in this test layout.
  await trade.getByRole('tab', { name: /Offers/ }).dispatchEvent('click')
  // Our own whisper to a seller, and the bulk buyer still waiting.
  await expect(trade).toContainText('Ozzy_Seller')
  await expect(trade).toContainText('Mageblood Heavy Belt')
  // tr-hints: key and mouse cues in the foot, sentences in their hovers; the prices' age.
  await expect(trade.locator('[data-foot-cues] [data-cue="key"]')).toContainText('F3')
  await expect(trade.locator('[data-foot-cues] [data-cue="click"]')).toHaveAttribute('title', 'Replies send one chat line per click')
  await expect(trade.locator('[data-age-dot]')).toBeVisible()
  await expect(trade).not.toContainText('Replies send one chat line per click')
  await overlay.snap('trades window')
  // Sessions' Strategies tab (and its Trading line) is retired: no tab.
  const sessions = overlay.widget('woke-session-analytics')
  await expect(sessions.getByRole('tab', { name: 'Map history' })).toBeVisible()
  await expect(sessions.getByRole('tab', { name: 'Strategies' })).toHaveCount(0)
})

test('tr-status: in the hideout is one icon chip, with its word on the open row and in the hover on a folded one', async ({ overlay, fakeApp }) => {
  clearHistory(fakeApp.opts.userData)
  await overlay.boot({ widgets: [TRADE] })
  await overlay.log(upTo('Kaltenhalt has joined the area.'))
  await overlay.hoverDockIcon('trade')
  const icon = overlay.dockIcon('trade')
  const row = icon.locator('[data-offer="Kaltenhalt"]')
  const chip = row.locator('[data-status="here"]')
  await expect(chip).toContainText('in your hideout', { timeout: 5000 })
  await expect(chip.locator('i.fa-home')).toBeVisible()
  // Joined: Invite is done, Trade is next.
  await expect(row.locator('[data-reply="invite"]')).toHaveAttribute('data-step-state', 'done')
  await expect(row.locator('[data-reply="trade"]')).toHaveAttribute('data-step-state', 'now')
  await overlay.snap('open offer, buyer in the hideout')
  // Folded: the same chip, icon only, the word as its hover. No colour-only dot.
  await row.locator('button').first().click()
  await expect(chip).toHaveAttribute('title', 'in your hideout')
  await expect(chip).not.toContainText('hideout')
  await expect(chip.locator('i.fa-home')).toBeVisible()
  // The other row keeps the same empty slot, so names line up.
  const other = icon.locator('[data-offer="xXLeagueStartXx"]')
  await expect(other.locator('[data-status]')).toHaveCount(0)
  await overlay.snap('folded offers with status chips')
})

test('PoE 2: an offer shows its steps as a path and the buyer in your hideout as an icon chip', async ({ overlay, fakeApp }) => {
  clearHistory(fakeApp.opts.userData)
  const POE2 = logFixture('client-logs/poe2-lines.txt')
  await overlay.boot({ game: 'poe2', widgets: [TRADE] })
  await overlay.log(POE2.filter(l => l.includes('Buyer_one: Hi, I would like to buy')))
  await overlay.hoverDockIcon('trade')
  const icon = overlay.dockIcon('trade')
  const row = icon.locator('[data-offer="Buyer_one"]')
  await expect(row.locator('[data-reply="invite"]')).toHaveAttribute('data-step-state', 'now', { timeout: 10_000 })
  await expect(row.locator('[data-step-state="now"] kbd')).toHaveText('F3')
  await expect(row.locator('[data-reply="busy"]')).toHaveClass(/w-chip/)
  await overlay.log(POE2.filter(l => l.includes('Buyer_one has joined the area.')))
  await expect(row.locator('[data-reply="invite"]')).toHaveAttribute('data-step-state', 'done')
  await expect(row.locator('[data-reply="trade"]')).toHaveAttribute('data-step-state', 'now')
  await expect(row.locator('[data-status="here"]')).toContainText('in your hideout')
  await overlay.snap('poe2 offer steps and status')
})

for (const game of ['poe1', 'poe2'] as const) {
  test(`${game}: the empty Offers tab has art, a short line, and Set next-step key when none is set`, async ({ overlay, fakeApp }) => {
    clearHistory(fakeApp.opts.userData)
    await overlay.boot({ game, widgets: [{ wmType: 'woke-trade', ping: false, wmWants: 'show' as const, tab: 'offers' }], overlayActive: true })
    const trade = overlay.widget('woke-trade')
    const empty = trade.locator('[data-empty="offers"]')
    await expect(empty).toContainText('No open offers', { timeout: 10_000 })
    await expect(empty).toHaveAttribute('title', /Trade whispers you get/)
    await expect(empty.locator('[data-open-settings]')).toContainText('Set next-step key')
    await expect(trade.locator('[data-foot-cues] [data-cue="click"]')).toBeVisible()
    await overlay.snap(`${game} trades empty offers`)
    await empty.locator('[data-open-settings]').click()
    await expect(overlay.page.getByText('Track whispers I send')).toBeVisible()
  })
}

test('PoE 2: the Log tab has the stat strip, a head per day and item art on rows', async ({ overlay, fakeApp }) => {
  const dir = path.join(fakeApp.opts.userData, 'woke-trades-poe2')
  fs.rmSync(dir, { recursive: true, force: true })
  fs.mkdirSync(dir, { recursive: true })
  const now = Date.now()
  fs.writeFileSync(path.join(dir, 'Standard.json'), JSON.stringify([
    { id: 'p2-1', dir: 'sell', who: 'Buyer_one', item: 'Exalted Orb', qty: 49, price: { amount: 1, currency: 'Chaos Orb' }, chaos: 1, divine: null, league: 'Standard', at: now - 3_600_000 },
    { id: 'p2-2', dir: 'buy', who: 'Seller_one', item: 'Tabula Rasa Simple Robe', qty: 1, price: { amount: 5, currency: 'Exalted Orb' }, chaos: null, divine: null, league: 'Standard', at: now - 3 * 86_400_000 }
  ]))
  await overlay.boot({ game: 'poe2', widgets: [{ ...TRADE, wmWants: 'show' as const, tab: 'log' }], overlayActive: true })
  const trade = overlay.widget('woke-trade')
  await expect(trade.locator('[data-log-row]')).toHaveCount(2, { timeout: 10_000 })
  const strip = trade.locator('[data-stat-strip]')
  for (const cell of ['Today', 'League net', 'Sold', 'Spent']) await expect(strip.locator(`[data-stat="${cell}"]`)).toBeVisible()
  // The trade with no price is counted in its own cell, its reason in the hover.
  await expect(strip.locator('[data-stat="Unpriced"]')).toContainText('1')
  await expect(strip.locator('[data-stat="Unpriced"]')).toHaveAttribute('title', /left out of the sums/)
  await expect(trade.locator('[data-day-head]')).toHaveCount(2)
  await expect(trade.locator('[data-log-row]').filter({ hasText: '49 × Exalted Orb' }).locator('img.w-game-icon')).toBeVisible()
  await expect(trade.locator('[data-foot-cues] [data-cue="right"]')).toBeVisible()
  await overlay.snap('poe2 trades log')
})
