// What parts/away.mjs finds with the game minimised or behind another program, over a made-up app that is right and
// then wrong in one thing. The app's lines are those of 5fc7420d6 on the laptop, where its list went stale.
import assert from 'node:assert/strict'
import { describe, test } from 'node:test'
import { Player } from './player.mjs'
import { away, shown } from './parts/away.mjs'

const NOTHING = { areas: [], words: [] }, LIB = 'woke-regex-library'
/** The library's place and what both games' toolbars differ in, as the laptop's logs have it. */
const OPEN = { 1: ['tool-33', 'tool-6'], 2: ['tool-26', 'tool-6'] }
const DOCK = { areas: [['icon whats-new', [998, 1060, 34, 34]], ['icon net-worth', [1038, 1060, 34, 34]]], words: [] }
const list = game => ({ areas: [['layout', [11, 137, 79, 56]], ...OPEN[game].map((n, i) => [n, [11, 806 + i * 116, 79, 79]]), ['row-grip', [975, 1060, 17, 31]], [LIB, [208, 72, 368, 582]]], words: [] })

/** The game isn't in the screen's corner; the app's places count from the game's. */
const CORNER = [256, 144], ICON = [CORNER[0] + 998, CORNER[1] + 1060, 34, 34]

function app (game, how) {
  let front = 'game', heard = '', taken = false, mouse = [5, 5]
  const hear = new Set(), log = []
  const line = l => { log.push(l); for (const f of [...hear]) f(l) }, say = l => line(`  app: ${l}`)
  const where = (of, v) => say(`${of} where ${JSON.stringify(v)}`)
  const open = () => { front = 'ours'; say('hotkey Shift + Space'); where('overlay', list(game)) }
  const inside = (x, y, [bx, by, w, h]) => x >= bx && x < bx + w && y >= by && y < by + h
  const out = () => front === 'other' || front === 'minimised'
  const answer = {
    front: () => String(front === 'game'),
    take: () => { const has = front === 'game' || out() && how === 'keeps the key'; if (has) return 'Hot key is already registered.'; taken = true; return 'true' },
    give: () => { taken = false; return '' },
    ours: () => front === 'ours' || how === 'stays' && out() ? 'Zed::Window at 256 144 2048 1152' : (how === 'unseen' || how === 'follows the mouse' && inside(...mouse, ICON)) && out() ? 'WokeCatcher at 1254 1204 34 34' : 'none',
    hits: at => { const [x, y] = at.split(' ').map(Number); return front === 'ours' && inside(x, y, [...CORNER, 2048, 1152]) || out() && how === 'catches' && inside(x, y, ICON) ? 'ours: Zed::Window' : front === 'game' ? 'the game' : 'another program' },
    move: at => { mouse = at.split(' ').map(Number); return '' },
    'other-got': () => heard.trim(),
    key: () => {
      if (front === 'game') open()
      else if (front === 'ours') { front = 'game'; where('overlay', { areas: [['row-grip', [975, 1060, 17, 31]]], words: [] }) } else {
        if (how !== 'swallows') heard += ' 0x20'
        if (how === 'answers') say('hotkey Shift + Space')
      }
      return ''
    }
  }
  const session = {
    log, over: false,
    until: f => new Promise(resolve => { const one = l => { const r = f(l); if (r !== undefined) { hear.delete(one); resolve(r) } }; hear.add(one) }),
    send: l => setImmediate(() => { const [word, ...rest] = l.split(' '); line(`did ${word} ${answer[word]?.(rest.join(' ')) ?? ''}`) })
  }
  const p = new Player(session, 0, '', { name: 'away', game })
  where('dock', DOCK)
  return {
    p, taken: () => taken,
    goes (to) { front = to; if (how !== 'stale') { where('overlay', NOTHING); where('dock', NOTHING) } }
  }
}
async function plays (game, how, to) {
  const { p, goes, taken } = app(game, how), checks = [], finds = { check: (name, ok, saw) => { checks.push({ name, ok: !!ok, saw }); return !!ok } }
  const whole = () => p.place('overlay', LIB)
  const spots = await shown(p, finds, whole, CORNER)
  assert.deepEqual(spots.map(s => s[0]), ['its window', 'icon whats-new'])
  goes(to)
  await away(p, finds, to, whole, spots, to === 'other')
  assert.equal(taken(), false, 'the key is given back')
  return checks.filter(c => !c.ok).map(c => c.name)
}
describe('with the game out of the way', { concurrency: 16 }, () => {
  for (const game of [1, 2]) for (const to of ['minimised', 'other']) {
    test(`PoE ${game}, ${to}: an app that is right passes`, async () => assert.deepEqual(await plays(game, '', to), []))
    for (const [how, ...why] of [
      ['stale', 'and the app says so of its places'], ['stays', 'no window is left on the screen'], ['unseen', 'no window is left on the screen'],
      ['follows the mouse', "a click where icon whats-new was isn't ours"],
      ['catches', "a click where icon whats-new was isn't ours"], ['keeps the key', "the overlay's key is free for others"],
      ...to === 'other' ? [['swallows', 'and that program gets it, once'], ['answers', "the overlay's key does nothing there"]] : []
    ]) test(`PoE ${game}, ${to}: one that is wrong fails: ${how}`, async () => {
      const failed = await plays(game, how, to)
      // A list or a window that stays is one the key would show too.
      const everywhere = ['stays', 'unseen'].includes(how) ? ['its window', 'icon whats-new'].map(w => `a click where ${w} was isn't ours`) : []
      const more = to === 'other' && ['stale', 'stays', 'unseen'].includes(how) ? ["the overlay's key does nothing there"] : []
      assert.deepEqual(failed, [...why, ...everywhere, ...more].map(w => `${to}: ${w}`))
    })
  }
})
