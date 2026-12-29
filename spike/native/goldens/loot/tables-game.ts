// Tables that need more than their type: added as the port reaches them.
import { loadGameData } from '../../../../renderer/test/helpers/game-data'

type Ty = { rs: string, put: (v: any) => string }
export async function useLootGame () {
  await loadGameData()
  return {
    more: ({ S, F, I, L, T, M, R, C }: Record<string, any>): Array<[string, string, Ty, string?]> => [
      ['own-rules', 'RETIRED_NAMES', L(S)],
      ['mythic2', 'POE2_MYTHIC', L(S)],
      ['league-classes', 'TEMPLE_ROOMS', L(S)],
      ['@/web/woke/shared/variable-uniques', 'VARIABLE_UNIQUE_NAMES', L(S)],
      ['@/web/woke/shared/variable-uniques-poe2', 'VARIABLE_UNIQUE_NAMES_POE2', L(S)],
      ['@/web/woke/shared/high-roll-uniques', 'HIGH_ROLL_UNIQUES', L(S)],
      ['@/web/woke/shared/high-roll-uniques', 'HIGH_ROLL_UNIQUES_POE2', L(S)],
      ['@/web/woke/search/lookups/gem-drops', 'GEM_DROPS', { rs: L(S).rs, put: v => L(S).put(Object.keys(v).filter(k => v[k].voidstone)) }, 'VOIDSTONE_GEMS'],
      ['jewel-classes', 'CLUSTER_ROWS', L(R('ClusterRow', { size: ['size', S], name: ['name', S], bts: ['bts', L(S)], guess: ['guess', F], passives: ['passives', { rs: '', put: (v: number[]) => `(${v.map(F.put).join(', ')})` }], ilvl: ['ilvl', { rs: '', put: (v: number[]) => `(${v.map(F.put).join(', ')})` }], conds: ['conds', L(C)] }))],
      // Size and enchantment text to the node's name.
      ['cluster-prices', 'NODE_OF_TEXT', { rs: M(S).rs, put: v => M(S).put(new Map([...v].map(([k, x]: any) => [k, x.node]))) }],
      ['levelling', 'LV_CURRENCY', L({ rs: '(Str, u8, Option<f64>)', put: v => `(${S.put(v.name)}, ${v.step}, ${v.stack ? `Some(${F.put(v.stack)})` : 'None'})` })],
      ['levelling', 'LV_CURRENCY2', L({ rs: '(Str, u8, Option<f64>)', put: v => `(${S.put(v.name)}, ${v.step}, None)` })]
    ]
  }
}
