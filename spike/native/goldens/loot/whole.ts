// The whole filter as the store has it composed, from saved settings, and
// settings changed at random: what the compose and card goldens share.
import * as Data from '@/assets/data'
import { composeFilter } from '@/web/woke/loot-filter/compose'
import { normalizeLootFilterWidget, seedLootFilterWidget } from '@/web/woke/loot-filter/widget'
import { DEFAULT_SEED, idGroups } from '@/web/woke/loot-filter/id-mods'
import { keepGameNames, readFilterNames } from '@/web/woke/loot-filter/poe2/filter-names'
import { chanceBases } from '@/web/woke/loot-filter/chancing'
import { uniqueBases } from '@/web/woke/shared/uniques-on-base'
import { safetyLookup } from '@/web/woke/loot-filter/economy'
import { isDismissed } from '@/web/woke/loot-filter/health'
import { randomDropsOnBase } from '@/web/woke/loot-filter/random-drops'
import { DEFAULT_SAFETY2, safetyNet2 } from '@/web/woke/loot-filter/poe2/safety2'
import { readLists2 } from '@/web/woke/loot-filter/item-lists2'
import { ARCHETYPES, OFF_HAND_KEYS, RECIPE_SLOTS } from '@/web/woke/loot-filter/presets'
import { CONDITION_KINDS, INFLUENCES, POE2_CONDITION_KINDS, RARITIES } from '@/web/woke/loot-filter/rules'
import { NUMBER_KEYS } from '@/web/woke/loot-filter/numbers'
import { gameWeaponClasses } from '@/web/woke/loot-filter/build-rules'
import { dustBases } from '@/web/woke/disenchant/calc'
import { basesWithoutDust, dustUniques } from '@/web/woke/disenchant/data'
import { HEADS, readJson, type Game, type Random } from './setup'
import { items1, loadLists, lookups, type PriceSet } from './prices'

export interface Input { config: any, set: PriceSet, level: number, start: number | null, build: any, shake?: number[], now?: number }

const STYLES = [{ fontSize: 45 }, { fontSize: 18 }, { text: [1, 2, 3, 255] }, { border: null }, { border: [200, 0, 10, 180] }, { background: [0, 0, 0, 240] }, { sound: null }, { sound: { id: '3', volume: 150 } }, { sound: { id: 'ShDivine', volume: 300 } }, { effect: null }, { effect: { color: 'Blue', temp: true } }, { icon: null }, { icon: { size: 0, color: 'Red', shape: 'Star' } }]
const style = (r: Random) => Object.assign({}, ...r.some(STYLES, 0.2), r.pick(STYLES))

export function randomPresets (r: Random) {
  const on = (p: number) => ({ on: r.chance(p) })
  return {
    chaosRecipe: { ...on(0.3), slots: r.some(RECIPE_SLOTS.map(s => s.key), 0.7) },
    quiet: { ...on(0.2), keepTiers: r.int(1, 6) },
    bigger: { ...on(0.3), size: r.int(20, 48) },
    colourBlind: on(0.3),
    sixSockets: on(0.3),
    dust: { ...on(0.4), fromPrices: r.chance(0.7), line: r.pick([50, 1000, 5000, 20000]) },
    hideGear: on(0.2),
    lowMaps: { ...on(0.2), tier: r.int(1, 18) },
    hideFlasks: on(0.2),
    chancing: { on: r.chance(0.8), div: r.pick([0.05, 0.3, 1, 2, 10]), chase: r.pick([0.5, 5, 50, 400]), off: ['Leather Belt', 'Heavy Belt'].filter(() => r.chance(0.5)), extra: ['Occultist\'s Vestment', 'Prophet Crown', 'Glorious Plate'].filter(() => r.chance(0.4)) },
    msBoots: on(0.3),
    hideRgb: on(0.3),
    vendorQuality: on(0.3),
    volume: { ...on(0.4), percent: r.pick([5, 33, 60, 85, 100]) },
    beams: { ...on(0.2), keepTiers: r.int(2, 5) },
    weapons: { ...on(0.4), archetype: r.pick([...ARCHETYPES.map(a => a.key), 'zz']), classes: r.some(gameWeaponClasses(), 0.3), ...(r.chance(0.5) ? { offHands: r.some([...OFF_HAND_KEYS, 'x'], 0.5) } : {}) },
    look: { ...on(0.4), size: r.pick([40, 80, 100, 125, 150]), background: r.pick([0, 50, 100]), colour: r.pick([0, 60, 100, 140]) },
    lowTiers: { ...on(0.2), tier: r.int(1, 6) }
  }
}
export function randomRules (r: Random, game: Game, names: string[], classes: string[]) {
  const kinds = game === 'poe2' ? POE2_CONDITION_KINDS : CONDITION_KINDS
  const one = (): any => {
    const k = r.pick(kinds)
    const c = (op: string, values: string[]) => ({ key: k.key, op, count: null, values })
    switch (k.input) {
      case 'list': return c(r.pick(['==', '', '!=']), Array.from({ length: r.int(0, 4) }, () => r.chance(0.1) ? 'No Such Thing' : r.pick(k.key === 'Class' ? classes : names)))
      case 'rarity': return c(r.pick(['==', '<=', '>=']), r.some(RARITIES, 0.5))
      case 'bool': return c('', [r.pick(['True', 'False'])])
      case 'influence': return c('', r.chance(0.3) ? ['None'] : r.some(INFLUENCES, 0.4))
      default: return c(r.pick(['>=', '<=', '==', '>', '<']), [String(r.int(k.min ?? 1, k.max ?? 10))])
    }
  }
  return Array.from({ length: r.int(1, 8) }, (_, i) => ({ id: i + 1, name: r.pick(['My rule', 'Rule: "x" #1', '']) + i, on: r.chance(0.9), conditions: Array.from({ length: r.int(0, 3) }, one), visibility: r.pick(['Show', 'Show', 'Hide', 'Minimal']), patch: r.chance(0.8) ? style(r) : {} }))
}
export function randomEdits (r: Random, doc: any) {
  const blocks = doc.blocks.filter((b: any) => b.type && b.tier)
  const vis = () => r.pick(['Show', 'Hide', 'Minimal'])
  const baseOf = (b: any) => b.conditions.find((c: any) => c.key === 'BaseType')?.values ?? []
  return Array.from({ length: r.int(1, 25) }, (_, i) => {
    const b = r.pick(blocks) as any
    const e = { id: i + 1, type: r.chance(0.05) ? 'gone->x' : b.type }
    const others = blocks.filter((x: any) => x.type === b.type)
    const listed = blocks.filter((x: any) => baseOf(x).length)
    switch (r.pick(['style', 'style', 'visibility', 'group', 'stack', 'number', 'item', 'item', 'move'])) {
      case 'style': return { ...e, kind: 'style', tier: r.chance(0.05) ? 'nope' : b.tier, patch: style(r) }
      case 'visibility': return { ...e, kind: 'visibility', tier: b.tier, visibility: vis(), ...(r.chance(0.2) ? { on: r.chance(0.5) } : {}) }
      case 'group': return { ...e, kind: 'group', hidden: r.chance(0.7) }
      case 'stack': return { ...e, kind: 'stack', tier: b.tier, size: r.pick([1, 3, 20, 5000, 99999]) }
      case 'number': {
        const withNumber = blocks.filter((x: any) => x.conditions.some((c: any) => NUMBER_KEYS[c.key]))
        const x = r.pick(withNumber.length ? withNumber : blocks) as any
        const key = x.conditions.find((c: any) => NUMBER_KEYS[c.key])?.key ?? 'ItemLevel'
        return { ...e, type: x.type, kind: 'number', tier: x.tier, key, bound: r.pick(['min', 'max', 'exact']), value: r.chance(0.15) ? null : r.int(NUMBER_KEYS[key].min, NUMBER_KEYS[key].max) }
      }
      case 'move': {
        const x = r.pick(listed) as any
        const to = r.pick(blocks.filter((y: any) => y.type === x.type)) as any
        return { ...e, type: x.type, kind: 'move', base: r.pick(baseOf(x)), from: r.chance(0.2) ? '' : x.tier, to: r.chance(0.1) ? 'nope' : to.tier }
      }
      default: {
        const x = r.pick(listed) as any
        return { ...e, type: x.type, kind: 'item', tier: x.tier, base: r.pick(baseOf(x)), visibility: vis(), patch: r.chance(0.6) ? style(r) : {}, ...(r.chance(0.2) ? { anchor: (r.pick(others) as any)?.tier ?? '' } : {}), ...(r.chance(0.2) ? { pin: r.chance(0.5) } : {}) }
      }
    }
  })
}
export function randomBuild (r: Random, game: Game, names: string[], uniqueNames: string[]) {
  return {
    buildName: r.pick(['My build', 'Arc "Hierophant"', 'x\ny']),
    gems: r.some(['Arc', 'Vaal Arc', 'Spell Echo Support', 'Controlled Destruction Support', 'Arc of Surging', 'Clarity', 'Frostblink'], 0.6),
    linkColours: r.some(['B', 'B', 'B', 'G', 'R', 'W'], 0.7),
    uniqueBases: r.some(uniqueNames, 0.02),
    rareBases: Array.from({ length: r.int(0, 4) }, () => r.pick(names)),
    weaponClasses: r.some(gameWeaponClasses(), 0.15)
  }
}

export async function composer (game: Game) {
  const { own, cards } = await loadLists(game)
  const affixes = readJson('public/data/affix-tiers.json')
  const lists2 = game === 'poe2' ? readLists2([...Data.ITEMS_ITERATOR('"namespace":"')] as any) : null
  const NAMES = readFilterNames(readJson('public/data/poe2/filter-names.json'))!
  const day1 = readJson('public/data/poe2/day1-prices.json')
  const drops = readJson('public/data/tips/drops.json')
  const names = [...Data.ITEMS_ITERATOR('"namespace":"ITEM"')].map((i: any) => i.refName)
  const uniqueBase = game === 'poe2' ? [...own.bases!().keys()] : [...uniqueBases().keys()]
  const classes = [...new Set(own.lists.map((l: any) => l[1]).filter(Boolean))] as string[]

  const run = (x: Input, hold: any) => {
    const w: any = { ...seedLootFilterWidget(1), ownBase: true, fieldsGame: game, ...JSON.parse(JSON.stringify(x.config)) }
    w.neversink = { ...w.neversink, level: x.level }
    normalizeLootFilterWidget(w)
    const c = w.presets.currency
    const l = lookups(game, x.set, own, c.notAvg ?? [], c.bossIn ?? [], x.shake)
    const items = items1(x.set, x.shake)
    const divine = x.set === 'none' ? null : game === 'poe2' ? day1.divineChaos : 174
    const chaos = new Map<string, number>(day1.items.filter((r: any) => !r[2]).map((r: any, i: number) => [r[1], r[3] * day1.divineChaos * (x.shake ? x.shake[i % x.shake.length] : 1)]))
    const p2 = { divine, item: (n: string) => chaos.get(n) ?? null, unique: (n: string) => chaos.get(n) ?? null } as any
    const d = w.presets.dust
    const live = items.filter((i: any) => !i.day1)
    const out = composeFilter(`#TYPE: ${HEADS[x.level]}`, {
      presets: w.presets,
      rules: w.rules,
      edits: w.edits,
      buildRules: w.buildRules,
      build: x.build,
      safetyNet: w.safetyNet,
      prices: {
        lookup: l.lookup,
        loot: l.loot,
        safety: game === 'poe1' && x.set !== 'none' ? safetyLookup(items, randomDropsOnBase(drops)) : null,
        pricedTypes: game === 'poe1' ? new Set(live.map((i: any) => i.type)) : null,
        net2: game === 'poe2' && x.set !== 'none' ? doc => safetyNet2(doc, { lists: lists2!, prices: p2, line: { on: true, minDiv: DEFAULT_SAFETY2.minDiv } }) : null,
        chance: w.presets.chancing.on && l.loot ? chanceBases(l.loot, uniqueBase) : null,
        divine: w.presets.chancing.on ? divine : null
      },
      dustList: game === 'poe1' && d.on && d.fromPrices && live.length ? dustBases(dustUniques(), live, d.line, 82, basesWithoutDust()) : null,
      heldBack: v => isDismissed(w.netDismissed, v),
      stackHeld: (g, base) => w.netDismissed[`${g.type}|${base}`] != null,
      clusterPrices: l.clusters,
      cards,
      gems: l.gems,
      // As the store hands them over (store.ts compose).
      own: c.on ? own : null,
      ids: game === 'poe1' ? idGroups(affixes, DEFAULT_SEED, w.presets.weights.mult) : null,
      ownBase: true,
      stepHold: x.now != null ? { hold, league: 'Test', now: x.now, review: c.review } : null,
      startCap: x.start,
      game,
      gameNames: game === 'poe2' ? doc => keepGameNames(doc, NAMES) : null
    })
    return Object.assign(out, { w })
  }
  return { run, own, cards, names, uniqueBase, classes, affixes, divine: game === 'poe2' ? day1.divineChaos as number : 174, exalt: game === 'poe2' ? day1.items.find((r: any) => r[1] === 'Exalted Orb' && !r[2])[3] * day1.divineChaos as number : undefined }
}
