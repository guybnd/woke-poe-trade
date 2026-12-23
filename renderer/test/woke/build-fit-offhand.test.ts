// The price check's "compare to your build" chip on an off-hand while the
// build holds a two-handed weapon.
import fs from 'fs'
import path from 'path'
import { beforeAll, expect, it, vi } from 'vitest'
import { computed, createSSRApp, effectScope, reactive, ref, ssrContextKey } from 'vue'

import * as Data from '@/assets/data'
import { useGameReader } from '@/parser/Parser'
import { activeGame } from '@/web/woke/game'
import BuildFitChip from '@/web/woke/pob-builds/BuildFitChip.vue'
import { parseBuild } from '../../../main/src/woke/pob-parse'
import { fixture, loadGameData, parseItem } from '../helpers/game-data'

const details = ref<unknown>(null)
vi.mock('@/web/woke/pob-builds/active', () => ({
  useActiveBuild: () => ({
    details, level: ref(90), act: ref(10), charName: ref(''), loadout: ref(undefined), className: ref('Templar'), relPath: ref('a.xml')
  })
}))
vi.mock('@/web/woke/personal', () => ({ personalSignedIn: computed(() => false) }))

const tree = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../public/data/poe2/passive-tree.json'), 'utf8')) as { nodes: Array<{ id: number, name: string, stats: string[] }> }
beforeAll(loadGameData)

const build = (weapon: string, helmet = '', nodes = '') => parseBuild(`<PathOfBuilding><Build level="90" className="Templar" ascendClassName="Inquisitor" mainSocketGroup="1"/>
<Items activeItemSet="1"><Item id="1">
Rarity: RARE
Dread Song
${weapon}
Item Level: 84
Implicits: 0
+64 to maximum Life
</Item>${helmet && `<Item id="2">
Rarity: UNIQUE
${helmet}
Implicits: 0
You can wield Two-Handed Axes, Maces and Swords in one hand
</Item>`}<ItemSet id="1" title="Default"><Slot name="Weapon 1" itemId="1"/>${helmet && '<Slot name="Helmet" itemId="2"/>'}</ItemSet></Items>
<Tree activeSpec="1"><Spec title="Default" nodes="${nodes}"/></Tree></PathOfBuilding>`)

const SHIELD = ['Item Class: Shields', 'Rarity: Rare', 'Grim Ward', 'Titanium Spirit Shield', '--------', 'Energy Shield: 80', '--------',
  'Item Level: 84', '--------', '{ Prefix Modifier "Healthy" (Tier: 8) — Life }', '+24(20-29) to maximum Life'].join('\n')

const QUIVER = ['Item Class: Quivers', 'Rarity: Rare', 'Grim Barb', 'Broadhead Arrow Quiver', '--------',
  'Item Level: 84', '--------', '{ Prefix Modifier "Healthy" (Tier: 8) — Life }', '+24(20-29) to maximum Life'].join('\n')

function verdict (weapon: string, checked = SHIELD, helmet = '', nodes = '') {
  details.value = build(weapon, helmet, nodes)
  const app = createSSRApp({ render: () => null }).provide(ssrContextKey, { modules: new Set() })
  const comp = BuildFitChip as unknown as { setup: (p: unknown, c: unknown) => Record<string, any> }
  const state = app.runWithContext(() => effectScope(true).run(() => comp.setup(reactive({ item: parseItem(checked) }), { expose () {}, emit () {}, slots: {}, attrs: {} }))!)
  const s = state.swap
  return (s && 'value' in s ? s.value : s) as { label: string, result: { verdict: string, summary: string } } | null
}

it('an empty off-hand beside a one-handed weapon takes a shield', () => {
  expect(verdict('Imbued Wand')?.result.verdict).toBe('better')
})
it('a shield is a trade-off for a build that holds a staff', () => {
  expect(verdict('Maelström Staff')?.result.verdict).toBe('mixed')
})
it('a quiver goes with a bow', () => {
  expect(verdict('Spine Bow', QUIVER)?.result.verdict).toBe('better')
})

it('PoE 2: a buckler is a trade-off beside a crossbow, and fits beside a spear', async () => {
  Data.useGameData('poe2')
  activeGame.value = 'poe2'
  await Data.init('en')
  useGameReader((await import('@/parser/poe2/steps')).POE2_READER)
  try {
    const buckler = fixture('poe2/RareBuckler.txt')
    expect(verdict('Siege Crossbow', buckler)?.result.verdict).toBe('mixed')
    expect(verdict('Hardwood Spear', buckler)?.result.verdict).toBe('better')
    // Giant's Blood and The Bringer of Rain hold a two-handed mace in one hand, not a staff.
    const keystone = tree.nodes.find(n => n.name === "Giant's Blood")!
    expect(keystone.stats[0]).toContain('You can wield Two-Handed Axes, Maces and Swords in one hand')
    const blood = String(keystone.id)
    expect(verdict('Temple Maul', buckler)?.result.verdict).toBe('mixed')
    expect(verdict('Temple Maul', buckler, '', blood)?.result.verdict).toBe('better')
    expect(verdict('Temple Maul', buckler, 'The Bringer of Rain\nDecorated Helm')?.result.verdict).toBe('better')
    expect(verdict('Siege Crossbow', buckler, '', blood)?.result.verdict).toBe('mixed')
  } finally {
    activeGame.value = 'poe1'
    useGameReader(null)
    Data.useGameData('poe1')
    await Data.init('en')
  }
}, 60_000)
