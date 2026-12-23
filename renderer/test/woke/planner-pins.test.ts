// The exact stash text and trade search the Map mods Planner makes for T17
// maps, over the real map bonus data. PoE 2's are in poe2/planner-pins.test.ts.
import { beforeAll, describe, expect, it } from 'vitest'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { loadGameData } from '../helpers/game-data'
import { allMapNames } from '@/web/woke/map-mods/data'
import type { MapBonusData } from '@/web/woke/map-mods/bonuses'
import { DEFAULT_PLANNER, planRows, planStashSearch, planTradeQuery, planUniverse, ratedAvoid } from '@/web/woke/map-mods/planner'
import type { PlannerState } from '@/web/woke/map-mods/planner'

beforeAll(loadGameData)

const data = JSON.parse(readFileSync(join(__dirname, '../../public/data/map-bonuses.json'), 'utf8')) as MapBonusData
const PICK = ['Fecund', 'Ultimate', 'of Imbibing', 'of the Juggernaut']

function both (patch: Partial<PlannerState>, pick: string[] | null, bad: string[] = []) {
  const state = { ...DEFAULT_PLANNER, ...patch }
  const rows = planRows(data, state.goal)
  const ticked = new Set(pick ?? rows.map(r => r.key))
  const ratings = Object.fromEntries(bad.map(m => [m, 'deadly' as const]))
  const avoid = ratedAvoid(data, rows, ratings)
  return {
    trade: JSON.stringify(planTradeQuery(rows, ticked, state, avoid)),
    stash: planStashSearch(rows, ticked, state, planUniverse(data), allMapNames(), avoid)
  }
}

describe('T17 planner searches, exactly', () => {
  it('2 of 4 with a suffix and a total', () => {
    expect(both({ need: 2, suf: 1, total: 100 }, PICK)).toMatchInlineSnapshot(`
      {
        "stash": {
          "length": 163,
          "minToken": 6,
          "text": ""er lif|be stu|are as" "er lif|be stu|are ta" "er lif|are as|are ta" "be stu|are as|are ta" "be stu|are ta" "!debuff|applie|al tho|ack da" "ncy: .[1-9][0-9][0-9]%"",
          "tokens": {
            "Diluted": "applie",
            "Fecund": "er lif",
            "Punishing": "al tho",
            "Stalwart": "ack da",
            "Ultimate": "are as",
            "of Defiance": "debuff",
            "of Imbibing": "are ta",
            "of the Juggernaut": "be stu",
          },
          "tooLong": false,
        },
        "trade": "{"filters":{"type_filters":{"filters":{"category":{"option":"map"}}},"map_filters":{"filters":{"map_tier":{"min":17,"max":17}}}},"stats":[{"type":"and","filters":[{"id":"pseudo.pseudo_map_more_currency_drops","value":{"min":100}}]},{"type":"not","filters":[{"id":"explicit.stat_1200027417"},{"id":"explicit.stat_1207482628"},{"id":"explicit.stat_3278889477"},{"id":"explicit.stat_881836292"}]},{"type":"count","value":{"min":2},"filters":[{"id":"explicit.stat_95249895"},{"id":"explicit.stat_1041951480"},{"id":"explicit.stat_3052102815"},{"id":"explicit.stat_4102870672"}]},{"type":"count","value":{"min":1},"filters":[{"id":"explicit.stat_1041951480"},{"id":"explicit.stat_4102870672"}]}]}",
      }
    `)
  })

  it('pack size, with a mod rated avoid that the list leaves out', () => {
    expect(both({ goal: 'p', need: 1, pre: 1, total: 40 }, null, ['Players have #% less effect of Flasks applied to them'])).toMatchInlineSnapshot(`
      {
        "stash": {
          "length": 134,
          "minToken": 6,
          "text": ""drowni|en int|ble te|% to a|earing|accomp|-touch|ea tem" "drowni|earing|accomp|-touch" "!applie" "ze: .([4-9][0-9]|[1-9][0-9][0-9])%"",
          "tokens": {
            "Diluted": "applie",
            "Hungering": "drowni",
            "Searing": "earing",
            "Synthetic": "accomp",
            "Valdo's": "-touch",
            "of Collection": "en int",
            "of Decaying": "ble te",
            "of Exposure": "% to a",
            "of Persistence": "ea tem",
          },
          "tooLong": false,
        },
        "trade": "{"filters":{"type_filters":{"filters":{"category":{"option":"map"}}},"map_filters":{"filters":{"map_tier":{"min":17,"max":17},"map_packsize":{"min":40}}}},"stats":[{"type":"not","filters":[{"id":"explicit.stat_1207482628"}]},{"type":"count","value":{"min":1},"filters":[{"id":"explicit.stat_25225034"},{"id":"explicit.stat_1594156261"},{"id":"explicit.stat_1943574423"},{"id":"explicit.stat_3376488707"},{"id":"explicit.stat_2073168229"},{"id":"explicit.stat_4150353141"},{"id":"explicit.stat_2931889194"},{"id":"explicit.stat_1593763475"}]},{"type":"count","value":{"min":1},"filters":[{"id":"explicit.stat_25225034"},{"id":"explicit.stat_2073168229"},{"id":"explicit.stat_4150353141"},{"id":"explicit.stat_2931889194"}]}]}",
      }
    `)
  })

  it("every mod ticked, the rest avoided: the groups are cut to the trade site's 35 filters", () => {
    const { trade, stash } = both({ need: 8, pre: 4, suf: 3, total: 50 }, null, planUniverse(data))
    expect({ trade, stash }).toMatchInlineSnapshot(`
      {
        "stash": {
          "length": 381,
          "minToken": 3,
          "text": ""deb" "hem" "ife$" "nno" "efl" "ck at" "awb" "eor" "hem|ife$" "hem|efl" "hem|ck at" "hem|awb" "ife$|efl" "ife$|ck at" "ife$|awb" "efl|ck at" "efl|awb" "ck at|awb" "!ime|pow|enz|ndu|to al|ed ar|ke ch|iso|er damage$|eld$|pos|ppr|ana|bil|ss ar|kes|num|uff$|asp|ola|ent$|os da|eed$|efe|rbs|uct|eez|^buf|% e|acl|-to|acc|ear|erf|ctu|aur|ily|byr|atc" "ncy: .([5-9][0-9]|[1-9][0-9][0-9])%"",
          "tokens": {
            "Afflicting": "eez",
            "Antagonist's": "num",
            "Buffered": "eld$",
            "Chaining": "ime",
            "Diluted": "hem",
            "Enthralled": "pos",
            "Fecund": "ife$",
            "Fleet": "eed$",
            "Grasping": "asp",
            "Hungering": "rbs",
            "Labyrinth's": "byr",
            "Magnifying": "ed ar",
            "Oppressive": "ppr",
            "Prismatic": "ent$",
            "Profane": "os da",
            "Protected": "uct",
            "Punishing": "efl",
            "Savage": "er damage$",
            "Searing": "ear",
            "Stalwart": "ck at",
            "Synthetic": "acc",
            "Ultimate": "awb",
            "Valdo's": "-to",
            "Volatile": "ola",
            "of Collection": "erf",
            "of Congealment": "ana",
            "of Curses": "bil",
            "of Deadliness": "ke ch",
            "of Decaying": "acl",
            "of Defiance": "deb",
            "of Domination": "uff$",
            "of Endurance": "ndu",
            "of Exposure": "to al",
            "of Frenzy": "enz",
            "of Imbibing": "eor",
            "of Impotence": "ss ar",
            "of Marking": "atc",
            "of Miring": "efe",
            "of Penetration": "% e",
            "of Persistence": "ily",
            "of Power": "pow",
            "of Splinters": "ctu",
            "of Toughness": "kes",
            "of Transience": "^buf",
            "of Treachery": "aur",
            "of Venom": "iso",
            "of the Juggernaut": "nno",
          },
          "tooLong": true,
        },
        "trade": "{"filters":{"type_filters":{"filters":{"category":{"option":"map"}}},"map_filters":{"filters":{"map_tier":{"min":17,"max":17}}}},"stats":[{"type":"and","filters":[{"id":"pseudo.pseudo_map_more_currency_drops","value":{"min":50}}]},{"type":"not","filters":[{"id":"explicit.stat_3183973644"},{"id":"explicit.stat_1103106414"},{"id":"explicit.stat_3900284865"},{"id":"explicit.stat_4067268731"},{"id":"explicit.stat_3376488707"},{"id":"explicit.stat_1708461270"},{"id":"explicit.stat_2753083623"},{"id":"explicit.stat_3350803563"},{"id":"explicit.stat_1890519597"},{"id":"explicit.stat_2887760183"},{"id":"explicit.stat_2588474575"},{"id":"explicit.stat_2138205941"},{"id":"explicit.stat_2946888410"},{"id":"explicit.stat_1366534040"},{"id":"explicit.stat_2312028586"},{"id":"explicit.stat_337935900"},{"id":"explicit.stat_3126771445"},{"id":"explicit.stat_872972810"},{"id":"explicit.stat_1751584857"},{"id":"explicit.stat_1706239920"},{"id":"explicit.stat_4062840317"},{"id":"explicit.stat_1840747977"},{"id":"explicit.stat_2306522833"},{"id":"explicit.stat_943960754"},{"id":"explicit.stat_25225034"},{"id":"explicit.stat_839186746"},{"id":"explicit.stat_2919181457"},{"id":"explicit.stat_1217583941"},{"id":"explicit.stat_1898978455"},{"id":"explicit.stat_1943574423"},{"id":"explicit.stat_2931889194"},{"id":"explicit.stat_4150353141"},{"id":"explicit.stat_2073168229"},{"id":"explicit.stat_1594156261"}]}]}",
      }
    `)
    expect(JSON.parse(trade).stats.reduce((n: number, s: { filters: unknown[] }) => n + s.filters.length, 0)).toBe(35)
  })

  it('counts the ticks cannot meet', () => {
    expect(both({ need: 3 }, ['Fecund'])).toMatchInlineSnapshot(`
      {
        "stash": {
          "length": 0,
          "minToken": 6,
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
