// How the app's line about its memory is read and judged (parts/memory-rounds.mjs). The line is the laptop's, of 25 December.
import assert from 'node:assert/strict'
import fs from 'node:fs'
import { test } from 'node:test'
import { judge, read } from './parts/memory-rounds.mjs'
import { NO_WINDOW, round, windowsOf } from './rounds.mjs'

const LINE = "   75.01    app: memory now: 256 MB (page 159, app 63, page 20, browser 53, network 7, crash 3); app: heaps 23 of 26, stacks of 39 threads 1, for the card 0, programs' data 3 (igc64.dll 1.4, woke-app.exe 0.2), rest 31, pieces 16+12+10+9+7, graphics card 76 its own; new pieces none; small ones outside the heaps 4.0"
test('the line is read, two pages together', () => {
  assert.deepEqual(read(LINE), { all: 256, app: 63, page: 179, used: 23, held: 26, rest: 31 })
  assert.equal(read('  app: memory with no tool open: 175 MB (app 63)'), null)
})
test('a little more is no growth, a leak is', () => {
  const of = (...app) => judge(Object.fromEntries([0, 1, 2, 3, 10].map((n, i) => [n, { app: app[i] }])))
  assert.equal(of(66, 94, 95, 94, 97)[1], true)
  assert.equal(of(66, 94, 97, 100, 121)[1], false)
  assert.match(of(66, 94, 97, 100, 121)[2], /27 MB more: 66 after 0, 94 after 1/)
})

// ---- one round of every window (rounds.mjs) ----

for (const game of [1, 2]) {
  test(`PoE ${game}: a round has every tool that All tools offers`, () => {
    const { tools } = JSON.parse(fs.readFileSync(new URL(`../../crates/settings/data/poe${game}.json`, import.meta.url), 'utf8')), mine = windowsOf(game).map(t => t.type)
    assert.deepEqual(tools.filter(t => t.offered && !NO_WINDOW.includes(t.type) && !mine.includes(t.type)).map(t => t.name), [])
    assert.equal(new Set(mine).size, mine.length)
  })
}
/** An app where All tools opens what is typed. `page`: the tools the page draws; `dead` never opens, `stuck` never shuts. */
function made (game, { page = () => false, dead, stuck } = {}) {
  let front = true, typed = null, up = null
  const did = [], BOX = [100, 100, 400, 300], CROSS = [470, 105, 20, 20], show = t => { if (t && t.name !== dead) { up = t; did.push(t.type) } }
  const act = async line => {
    const [word, ...rest] = line.split(' '), said = rest.join(' ')
    if (word === 'front') return String(front)
    if (word === 'type') typed = said
    else if (said === 'Shift+Space') front = !front
    else if (said === 'Alt+Shift+F') { front = false; show(windowsOf(game).find(t => t.key)) } else if (said === 'Enter') { show(windowsOf(game).find(t => t.name === typed)); typed = null } else if (word === 'click' && said === '480 115' && up?.name !== stuck) up = null
    return 'true'
  }
  // All tools' own row of a tool goes by the tool's name as well, with no cross in it.
  const places = () => up && !page(up) ? [[up.native ?? up.type, BOX], ['close', CROSS]] : typed ? [[windowsOf(game).find(t => t.name === typed).type, [0, 300, 200, 30]]] : []
  return { did, act, places, dpi: 144, js: async code => (up && page(up) && code.includes(`"${up.type}"`) ? CROSS : null) }
}
test('native windows and those of the page are opened and shut the same', async () => {
  const hand = made(2, { page: t => t.type === 'woke-megalo' }), r = await round(hand, 2)
  assert.deepEqual([r.wrong, hand.did], [[], windowsOf(2).map(t => t.type)])
})
test('one that never opens and one that stays open are told', async () => {
  const r = await round(made(2, { dead: 'craft', stuck: 'loot filter' }), 2)
  assert.deepEqual(r.wrong, ["craft didn't open", "loot filter didn't shut"])
})
