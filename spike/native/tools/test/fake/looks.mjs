// A made-up app for parts/looks.mjs: what the real marks say (marks.mjs), as the picture
// changes. `how` has it do one thing wrong.
import path from 'node:path'
import { said } from './marks.mjs'

const RINGS = ['Original Sin', 'Blackflame', "Ming's Heart"], PRICE = { 'Original Sin': 90, Blackflame: 180, "Ming's Heart": 5 }
export default ({ game, how, say, where, gets }) => {
  let picture = '', watching = false, drawn = '', rows = [], timer = null, item = false, carried = false
  const app = { front: true, picture: () => [10, 10, 10] }
  const shows = (name, more) => {
    drawn = name
    clearTimeout(timer)
    timer = setTimeout(() => {
      for (const l of said(`${name}${more}`)) {
        const m = /^marks say (.*)$/.exec(l)
        if (m) rows = JSON.parse(m[1]).expedition?.rows ?? []
        say(l)
      }
      say(`marks where ${JSON.stringify(more ? [[400, 200, 545, 500], [800, 100, 420, 155]] : [[800, 100, 420, 155]])}`)
    }, how === 'slow' ? 1800 : 60)
  }
  const ends = () => { watching = false; drawn = ''; clearTimeout(timer); say('marks say {}') }
  const tip = words => { if (how !== 'no-tooltips') say(`marks tooltip ${JSON.stringify(words)}`) }
  const near = (x, y, [ax, ay], by) => Math.abs(x - ax) <= by && Math.abs(y - ay) <= by
  const one = () => rows.flatMap(r => r.keys)[0]
  app.heard = (what, rest) => {
    const [x, y] = rest.split(' ').map(Number)
    if (what === 'scene') {
      const next = path.basename(rest.split(' ').at(-1), '.png'), same = next === picture
      picture = next
      if (watching && (!same || how === 'rereads') && how !== 'stale') shows(picture, game === 1 ? ' card' : '')
      return picture.includes('1080') ? '1920 1080' : '2560 1440'
    }
    if (what === 'item') item = true
    if (what === 'key') {
      if (rest === 'Ctrl+Alt+E') shows(picture, '')
      if (rest === (game === 1 ? 'Ctrl+Alt+W' : 'Ctrl+Alt+Q')) { if (watching && how !== 'goes-on') ends(); else { watching = true; shows(picture, game === 1 ? ' card' : '') } }
      if (rest === 'Ctrl+D' && item) {
        const order = how === 'order' ? [...RINGS].reverse() : RINGS
        where({ 'price-check': [0, 0, 400, 500], ...(how === 'taken' ? { 'unid-change': [10, 10, 60, 20] } : {}) }, Object.fromEntries(order.map((n, i) => [`unid ${i}: ${n}${!i || how === 'all-marked' ? ', best match' : ''}, ${how === 'no-prices' ? 'no price' : `${PRICE[n]} chaos`}`, [10, 40 + 30 * i, 100, 20]])))
      }
      if (rest === 'Escape') where({})
    }
    if (what === 'click' || what === 'right') {
      if (how !== 'eats-clicks') gets(what)
      if (what === 'right' && one() && near(x, y, [one().at[0] * 1920, one().at[1] * 1080], 6) && how !== 'not-carried') {
        carried = !carried
        const now = structuredClone(rows)
        now[0].keys[0].mark = carried ? 'carried' : one().mark
        say(`marks say ${JSON.stringify({ expedition: { rows: now } })}`)
      }
    }
    if (what === 'move' && !app.front && drawn) {
      if (game === 1) {
        if (watching) { if (x > 460 && x < 700 && y > 290 && y < 420) tip('Wailing Essence of Anger') } else if (x > 845 && x < 1175 && y > 145 && y < 195) tip('Open it: nothing on it is worth a Vaal Orb')
      } else if (one() && near(x, y, [one().at[0] * 1920, one().at[1] * 1080], 1)) tip(one().says)
      else if (rows.length && x > 540 && x < 700 && y > 190 && y < 215) tip(rows[0].pays.name)
    }
    return ''
  }
  return app
}
