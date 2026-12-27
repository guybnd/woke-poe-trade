// What a build costs, and your character beside one: gear, gems, jewels, resistances,
// what to get next and the build file made of it. Read by crates/builds/tests/all/character.rs.
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { describe, expect, it, vi } from 'vitest'
import { nextTick, ref } from 'vue'
import { stageCosts } from '@/web/woke/pob-builds/build-costs'
import type { CostRow } from '@/web/woke/pob-builds/build-costs'
import * as mine from '@/web/woke/pob-builds/character'
import type { CharacterDiff, CharacterSnapshot } from '@/web/woke/pob-builds/character'
import { useCharacterDefences } from '@/web/woke/pob-builds/char-defences-view'
import { liveBuildPath, liveBuildXml, pobNativeText } from '@/web/woke/pob-builds/live-pob'
import { loadPassiveTree, passiveTreeJewelSlots } from '@/web/woke/pob-builds/passive-tree'
import { loadPoe2PassiveTree } from '@/assets/data/poe2/passive-tree'
import { toTreeNodes } from '@/web/woke/pob-builds/poe2/tree-nodes'
import { importCandidates, poe2CharacterDiff, poe2Defences, sha1Hex } from '@/web/woke/pob-builds/poe2/character'
import { itemSetsOf, loadoutOf, orderedGems, skillSetsOf } from '@/web/woke/pob-builds/build-model'
import { gemsReady } from '@/web/woke/pob-builds/gems'
import type { PobItem } from '@/web/woke/pob-builds/widget'
import { parseBuild } from '../../../../main/src/woke/pob-parse'
import { random, readJson, useGame } from '../loot/setup'

vi.mock('@/web/woke/personal', async () => { const { ref } = await import('vue'); return { personalSignedIn: ref(true) } })

// The look's modules set the page up as they load: a page that takes anything.
vi.hoisted(() => {
  const any: any = new Proxy(function () {}, { get: (_, k) => k === Symbol.toPrimitive ? () => '' : k === Symbol.iterator ? function * () {} : any, apply: () => any, construct: () => any })
  Object.assign(globalThis, { document: any, window: globalThis, localStorage: { getItem: () => null, setItem () {} }, addEventListener () {}, matchMedia: () => any })
})
// The app reads these over its own server.
vi.mock('@/web/woke/ui/tooltip/item-tip', async (whole) => { const { readJson } = await import('../loot/setup'); return { ...await whole<object>(), loadTipBases: async () => readJson('public/data/tips/bases.json'), loadTipGems: async () => readJson('public/data/tips/gems.json') } })

const save = (name: string, what: unknown) => fs.writeFileSync(path.join(__dirname, name), gzipSync(JSON.stringify(what), { level: 9 }))
const xmlsOf = (game: string) => (JSON.parse(gunzipSync(fs.readFileSync(path.join(__dirname, `../loot/build-${game}.json.gz`))).toString()) as { xmls: string[] }).xmls
// A made-up price by the name alone, the same on both sides: some have a range, some none.
const priceOf = (item: PobItem) => {
  let n = 7
  for (const c of new TextEncoder().encode(item.name)) n = (n * 31 + c) % 100003
  if (n % 5 === 0) return null
  return n % 3 === 0 ? { chaos: n % 997, high: n % 997 + 10 } : { chaos: n % 997 }
}
const cost = (c: CostRow) => [c.slot, c.item.name, c.price && [c.price.chaos, c.price.high ?? null]]
const told = (d: CharacterDiff) => ({
  gear: d.gear.map(r => [r.slot, r.build?.name ?? null, r.worn?.name ?? null, r.state]), off: d.gearOff,
  gems: d.gems.map(g => [g.slot, g.label, g.gems.map(x => [x.name, x.support, x.have]), g.extra]), missing: d.gemsMissing,
  tree: d.tree && [d.tree.added, d.tree.removed, d.tree.addedAscendancy, d.tree.addedNames.map(n => n.name), d.tree.removedNames.map(n => n.name)], title: d.treeTitle,
  jewels: d.jewels.map(j => [j.node, j.socket, j.build?.name ?? null, j.worn?.name ?? null, j.state])
})
const next = (d: CharacterDiff) => { const u = mine.upgradeList(d.gear, priceOf); return [u.rows.map(r => [r.slot, r.item.name, r.price && [r.price.chaos, r.price.high ?? null]]), u.chaos, u.atLeast] }

const LINES = ['+30% to Fire Resistance', '+12% to all Elemental Resistances', '+17% to Fire and Chaos Resistances', '+2% to all maximum Resistances', '+1% to maximum Cold Resistance', '+1% to all maximum Elemental Resistances', '-20% to Chaos Resistance',
  '+35 to Strength', '+20 to all Attributes', '+22 to Dexterity and Intelligence', '15% increased Strength', '8% increased Attributes', '+10% to Fire Resistance\n+3 to Intelligence', '+1.5% to Cold Resistance', 'You and nearby allies gain 9% to all Resistances',
  '+50 Dexterity Requirement', '40% reduced Attribute Requirements', '100% increased Attribute Requirements', 'Has no Attribute Requirements', '10% chance to gain +30% to Fire Resistance', '  +5 to Strength ']
const BASES = ['Vaal Axe', 'Karui Maul', 'Spine Bow', 'Broadhead Arrow Quiver', 'Titanium Spirit Shield', 'Harlequin Mask', 'Astral Plate', 'Two-Stone Ring (Fire/Cold)', 'Two-Stone Ring', 'Iron Ring', 'Agate Amulet', 'Siege Axe', 'Judgement Staff', 'Ezomyte Tower Shield', 'Nobody Hat']
const FITS: Record<string, number[]> = { 'Weapon 1': [0, 1, 2, 11, 12], 'Weapon 2': [3, 4, 11, 13], 'Weapon 1 Swap': [0, 2], Helmet: [5, 14], 'Body Armour': [6], 'Ring 1': [7, 8, 9], 'Ring 2': [7, 8, 9], Amulet: [10] }

describe('your character', () => {
  it('poe1', async () => {
    await useGame('poe1')
    await gemsReady
    const nodes = await loadPassiveTree()
    const slots = passiveTreeJewelSlots()
    const all = readJson('public/data/tree/passive-tree.json')
    const gemNames = Object.keys(readJson('public/data/tips/gems.json'))
    const auras = gemNames.filter(n => n.startsWith('Purity of') || n === 'Vaal Impurity of Fire')
    const uniques = [['Headhunter', 'Leather Belt'], ['Starforge', 'Infernal Sword'], ['Lioneye\'s Glare', 'Imperial Bow'], ['Aegis Aurora', 'Champion Kite Shield'], ['Replica Dreamfeather', 'Eternal Sword'], ['Foulborn Tabula Rasa', 'Simple Robe']]
    const r = random(21)
    const item = (slot: string): PobItem => {
      const kind = r.int(0, 9)
      const base = BASES[r.pick(FITS[slot] ?? [8])]
      const some = () => r.some(LINES, 0.13)
      const lines = { implicits: some(), mods: some() }
      const more = { ...(r.chance(0.3) ? { quality: r.int(1, 20) } : {}), ...(r.chance(0.3) ? { levelReq: r.int(1, 80) } : {}), ...(r.chance(0.3) ? { itemLevel: r.int(1, 90) } : {}), ...(r.chance(0.2) ? { corrupted: true } : {}), ...(r.chance(0.1) ? { mirrored: true } : {}), ...(r.chance(0.2) ? { influences: ['Shaper', 'Elder'].slice(r.int(0, 1)) } : {}) }
      const kinds = { ...(r.chance(0.5) ? { modKinds: lines.mods.map(() => r.pick(['', 'crafted', 'fractured'] as const)), implicitKinds: lines.implicits.map(() => r.pick(['', 'crafted'] as const)) } : {}) }
      const rest = { sockets: r.chance(0.4) ? 'R-G-B B' : '', ...lines, ...more, ...kinds }
      if (kind < 2) { const u = r.pick(uniques); return { rarity: kind ? 'UNIQUE' : 'RELIC', name: u[0], base: u[1], ...rest } as PobItem }
      if (kind < 4) return { rarity: 'MAGIC', name: `Hale ${base.replace(/ \(.*/, '')} of the <Fox> & "Bear"`, base: '', ...rest } as PobItem
      if (kind < 5) return { rarity: 'NORMAL', name: base, base: '', ...rest } as PobItem
      return { rarity: 'RARE', name: r.pick(['Doom Loop', ' doom loop', 'Grim Bite', 'Woe Grip']), base, ...rest } as PobItem
    }
    const SLOTS = [...Object.keys(FITS), 'Gloves', 'Boots', 'Belt', 'Flask 1', 'Flask 2']
    const gear = (p: number) => r.some(SLOTS, p).map(slot => ({ slot, item: item(slot) }))
    const builds = xmlsOf('poe1')
    const jewels = Object.keys(all.clusters.jewels)
    const cases = Array.from({ length: 150 }, (_, i) => {
      const x = i % builds.length
      const d = parseBuild(builds[x])
      // Some of the build's own things, so there is something the same.
      const l = loadoutOf(d, 90, 10)
      if (l.itemSet && r.chance(0.7)) l.itemSet.item.slots = gear(0.6)
      const theirs = l.itemSet?.item.slots ?? []
      const worn = [...gear(0.6).filter(g => !theirs.some(t => t.slot === g.slot && r.chance(0.6))), ...theirs.filter(() => r.chance(0.4)).map(g => ({ ...g, slot: g.slot === 'Ring 1' ? 'Ring 2' : g.slot }))]
      const mineGems = (l.skillSet?.item.groups ?? d.skills).filter(() => r.chance(0.7)).map(g => ({ slot: r.chance(0.7) ? g.slot : r.pick(SLOTS), gems: orderedGems(g).filter(() => r.chance(0.8)).map(q => ({ name: q.support && r.chance(0.7) ? `${q.name} Support` : q.name, level: r.chance(0.1) ? null : r.int(1, 23), quality: r.chance(0.2) ? null : r.int(0, 23), support: q.support === true, colour: 'w' })) }))
      if (r.chance(0.5)) mineGems.push({ slot: r.pick(SLOTS), gems: [{ name: r.pick(auras), level: r.int(1, 25), quality: 0, support: false, colour: 'w' }] })
      const ids = r.some([...nodes.keys()], 0.03)
      const socketed = r.some(slots, 0.2)
      const cluster = (): PobItem => { const base = r.pick(jewels); const s = r.pick(Object.values<any>(all.clusters.jewels[base].skills)); return { rarity: 'RARE', name: 'Doom Spark', base, sockets: '', implicits: [`Adds ${r.int(3, 9)} Passive Skills`, s.enchant.join('\n')], mods: ['Added Small Passive Skills also grant: +4 to Strength', 'Added Small Passive Skills also grant: +3% to Fire Resistance'] } as PobItem }
      const jewel = (): PobItem => ({ rarity: r.pick(['RARE', 'UNIQUE', 'MAGIC']), name: r.pick(['Grim Bliss', 'Watcher\'s Eye', 'Fine Cobalt Jewel']), base: r.pick(['Cobalt Jewel', 'Prismatic Jewel']), sockets: '', implicits: [], mods: r.some(LINES, 0.2), radius: 'Large' } as PobItem)
      const spec = l.tree
      if (spec) {
        spec.nodes = [...(spec.nodes ?? []), ...r.some([...nodes.keys()], 0.03), ...socketed.filter(() => r.chance(0.7))]
        spec.sockets = r.some([...new Set([...socketed, ...r.some(slots, 0.1)])], 0.6).map(node => ({ node, item: jewel() }))
        spec.jewels = spec.sockets.map(s => s.item)
      }
      const s: CharacterSnapshot = {
        version: 3, account: 'a', readAt: 1_790_000_000_000 + i * 86_400_123,
        character: { name: r.pick(['Mine', 'ünïcode_name', 'A<b>&"c"', '  ']), league: 'Standard', class: r.pick(['Witch', 'Necromancer', 'Raider', 'Ascendant', 'Nobody', 'Champion']), level: r.chance(0.05) ? null : r.int(1, 100) },
        gear: worn, gems: mineGems,
        tree: {
          nodes: [...ids, ...(r.chance(0.3) ? [70001, 70002] : [])], clusterNodes: r.some(Array.from({ length: 900 }, (_, n) => 0x10000 + n), 0.3),
          masteries: Object.fromEntries(ids.filter(id => nodes.get(id)?.kind === 'mastery').map(id => [id, Number(r.pick(Object.keys(all.masteryEffects)))])),
          jewels: socketed.map(n => ({ x: slots.indexOf(n), item: r.chance(0.4) ? cluster() : jewel() })), ...(r.chance(0.5) ? { classId: 3, ascendClassId: 2 } : {})
        }
      }
      const act = r.chance(0.1) ? null : r.int(1, 11)
      return { x, d, s, act }
    })
    const out = [] as unknown[]
    for (const { x, d, s, act } of cases) {
      mine.characterStatus.value = { snapshot: s, error: null, pending: false, auto: false, nextAutoAt: 0 }
      const details = ref(d)
      const view = useCharacterDefences(details as any, ref(90), ref(act), ref(undefined))
      if (!view.value) await vi.waitFor(() => { void view.value; if (!view.value) throw new Error('not yet') }, { timeout: 30_000 })
      await nextTick()
      const l = loadoutOf(d, 90, act)
      const v = view.value!
      const nums = (x: typeof v.now) => [Object.values(x.res), Object.values(x.max), Object.values(x.attr)]
      const diff = mine.characterDiff(s, d, nodes, 90, act)
      const asked = (l.skillSet?.item.groups ?? []).flatMap(g => g.gems).slice(0, 12)
      out.push({
        // The build as in goldens/loot, with these put in.
        x, sets: (d.itemSets ?? []).map(q => q.slots), trees: d.trees.map(t => [t.nodes ?? [], t.sockets ?? []]), s, act, diff: told(diff), next: next(diff),
        defences: [nums(v.now), v.withBuild && nums(v.withBuild), v.needs.map(n => [n.kind, n.what, n.short])],
        have: asked.map(g => { const h = mine.gemHave(g.name, g.level, g.quality); return [g.name, g.level, g.quality, h.have ? [h.behind, h.yours, h.lq] : null] }),
        path: liveBuildPath(s.character.name), xml: liveBuildXml(s, slots, 1_790_500_000_000),
        costs: stageCosts(d, priceOf).map(c => [c.title, c.uniques.map(cost), c.unpriced.map(cost), c.rares.map(cost), c.chaos, c.atLeast])
      })
    }
    save('character-poe1.json.gz', { cases: out })
    expect(out.length).toBe(150)
  }, 600_000)

  it('poe2', async () => {
    await useGame('poe2')
    // Not loadPassiveTree, which keeps the first game's.
    const nodes = toTreeNodes(await loadPoe2PassiveTree())
    const builds = xmlsOf('poe2')
    const r = random(22)
    const cases = builds.flatMap((_, x) => Array.from({ length: 2 }, () => {
      const y = r.chance(0.5) ? x : r.int(0, builds.length - 1)
      const [d, c] = [parseBuild(builds[x]), parseBuild(builds[y])]
      const pick = r.chance(0.4) ? { skillSet: r.pick(skillSetsOf(d))?.title, itemSet: r.pick(itemSetsOf(d))?.title } : undefined
      const me = { name: 'Mine', entry: {} as never, details: c }
      const diff = poe2CharacterDiff(me, d, nodes, pick)
      const v = poe2Defences(me, d)
      const side = (s: NonNullable<typeof v>['now'] | null) => s && [Object.values(s.res), Object.values(s.over), Object.values(s.attr)]
      return {
        x, y, pick: pick ?? null, diff: told(diff), next: next(diff), defences: v && [side(v.now), side(v.withBuild), v.needs.map(n => [n.attr, n.need, n.have])],
        costs: stageCosts(d, priceOf).map(q => [q.title, q.uniques.map(cost), q.unpriced.map(cost), q.rares.map(cost), q.chaos, q.atLeast])
      }
    }))
    const hash = await sha1Hex('Mïne')
    const entries = Array.from({ length: 40 }, (_, i) => ({ relPath: `f/${i}.xml`, name: r.pick(['mïne plan', 'other', 'MÏNE']), folder: 'f', mtime: r.int(1, 9), importHash: r.pick([hash, 'x', '', undefined]) }))
    const picks = ([[hash, 'Mïne', undefined], [hash, 'Mïne', 'f/7.xml'], [null, '', undefined], [null, '', 'f/3.xml']] as const).map(([h, n, p]) => [n, p ?? null, importCandidates(entries as never, h, n, p).map(b => b.relPath)])
    save('character-poe2.json.gz', { cases, entries, picks })
    expect(cases.length).toBeGreaterThan(200)
  }, 600_000)

  it('items as PoB keeps them', () => { expect(pobNativeText({ rarity: '', name: 'x', base: '', sockets: '', implicits: [], mods: [] } as never)).toContain('NORMAL') })
})
