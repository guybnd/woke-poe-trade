// The exact stash text and trade2 search the Map mods Planner makes for
// waystones, over the real waystone and stat data. PoE 1's are in
// ../planner-pins.test.ts.
import { beforeAll, describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import * as Data from '@/assets/data'
import { DEFAULT_POE2_PLANNER, poe2PlanRows, poe2PlanStashSearch, poe2PlanTradeQuery, poe2RatedAvoid, statLookups } from '@/web/woke/map-mods/poe2/planner'
import type { Poe2PlannerState } from '@/web/woke/map-mods/poe2/planner'
import type { WaystoneData, WaystoneFamily } from '@/web/woke/map-mods/poe2/waystone-rules'

beforeAll(async () => {
  Data.useGameData('poe2')
  await Data.init('en')
}, 60_000)

const mods = (JSON.parse(readFileSync(join(__dirname, '../../../public/data/poe2/waystone-mods.json'), 'utf8')) as WaystoneData).waystone
const universe = mods.map(f => f.lines.join('\n'))
// As Poe2Planner.vue looks a mod's stat up.
function statOf (mod: WaystoneFamily): string | null {
  for (const text of statLookups(mod)) {
    const ids = Data.STAT_BY_MATCH_STR(text)?.stat.trade?.ids
    const id = (mod.source === 'desecrated' ? ids?.desecrated?.[0] : null) ?? ids?.explicit?.[0]
    if (id) return id
  }
  return null
}

function both (patch: Partial<Poe2PlannerState>, tick: number, bad: string[] = []) {
  const state = { ...DEFAULT_POE2_PLANNER, ...patch }
  const rows = poe2PlanRows(mods, state.goal)
  const ticked = new Set(rows.slice(0, tick).map(r => r.key))
  const avoid = poe2RatedAvoid(mods, rows, Object.fromEntries(bad.map(m => [m, 'deadly' as const])))
  const { text, length, tooLong, problem, tokens } = poe2PlanStashSearch(rows, ticked, state, universe, avoid)
  return { trade: JSON.stringify(poe2PlanTradeQuery(rows, ticked, state, statOf, avoid)), stash: { text, length, tooLong, problem, tokens } }
}

describe('waystone planner searches, exactly', () => {
  it('2 of 3 with a total and a tier', () => {
    expect(both({ need: 2, total: 80 }, 3)).toMatchInlineSnapshot(`
      {
        "stash": {
          "length": 109,
          "problem": undefined,
          "text": ""'ve us|are ma" "'ve us|al bos" "are ma|al bos" "!al dep|al aby" "em rarity: \\+([8-9][0-9]|[1-9][0-9][0-9])%"",
          "tokens": {
            "Abysses lead to an Abyssal Boss": "al bos",
            "Abysses lead to an Abyssal Depths": "al dep",
            "Area contains # additional Abysses": "al aby",
            "Players are Marked for Death for # seconds": "are ma",
            "Players have #% less Movement and Skill Speed for each time they've used a Skill Recently": "'ve us",
          },
          "tooLong": false,
        },
        "trade": "{"filters":{"type_filters":{"filters":{"category":{"option":"map.waystone"}}},"map_filters":{"filters":{"map_tier":{"min":15},"map_iir":{"min":80}}}},"stats":[{"type":"not","filters":[{"id":"desecrated.stat_2278777540"},{"id":"desecrated.stat_3490187949"}]},{"type":"count","value":{"min":2},"filters":[{"id":"desecrated.stat_4274247770"},{"id":"desecrated.stat_436406826"},{"id":"desecrated.stat_2399592398"}]}]}",
      }
    `)
  })

  it('drop chance past 999%, any tier, with a Bad mod the list leaves out', () => {
    expect(both({ goal: 'waystones', need: 1, suf: 1, total: 300, tier: 0 }, 2, ['Rare Monsters have # additional Modifier'])).toMatchInlineSnapshot(`
      {
        "stash": {
          "length": 249,
          "problem": undefined,
          "text": ""age fo|ana si" "!asping|% maxi|all mo|always|al inc|are sp|al pro|and mo|ain mo|ea hav|are ma|'ve us|damage$|ed exp|ach cl|al dep|es spa|al aby|% elem|ed are|akness|enfeeb|al cha|and en|ber of" "op chance: \\+([3-9][0-9][0-9]|[1-9][0-9][0-9][0-9])%"",
          "tokens": {
            "#% increased Monster Damage": "damage$",
            "#% maximum Player Resistances": "% maxi",
            "Abyss Pits have #% chance to spawn all Monsters as at least Magic": "all mo",
            "Abyss Pits in Area always have Rewards": "always",
            "Abyssal Monsters grant #% increased Experience": "ed exp",
            "Abyssal Monsters have increased Difficulty and Reward for each closed Pit": "ach cl",
            "Abysses lead to an Abyssal Depths": "al dep",
            "Abysses spawn #% increased Monsters": "es spa",
            "Area contains # additional Abysses": "al aby",
            "Area contains an additional Incubator Queen": "al inc",
            "Area has patches of Mana Siphoning Ground": "ana si",
            "Area is overrun by the Abyssal": "are sp",
            "Monster Damage Penetrates #% Elemental Resistances": "% elem",
            "Monsters fire # additional Projectiles": "al pro",
            "Monsters have #% increased Area of Effect": "ed are",
            "Monsters have #% increased Attack, Cast and Movement Speed": "and mo",
            "Monsters inflict # Grasping Vine on Hit": "asping",
            "Natural Rare Monsters in Area Eat the Souls of slain Monsters in their Presence": "ain mo",
            "Natural Rare Monsters in Area have # extra Abyssal Modifier": "ea hav",
            "Players and their Minions deal no damage for # out of every # seconds": "age fo",
            "Players are Marked for Death for # seconds": "are ma",
            "Players are periodically Cursed with Elemental Weakness": "akness",
            "Players are periodically Cursed with Enfeeble": "enfeeb",
            "Players are periodically Cursed with Temporal Chains": "al cha",
            "Players have #% less Movement and Skill Speed for each time they've used a Skill Recently": "'ve us",
            "Players have #% less Recovery Rate of Life and Energy Shield": "and en",
            "Rare Monsters have # additional Modifier": "ber of",
          },
          "tooLong": false,
        },
        "trade": "{"filters":{"type_filters":{"filters":{"category":{"option":"map.waystone"}}},"map_filters":{"filters":{"map_bonus":{"min":300}}}},"stats":[{"type":"not","filters":[{"id":"desecrated.stat_1751584857"},{"id":"explicit.stat_3376488707"},{"id":"desecrated.stat_4157613372"},{"id":"desecrated.stat_4256531808"},{"id":"desecrated.stat_1827854662"},{"id":"desecrated.stat_2741291867"},{"id":"explicit.stat_1309819744"},{"id":"explicit.stat_3909654181"},{"id":"desecrated.stat_1266185101"},{"id":"desecrated.stat_1168851547"},{"id":"desecrated.stat_436406826"},{"id":"desecrated.stat_4274247770"},{"id":"explicit.stat_1890519597"},{"id":"desecrated.stat_2975078312"},{"id":"desecrated.stat_360553763"},{"id":"desecrated.stat_2278777540"},{"id":"desecrated.stat_944630113"},{"id":"desecrated.stat_3490187949"},{"id":"explicit.stat_1898978455"},{"id":"explicit.stat_1708461270"},{"id":"explicit.stat_554690751"},{"id":"explicit.stat_2029171424"},{"id":"explicit.stat_1629357380"},{"id":"explicit.stat_4181072906"},{"id":"explicit.stat_2550456553"}]},{"type":"count","value":{"min":1},"filters":[{"id":"desecrated.stat_2408625104"},{"id":"desecrated.stat_3190283174"}]},{"type":"count","value":{"min":1},"filters":[{"id":"desecrated.stat_2408625104"},{"id":"desecrated.stat_3190283174"}]}]}",
      }
    `)
  })

  it("every mod ticked: the groups are cut to the trade site's 35 filters", () => {
    const { trade, stash } = both({ goal: 'waystones', need: 9, pre: 5, suf: 5 }, 99)
    expect({ trade, stash }).toMatchInlineSnapshot(`
      {
        "stash": {
          "length": 0,
          "problem": "Too many combinations for a stash search.",
          "text": "",
          "tokens": {
            "#% increased Monster Damage": "damage$",
            "#% maximum Player Resistances": "% maxi",
            "Abyss Pits have #% chance to spawn all Monsters as at least Magic": "all mo",
            "Abyss Pits in Area always have Rewards": "always",
            "Abyssal Monsters grant #% increased Experience": "ed exp",
            "Abyssal Monsters have increased Difficulty and Reward for each closed Pit": "ach cl",
            "Abysses lead to an Abyssal Depths": "al dep",
            "Abysses spawn #% increased Monsters": "es spa",
            "Area contains # additional Abysses": "al aby",
            "Area contains an additional Incubator Queen": "al inc",
            "Area has patches of Mana Siphoning Ground": "ana si",
            "Area is overrun by the Abyssal": "are sp",
            "Monster Damage Penetrates #% Elemental Resistances": "% elem",
            "Monsters fire # additional Projectiles": "al pro",
            "Monsters have #% increased Area of Effect": "ed are",
            "Monsters have #% increased Attack, Cast and Movement Speed": "and mo",
            "Monsters inflict # Grasping Vine on Hit": "asping",
            "Natural Rare Monsters in Area Eat the Souls of slain Monsters in their Presence": "ain mo",
            "Natural Rare Monsters in Area have # extra Abyssal Modifier": "ea hav",
            "Players and their Minions deal no damage for # out of every # seconds": "age fo",
            "Players are Marked for Death for # seconds": "are ma",
            "Players are periodically Cursed with Elemental Weakness": "akness",
            "Players are periodically Cursed with Enfeeble": "enfeeb",
            "Players are periodically Cursed with Temporal Chains": "al cha",
            "Players have #% less Movement and Skill Speed for each time they've used a Skill Recently": "'ve us",
            "Players have #% less Recovery Rate of Life and Energy Shield": "and en",
          },
          "tooLong": true,
        },
        "trade": "{"filters":{"type_filters":{"filters":{"category":{"option":"map.waystone"}}},"map_filters":{"filters":{"map_tier":{"min":15}}}},"stats":[{"type":"count","value":{"min":9},"filters":[{"id":"desecrated.stat_2408625104"},{"id":"desecrated.stat_3190283174"},{"id":"desecrated.stat_1751584857"},{"id":"explicit.stat_3376488707"},{"id":"desecrated.stat_4157613372"},{"id":"desecrated.stat_4256531808"},{"id":"desecrated.stat_1827854662"},{"id":"desecrated.stat_2741291867"},{"id":"explicit.stat_1309819744"},{"id":"explicit.stat_3909654181"},{"id":"desecrated.stat_1266185101"},{"id":"desecrated.stat_1168851547"},{"id":"desecrated.stat_436406826"},{"id":"desecrated.stat_4274247770"},{"id":"explicit.stat_1890519597"},{"id":"desecrated.stat_2975078312"},{"id":"desecrated.stat_360553763"},{"id":"desecrated.stat_2278777540"},{"id":"desecrated.stat_944630113"},{"id":"desecrated.stat_3490187949"},{"id":"explicit.stat_1898978455"},{"id":"explicit.stat_1708461270"},{"id":"explicit.stat_554690751"},{"id":"explicit.stat_2029171424"},{"id":"explicit.stat_1629357380"},{"id":"explicit.stat_4181072906"}]},{"type":"count","value":{"min":5},"filters":[{"id":"desecrated.stat_4157613372"},{"id":"desecrated.stat_4256531808"},{"id":"desecrated.stat_1827854662"},{"id":"desecrated.stat_2741291867"},{"id":"explicit.stat_1309819744"},{"id":"explicit.stat_3909654181"},{"id":"desecrated.stat_1168851547"},{"id":"explicit.stat_1890519597"},{"id":"desecrated.stat_2975078312"}]}]}",
      }
    `)
    expect(JSON.parse(trade).stats.reduce((n: number, s: { filters: unknown[] }) => n + s.filters.length, 0)).toBe(35)
  })

  it('counts the ticks cannot meet', () => {
    expect(both({ need: 3 }, 1)).toMatchInlineSnapshot(`
      {
        "stash": {
          "length": 0,
          "problem": "Tick at least 3 mods.",
          "text": "",
          "tokens": {},
          "tooLong": false,
        },
        "trade": "null",
      }
    `)
  })
})
