// Saved settings changed at random, some of them wrong as old files can be.
import { WEIGHT_ROWS, LOOK_KEYS, LOOK_CHANNELS } from '@/web/woke/loot-filter/weights'
import { random } from './setup'

const LOOKS = [
  { fontSize: 40 }, { text: [10, 20, 30, 255] }, { border: [1, 2, 3, 200] }, { border: null }, { background: [9, 9, 9, 100] },
  { sound: { id: '4', volume: 120 } }, { sound: null }, { effect: { color: 'Pink', temp: true } }, { effect: null },
  { icon: { size: 1, color: 'Green', shape: 'Cross' } }, { icon: null }, { text: [200, 40, 40, 255], fontSize: 33 }
]
export function savedCurrency (seed: number, names: string[], sections: string[]): any {
  const r = random(seed)
  const look = () => Object.assign({}, ...r.some(LOOKS, 0.25), r.pick(LOOKS))
  const ruler = () => { let v = r.pick([0.05, 0.2, 1]); return Array.from({ length: 5 }, () => { const x = v; v *= r.pick([1, 2, 3.3, 6]); return x }) }
  const c: any = { on: true, slotV: r.pick([1, 1, 1, undefined]) }
  if (r.chance(0.3)) c.line = r.pick([0.05, 0.5, 2, 99])
  if (r.chance(0.3)) c.from = r.pick([[1, 2, 3, 4], [5, 1, 50, 20], [0.5, 'x', 9, 90], [1, 2]])
  if (r.chance(0.3)) c.bias = Object.fromEntries(r.some(sections, 0.1).map(k => [k, r.pick([20, 50, 100, 130, 300, 999])]))
  else if (r.chance(0.2)) c.nudge = Object.fromEntries(r.some(sections, 0.1).map(k => [k, r.int(-5, 5)]))
  if (r.chance(0.8)) {
    c.items = Object.fromEntries(Array.from({ length: r.pick([5, 60]) }, () => [r.pick(names), Object.assign({},
      r.chance(0.3) ? { step: r.int(0, 5) } : {}, r.chance(0.3) ? { price: r.pick([0.01, 0.4, 3, 25, 700]) } : {}, r.chance(0.2) ? { supply: r.pick([1, 5, 20, 1000]) } : {},
      r.chance(0.2) ? { mult: r.pick([0.2, 0.5, 2, 4]) } : {}, r.chance(0.25) ? { look: look() } : {}, r.chance(0.15) ? { min: r.int(1, 5) } : {})]))
  }
  if (r.chance(0.4)) c.steps = Object.fromEntries(r.some([1, 2, 3, 4, 5], 0.5).map(s => [s, look()]))
  if (r.chance(0.4)) c.cats = Object.fromEntries(r.some(sections, 0.15).map(k => [k, look()]))
  if (r.chance(0.3)) c.mult = r.pick([0.25, 0.65, 1, 1.4, 2.45, 4])
  if (r.chance(0.4)) c.offBy = Object.fromEntries([...(r.chance(0.7) ? ['all'] : []), ...r.some([...sections, 'currency', 'uniques', 'cards', 'gems', 'maps'], 0.06)].map(k => [k, r.some([1, 2, 3, 4, 5], 0.3)]))
  else if (r.chance(0.3)) c.off = r.some([1, 2, 3, 4], 0.4)
  if (r.chance(0.3)) c.rulers = Object.fromEntries(r.some([...sections, 'currency', 'uniques', 'cards'], 0.05).map(k => [k, ruler()]))
  if (r.chance(0.6)) {
    c.catMode = Object.fromEntries(r.some(sections, 0.25).map(k => [k, r.pick(['off', 'auto', 'always'])]))
    for (const k of r.some(['lvgate', 'lvon', 'lvess', 'lvsock'], 0.3)) c.catMode[k] = r.pick([0, 1, 2])
    for (const k of r.some(['link6', 'six', 'gem20', 'flask20', 'rgb'], 0.2)) c.catMode[`rc${k}`] = r.int(0, 5)
    for (let i = 0; i < 3; i++) c.catMode[`lv:${r.pick(names)}`] = r.int(0, 1)
  }
  if (r.chance(0.3)) c.faint = { on: true, until: r.pick([1.25, 2, 4]) }
  if (r.chance(0.3)) c.mapFrom = r.pick([1, 5, 8, 12, 17, 18])
  if (r.chance(0.5)) c.mapNormal = r.pick(['auto', 'always', 'off', 'x'])
  if (r.chance(0.3)) { c.notAvg = r.some(['Goldrim', 'Headhunter', 'Mageblood', 'Tabula Rasa', 'Wanderlust', 'Goldwyrm'], 0.5); c.bossIn = ['The Tides of Time', 'Shavronne\'s Wrappings', 'Starforge', 'Temporalis', 'Astramentis'] }
  if (r.chance(0.3)) c.exceptional = { twice: 10, q21: '3', socket: 700, q25: 1.234 }
  if (r.chance(0.2)) c.chaseLook = r.pick(['T1', 'T3', 'T6', 'ZZ'])
  if (r.chance(0.2)) c.mapLook = r.pick(['dark', 'edge'])
  if (r.chance(0.3)) c.palette = 'vivid'
  if (r.chance(0.2)) c.goldSound = false
  if (r.chance(0.2)) c.goldSmall = true
  if (r.chance(0.2)) c.gold = r.pick([[1, 2, 3, 4, 5], [100, 100, 700, 5000, 9999], [5, 4, 3, 2, 1]])
  return JSON.parse(JSON.stringify(c))
}

const KEYS = WEIGHT_ROWS.map(r => r.key)
export function savedWeights (seed: number, bases: string[]): any {
  const r = random(seed)
  const mults = [0, 0.05, 0.1, 0.25, 0.5, 0.7, 0.85, 1, 1.2, 1.4, 1.5, 2, 3, 4, 6, 8, 12, 16, 24, 32, 64, 128]
  const w: any = { on: true, v: r.pick([undefined, 1, 3, 4, 6, 7, 9, 10, 11, 11, 11, 11]) }
  if (r.chance(0.8)) w.mult = Object.fromEntries(r.some(KEYS, r.pick([0.1, 0.3, 1])).map(k => [k, r.chance(0.02) ? 'x' : r.pick(mults)]))
  if (w.mult && r.chance(0.2)) w.mult.qual = r.pick([4, 8, 12])
  if (r.chance(0.5)) w.need = r.pick([4, 38, 13.93, 27.86, 111.4, 500])
  if (r.chance(0.4)) w.loud = r.pick([[16, 64, 256], [32, 73.52, 256], [10, 5, 3], [40, 40, 900]])
  if (r.chance(0.5)) w.lineV = 1
  if (r.chance(0.5)) w.always = [...r.some(KEYS, 0.2), ...(r.chance(0.2) ? ['qual', 'nope'] : [])]
  if (r.chance(0.4)) w.look = Object.fromEntries(LOOK_CHANNELS.map(c => [c.key, r.some([...LOOK_KEYS, 'nope'], c.key === 'border' ? 0.6 : 0.3)]))
  if (r.chance(0.4)) w.off = r.some(KEYS, 0.15)
  if (r.chance(0.4)) w.ranks = Object.fromEntries(Array.from({ length: 12 }, () => [r.pick(bases), r.pick(['x1', 'x2', 'r1', 'r2', 'r3', 'r0', 'rj'])]))
  if (r.chance(0.4)) w.bases = Object.fromEntries(Array.from({ length: 5 }, () => [r.pick(bases), r.pick(['always', 'off', 'what'])]))
  if (r.chance(0.3)) w.flaskLine = r.pick([2, 4, 8, 16])
  if (r.chance(0.4)) {
    w.flasks = Object.fromEntries(['flasks', 'tinctures', 'charms', 'lifemana'].filter(() => r.chance(0.6)).map(k => [k, {
      rank: { r1: r.pick(mults), rj: r.pick(mults) }, q: [1, 2, 1, 3], i85: r.pick([1, 2, 4]), need: r.pick([2, 4, 8]), loud: r.pick([[2, 4, 8], [1, 2, 3], [3, 2, 1]]), off: r.some(['r1', 'q21', 'q30', 'i85', 'zz'], 0.3)
    }]))
  }
  if (r.chance(0.3)) w.cases = { 'a case': r.int(-120, 320), other: 5 }
  if (r.chance(0.3)) { w.caseOff = ['x', 'x', 3]; w.caseAlways = ['y'] }
  return JSON.parse(JSON.stringify(w))
}
