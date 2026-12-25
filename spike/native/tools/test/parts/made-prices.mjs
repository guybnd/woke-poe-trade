// Made-up poe.ninja prices of PoE 1 beside those of testing/fixtures, for parts whose window needs more
// than that file has. For a start's `saved`: `saved: web => price(web, flipPrices())`.
import fs from 'node:fs'
import path from 'node:path'

const crates = path.join(import.meta.dirname, '../../../crates')
/** No week behind them that moved: none is thin or taken for fake. */
const graph = [0, 0, 0, 0, 0, 0, 0]

/** Adds `{ type: [{ name, chaos, variant? }] }` to the prices in `web`; one of the same name and variant is replaced. */
export function price (web, more) {
  const file = path.join(web, 'native/overviews.json'), all = JSON.parse(fs.readFileSync(file, 'utf8'))
  for (const [type, lines] of Object.entries(more)) {
    const lists = type === 'Currency' ? all.currencyOverviews : all.itemOverviews
    let list = lists.find(o => o.type === type)
    if (!list) lists.push(list = { type, lines: [] })
    const id = l => `${l.name}|${l.variant ?? ''}`, mine = new Set(lines.map(id))
    list.lines = [...list.lines.filter(l => !mine.has(id(l))), // The app reads each as poe.ninja writes it: its name first.
      ...lines.map(({ name, variant, chaos }) => ({ name, variant, chaos, graph }))]
  }
  fs.writeFileSync(file, JSON.stringify(all))
}
/** From 2 chaos up, a step each: some are worth a flip and some aren't. */
const steps = names => names.map((name, i) => ({ name, chaos: 2 + i * 3 }))

/** Something of each of the eight families of Flips. */
export const flipPrices = () => ({
  Thread: [{ name: 'Frayed Thread', chaos: 1 }, ...steps(['Breach Thread', 'Legion Thread', 'Umbral Thread'])],
  Currency: steps(['Abrasive', 'Imbued', 'Intrinsic', 'Noxious', 'Turbulent'].map(n => `${n} Catalyst`)),
  DeliriumOrb: steps(["Armoursmith's", "Blacksmith's", 'Fine', "Jeweller's"].map(n => `${n} Delirium Orb`)),
  Runegraft: steps(['Bellows', 'Blasphemy', 'Quaffing', 'the River'].map(n => `Runegraft of ${n}`)),
  Tattoo: steps(['Makanga', 'Scout', 'Shaman', 'Warrior'].map(n => `Tattoo of the Arohongui ${n}`))
})
/** Six transfigured gems of each colour, and the plain gem of each, as each gem you can bring. */
export function gemPrices () {
  const pools = JSON.parse(fs.readFileSync(path.join(crates, 'craft/data/gem-colors.json'), 'utf8')), lines = []
  const add = (name, chaos) => ['1', '1/20', '20', '20/20'].forEach((variant, i) => lines.push({ name, variant, chaos: chaos + i }))
  for (const pool of [pools.r, pools.g, pools.b]) {
    const some = pool.slice(0, 6)
    some.forEach((name, i) => add(name, 20 + i * 30))
    for (const base of new Set(some.map(n => n.slice(0, n.lastIndexOf(' of '))))) add(base, 1)
  }
  return { SkillGem: lines }
}
