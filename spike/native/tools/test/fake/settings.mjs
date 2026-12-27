// What the parts do in the window of Settings (parts/settings-page.mjs), tried on a PC without Windows over the
// real window, which nobody sees (crates/settings-window/examples/settings_window.rs), not over a made-up app:
//   cargo build -p woke-settings-window --example settings_window
//   node tools/test/fake/settings.mjs [--game 2] [--shots <folder>]
// Each step is one of a part of settings.mjs, desktop.mjs, filter-folder.mjs, campaign.mjs or import.mjs.
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { Session } from '../session.mjs'
import { Player } from '../player.mjs'
import { button, config, isOn, looks, of, onPage, page, press, seen, shutSettings, slide, text, turn, up, valueOf, widget, write } from '../parts/settings-page.mjs'
import { LEAGUES, leagueIn, pick, typeLeague } from '../parts/league.mjs'

const native = path.join(path.dirname(fileURLToPath(import.meta.url)), '../../..')
const flag = name => { const i = process.argv.indexOf(name); return i < 0 ? null : process.argv[i + 1] }
const program = path.join(process.env.CARGO_TARGET_DIR ?? path.join(native, 'target'), 'debug/examples/settings_window')

async function steps (p, { no, check, has, of: tool, look }) {
  const LOOK = 'Look & icon row', price = f => has(c => f(widget(c, 'price-check')))
  // price-check-settings, price-check-switches
  await page(p, 'Price check')
  await press(p, of('Fill stat values'), 'Exact value')
  check('the exact range is saved', await price(w => w.searchStatRange === 0), tool('price-check').searchStatRange)
  await press(p, of('Show seller'), 'Last character name')
  check('the seller name is saved', await price(w => w.showSeller === 'ign'), tool('price-check').showSeller)
  await press(p, of('Currency'), 'Divine Orb')
  check('the currency is saved', await has(c => (no === 2 ? c.woke.poe2?.defaultCurrency : widget(c, 'price-check').defaultCurrency) === 'divine'))
  const CARD = of('Instant price card'), FIRST = of('poe.ninja price first'), AUTO = of('Search at once', 'When pressing Ctrl + D')
  const auto = tool('price-check').lockedInitialSearch
  await press(p, AUTO)
  check('the search by itself changes', await price(w => w.lockedInitialSearch === !auto))
  check('the small card goes off', await turn(p, CARD, false) && await price(w => w.wokeNinjaInstant === false))
  check("poe.ninja's price first goes off", await turn(p, FIRST, false) && await price(w => w.wokeNinjaFirst === false))
  check('with it off the small card has no switch', await isOn(p, CARD) === null)
  await write(p, of('Extra time to prevent spurious Rate limiting'), '5')
  check('the extra wait is saved', await price(w => w.apiLatencySeconds === 5), tool('price-check').apiLatencySeconds)
  // settings-file, look-settings, tips-and-tours, own-window-title
  await page(p, LOOK)
  const SW = of('Put back what was on the clipboard'), was = await isOn(p, SW)
  check('a switch is clicked', await turn(p, SW, !was) && await has(c => c.restoreClipboard === !was))
  const size = await slide(p, of('UI size'), 125)
  check('UI size goes to about 125 %', Math.abs(size - 125) <= 5 && +await look('woke.uiSize') === size, size)
  if (await valueOf(p, of('Text size')) === null) await button(p, 'Fine-tune each part')
  const words = await slide(p, of('Text size'), 140)
  check('text size goes to about 140 %', words >= 130 && +await look('woke.textScale') === words, words)
  await turn(p, of('Match the game window'), false)
  const panels = await slide(p, of('Panel size'), 160)
  check('Panel size goes to 160 %', panels >= 150 && +await look('woke.uiScale') === panels, panels)
  await press(p, of('Row density'), 'Compact')
  check('dense rows are kept', await look('woke.density') === 'compact')
  const thin = await slide(p, of('Panel opacity'), 40)
  check('the opacity is kept', thin < 60 && +await look('woke.panelOpacity') === thin, thin)
  await press(p, of('theme'), no === 1 ? 'PoE 2' : 'PoE 1')
  check('the other window art is kept', await look(no === 1 ? 'woke.uiArt' : 'woke.uiArt.poe2') === (no === 1 ? 'poe2' : 'poe1'))
  check('own colours go on', await turn(p, of('Own colours for the app'), true) && await look('woke.appColors'))
  check('Animations go off', await turn(p, of('Animations'), false) && await has(c => c.animations === false))
  check('Tips go off', await turn(p, of('Tips'), false) && await has(c => c.woke.hints?.off === true))
  const ready = await isOn(p, of('Say when the overlay is ready'))
  check('another switch', await turn(p, of('Say when the overlay is ready'), !ready))
  await press(p, of('Game window title'))
  await p.key('Ctrl+A')
  await p.act('type Wok')
  await new Promise(done => setTimeout(done, 900))
  check('half a title is not saved', config(p.session).windowTitle === 'Path of Exile', config(p.session).windowTitle)
  await write(p, of('Game window title'), 'Woke renamed window')
  check('a title is typed and saved', await has(c => c.windowTitle === 'Woke renamed window'))
  await page(p, 'Game & league')
  await press(p, of('Prices in'), no === 1 ? 'Divines' : 'Chaos')
  check('the unit of prices is saved', await has(c => c.woke.priceUnit?.[`poe${no}`] === (no === 1 ? 'div' : 'chaos')))
  // league-choice/settings
  for (const id of [LEAGUES[no][1], LEAGUES[no][2]]) { await pick(p, id); check(`the league ${id} is picked`, await has(c => leagueIn(c, no) === id)) }
  await typeLeague(p, 'Woke one (PL11111)')
  check('a private league is typed', await has(c => leagueIn(c, no) === 'Woke one (PL11111)'))
  await typeLeague(p, 'Woke two (PL22222)', 'Woke one (PL11111)')
  check('and another one', await has(c => leagueIn(c, no) === 'Woke two (PL22222)'))
  // picking-a-new-hotkey
  await page(p, 'Hotkeys')
  const KEY = of('Price check'), waits = () => p.places('overlay', 'words').some(w => w[0].startsWith('Press a key')), old = await valueOf(p, KEY)
  check("the price check's field has its key", /Ctrl.*D/.test(old ?? ''), old)
  await press(p, KEY)
  check('a click waits for a key', await p.wait(waits, 1500))
  await p.key('Escape')
  check('Escape ends that', await p.wait(() => !waits(), 1500) && await valueOf(p, KEY) === old)
  await press(p, KEY)
  await p.wait(waits, 1500)
  await p.key('Ctrl+Alt+J')
  check('it takes the new key', await price(w => w.hotkeyLocked === 'Ctrl + Alt + J') && /Ctrl.*Alt.*J/.test(await valueOf(p, KEY) ?? ''), await valueOf(p, KEY))
  // app-log, performance-page
  await page(p, 'Troubleshooting')
  check('the switch of the keys goes on', await turn(p, of('Record all key presses'), true) && await has(c => c.logKeys === true))
  await seen(p, of('Log'))
  check('the page shows the log', p.places('overlay', 'words').some(w => /^text 12:00 started/.test(w[0])), text(p))
  await page(p, 'Performance')
  check('Advanced opens the numbers', await turn(p, of('Advanced'), true) && await seen(p, of('This session')))
  // tool-hotkeys/switched-off, campaign-off-and-on, campaign-added
  await page(p, 'All modules')
  check('Craft goes off', await turn(p, of('Craft'), false) && await has(c => (c.woke.off ?? []).includes('craft')))
  check('and on again', await turn(p, of('Craft'), true) && await has(c => !(c.woke.off ?? []).includes('craft')))
  await page(p, 'Campaign & run timer')
  check('Campaign goes off', await turn(p, of('Campaign'), false) && await has(c => (c.woke.off ?? []).includes('campaign')))
  await turn(p, of('Campaign'), true)
  check('its notes unfold', (await button(p, 'Notes per zone'), await onPage(p, 'Add a zone note') || await onPage(p, 'Add a note')), text(p))
  // essence-scan/settings-words
  if (no === 1) {
    await page(p, 'Essence scan')
    check('the scan has its row, or can be added', await isOn(p, of('Start in maps')) !== null || await onPage(p, 'Add Essence scan'), text(p))
  }
  // game-choice, filter-settings-page
  await page(p, 'Install & updates')
  await press(p, of('Game'), `PoE ${3 - no}`)
  check('the other game is picked', await p.wait(async () => /PoE/.test(await valueOf(p, of('Game')) ?? ''), 3000), await valueOf(p, of('Game')))
  await page(p, 'Loot filter editor')
  await write(p, of('Filter folder'), 'C:/Filters of mine')
  check('the folder is saved', await has(c => JSON.stringify(widget(c, 'woke-loot-filter')).includes('Filters of mine')))
  check('the reload switch goes on', await turn(p, of('Reload the filter in game after saving'), true) && await has(c => widget(c, 'woke-loot-filter').reloadViaChat === true))
  check('Settings is up', up(p))
  check('and its cross shuts it', await shutSettings(p))
}

async function game (no) {
  const kept = path.join(flag('--shots') ?? fs.mkdtempSync(path.join(os.tmpdir(), 'woke-settings-')), `poe${no}`)
  fs.mkdirSync(kept, { recursive: true })
  const s = Object.assign(new Session(program, kept, [`poe${no}`, 'drive'], { VK_ICD_FILENAMES: '/usr/share/vulkan/icd.d/lvp_icd.json', ...process.env }, native), { kept })
  const p = new Player(s, 0, kept, { name: `settings-${no}`, screen: { w: 2560, h: 2000, dpi: 192 } })
  p.wait = async function (what, ms = 5000, each = 30) { const end = Date.now() + Math.max(ms, 1000) * 2; for (;;) { const v = await what(); if (v || Date.now() > end || s.over) return v; await new Promise(resolve => setTimeout(resolve, each)) } }
  if (await s.until(l => (l === null ? 'ended' : l === '  app: ready' ? 'up' : undefined)) === 'ended') throw new Error('it ended at the start')
  let bad = 0
  const has = f => p.wait(() => { const c = config(s); return !!c && !!f(c) }, 3000)
  const check = (what, ok, seen) => { if (!ok) bad++; console.log(`PoE ${no}  ${ok ? 'ok  ' : 'BAD '}  ${what}${ok ? '' : `: ${seen ?? ''}`}`); return ok }
  await steps(p, { no, check, has, of: type => widget(config(s), type), look: key => p.wait(() => looks(s)[key], 2000) }).catch(e => { bad++; console.log(`PoE ${no}  BAD   ${e.stack}`) })
  if (bad) s.save(path.join(kept, 'log.txt'))
  await p.act('end').catch(() => {})
  await s.close()
  if (bad) console.log(`PoE ${no}: the log is ${path.join(kept, 'log.txt')}`)
  return bad
}
const both = await Promise.all((flag('--game') ? [+flag('--game')] : [1, 2]).map(game))
process.exit(both.some(Boolean) ? 1 : 0)
