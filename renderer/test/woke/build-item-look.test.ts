// Path of Building items in the build windows, in PoE 1 and PoE 2: a relic
// reads as the unique it is, the Character tab's rows draw both games' items,
// and PoE 1's gem chips there have the game's gem tooltip.
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { createSSRApp, h, ref, shallowRef } from 'vue'
import type { Component } from 'vue'
import { renderToString } from 'vue/server-renderer'
import type { CharacterDiff } from '@/web/woke/pob-builds/character'
import type { PobItem } from '@/web/woke/pob-builds/widget'
import { pobItemLabel, pobRarityClass } from '@/web/woke/pob-builds/item-look'
import { passiveFrame } from '@/web/woke/ui/tooltip/passive-frame'

const item = (rarity: PobItem['rarity'], name: string, base: string): PobItem => ({ rarity, name, base, sockets: '', implicits: [], mods: [] })
// A real unique and rare from each game, the unique as a relic (Foil).
const ITEMS = {
  poe1: { relic: item('RELIC', 'Goldrim', 'Leather Cap'), rare: item('RARE', 'Doom Shell', 'Vaal Regalia'), slot: 'Helmet' },
  poe2: { relic: item('RELIC', 'Gale Stride', 'Threaded Shoes'), rare: item('RARE', 'Doom Track', 'Wayfarer Jacket'), slot: 'Boots' }
}

const diff = shallowRef<CharacterDiff | null>(null)
const gameMock = vi.hoisted(() => ({ value: 'poe1' as 'poe1' | 'poe2' }))
vi.mock('@/web/woke/game', () => ({ activeGame: gameMock, gameProfile: () => ({}), gameCollection: (n: string) => n }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ language: 'en', realm: 'pc-ggg', widgets: [] }),
  saveConfig: () => {},
  updateConfig: () => {},
  pushHostConfig: () => {},
  poeWebApi: () => 'www.pathofexile.com',
  defaultConfig: () => ({ widgets: [] })
}))
vi.mock('@/web/woke/pob-builds/unique-price', () => ({ useUniquePrice: () => ({ divine: ref(200), priceOf: () => ({ chaos: 5 }), fetch: () => {} }) }))
vi.mock('@/web/woke/pob-builds/character', async (orig) => ({ ...await orig<object>(), useCharacterDiff: () => diff }))
vi.mock('@/web/woke/pob-builds/poe2/character', async (orig) => ({ ...await orig<object>(), usePoe2CharacterDiff: () => diff }))
// The item tooltip marks its element once mounted, which a server render never is.
vi.mock('@/web/woke/ui/tooltip/item-tip', async (orig) => ({
  ...await orig<object>(),
  vItemTip: { getSSRProps: ({ value }: { value: { name: string, type?: string } }) => ({ 'data-tip-of': `${value.type}:${value.name}` }) }
}))

async function render (c: Component, props: Record<string, unknown>) {
  return (await renderToString(createSSRApp({ render: () => h(c, props) }))).replace(/<!--[\s\S]*?-->/g, '')
}
// The classes of the element showing exactly this text.
const classOf = (html: string, text: string) => [...html.matchAll(/<span class="([^"]*)"[^>]*>([^<]*)<\/span>/g)].find(m => m[2] === text)?.[1].split(' ')

beforeAll(async () => {
  // Just what theme.ts and scale.ts touch as they load.
  vi.stubGlobal('document', { documentElement: { style: { setProperty: () => {} }, classList: { add: () => {}, toggle: () => {}, remove: () => {} }, dataset: {} }, addEventListener: () => {}, querySelector: () => null, querySelectorAll: () => [] })
  vi.stubGlobal('window', globalThis)
  vi.stubGlobal('addEventListener', () => {})
})
afterEach(() => { diff.value = null })

describe.each(['poe1', 'poe2'] as const)('build windows in %s', (game) => {
  const { relic, rare, slot } = ITEMS[game]
  beforeAll(async () => {
    gameMock.value = game
    const Data = await import('@/assets/data')
    Data.useGameData(game)
    await Data.init('en')
  }, 60_000)

  it("the next step's gear shows a relic in the unique colour, by its name", async () => {
    const { default: NextSection } = await import('@/web/woke/pob-builds/NextSection.vue')
    const html = await render(NextSection, { config: {}, tree: null, diff: null, gems: null, gear: { title: 'Act 3', changes: [{ slot, now: relic }, { slot: 'Body Armour', now: rare }] } })
    expect(classOf(html, relic.name)).toContain('w-rarity-unique')
    expect(html).not.toContain('w-rarity-relic')
    expect(classOf(html, rare.base)).toContain('w-rarity-rare')
  }, 60_000)

  it('the Character tab shows a relic as a unique, to buy and in the gear', async () => {
    const { default: Tab } = game === 'poe1'
      ? await import('@/web/woke/pob-builds/CharacterTab.vue')
      : await import('@/web/woke/pob-builds/poe2/CharacterTabPoe2.vue')
    const gem = game === 'poe1' ? 'Spell Echo Support' : 'Controlled Destruction'
    diff.value = {
      gear: [{ slot, build: relic, worn: null, state: 'missing' }, { slot: 'Body Armour', build: rare, worn: rare, state: 'match' }],
      gearOff: 1,
      gems: [{ slot, gems: [{ name: gem, support: true, have: false }], extra: ['Arc'], missing: 1 }] as unknown as CharacterDiff['gems'],
      gemsMissing: 1,
      tree: null,
      treeTitle: null,
      jewels: [{ node: 1, socket: '', build: relic, worn: null, state: 'missing' }]
    }
    const html = await render(Tab as Component, { config: {}, details: {}, pick: undefined, relPath: 'x.xml' })
    expect(html).toContain('Next to buy')
    expect(html.match(/w-rarity-unique/g)).toHaveLength(3)
    expect(html).not.toContain('w-rarity-relic')
    expect(classOf(html, 'empty')).toContain('w-faint')
    expect(html).toContain(game === 'poe1' ? '>Cluster</span>' : '>Socket</span>')
    expect(html.includes('data-testid="poe2-char-buy"')).toBe(game === 'poe2')
    // Every gem named has the game's gem tooltip.
    expect(html).toContain('data-tip-of="SkillGem:Arc"')
    expect(html).toMatch(game === 'poe1' ? /data-tip-of="SkillGem:Spell Echo( Support)?"/ : /data-tip-of="SkillGem:Controlled Destruction"/)
  }, 60_000)
})

describe('item and passive looks', () => {
  it('colours and names an item by its rarity', () => {
    expect((['NORMAL', 'MAGIC', 'RARE', 'UNIQUE', 'RELIC'] as const).map(r => pobRarityClass(item(r, 'n', 'b'))))
      .toEqual(['w-rarity-normal', 'w-rarity-magic', 'w-rarity-rare', 'w-rarity-unique', 'w-rarity-unique'])
    expect(pobRarityClass(null)).toBe('w-dim')
    expect(pobRarityClass(null, 'w-faint')).toBe('w-faint')
    expect(pobItemLabel(item('RARE', 'Doom Shell', 'Vaal Regalia'))).toBe('Vaal Regalia')
    expect(pobItemLabel(item('RELIC', 'Goldrim', 'Leather Cap'))).toBe('Goldrim')
  })

  it('frames a passive by its kind, build trees and atlas alike', () => {
    expect(['key', 'keystone'].map(kind => passiveFrame({ kind }))).toEqual(['unique', 'unique'])
    expect(['notable', 'jewel', 'wormhole'].map(kind => passiveFrame({ kind }))).toEqual(['rare', 'rare', 'rare'])
    expect(['small', 'start', 'ascstart', 'mastery', 'asc'].map(kind => passiveFrame({ kind }))).toEqual(Array(5).fill('normal'))
    expect(passiveFrame({ kind: 'asc', name: 'Headhunter' })).toBe('rare')
    expect(passiveFrame({ kind: 'asc', name: '' })).toBe('normal')
  })
})
