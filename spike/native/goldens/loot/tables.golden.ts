// Writes crates/loot/src/tables_gen.rs: the constant tables of today's
// generator, copied by script so nothing is retyped.
import fs from 'fs'
import path from 'path'
import { it } from 'vitest'
import { useLootGame } from './tables-game'

type Ty = { rs: string, put: (v: any) => string }
const str = (s: string) => JSON.stringify(s).replace(/\\u([0-9a-f]{4})/g, '\\u{$1}')
const S: Ty = { rs: 'Str', put: v => `l!(${str(String(v))})` }
const F: Ty = { rs: 'f64', put: v => { const s = String(v); return /[.e]/.test(s) ? s : `${s}.0` } }
const I: Ty = { rs: 'i64', put: v => String(v) }
const B: Ty = { rs: 'bool', put: v => String(!!v) }
const U16: Ty = { rs: 'u16', put: v => String(v) }
const O = (t: Ty): Ty => ({ rs: `Option<${t.rs}>`, put: v => v == null ? 'None' : `Some(${t.put(v)})` })
const L = (t: Ty): Ty => ({ rs: `&'static [${t.rs}]`, put: v => `&[${[...v].map(t.put).join(', ')}]` })
const T = (...ts: Ty[]): Ty => ({ rs: `(${ts.map(t => t.rs).join(', ')})`, put: v => `(${ts.map((t, i) => t.put(v[i])).join(', ')})` })
const M = (t: Ty): Ty => ({ rs: `&'static [(Str, ${t.rs})]`, put: v => `&[${(v instanceof Map ? [...v] : Object.entries(v)).map(([k, x]) => `(${S.put(k)}, ${t.put(x)})`).join(', ')}]` })
const R = (name: string, fields: Record<string, [string, Ty]>): Ty => ({ rs: name, put: v => `${name} { ${Object.entries(fields).map(([rs, [js, t]]) => `${rs}: ${t.put(js === '' ? v : v[js])}`).join(', ')} }` })
const RGB: Ty = { rs: '[f64; 3]', put: v => `[${v.slice(0, 3).map(F.put).join(', ')}]` }
const RGBA: Ty = { rs: '[f64; 4]', put: v => `[${[v[0], v[1], v[2], v[3] ?? 255].map(F.put).join(', ')}]` }
const C = R('SCond', { key: ['key', S], op: ['op', S], count: ['count', O(I)], values: ['values', L(S)] })
const LOOK = R('CatLook', { text: ['text', RGB], color: ['color', S], shape: ['shape', S] })
const CATS: Ty = L({ rs: 'Str', put: v => S.put(v.id) })
const OR = (t: Ty, d: any): Ty => ({ rs: t.rs, put: v => t.put(v ?? d) })

const REF = (t: Ty): Ty => ({ rs: '', put: v => '&' + t.put(v) })
const NINJA: Ty = { rs: '', put: v => `(${L(S).put(v.bases)}, ${B.put(v.max)})` }
const ROWS = L(R('SetRow', { cat: ['cat', REF(S)], name: ['name', REF(S)], cls: ['cls', REF(S)], bts: ['bts', L(S)], guess: ['guess', F], fixed: ['fixed', O(I)], floor: ['floor', O(I)], off_from: ['offFrom', O(I)], off: ['off', B], tip: ['tip', O(REF(S))], ninja: ['ninja', O(NINJA)], conds: ['conds', L(C)] }))

const LF = '@/web/woke/loot-filter/'
const TABLES: Array<[file: string, name: string, type: Ty, as?: string]> = [
  ['base-facts', 'BASE_FACTS', M(T(U16, U16, U16))],
  ['own-base', 'GEAR_CLASSES', L(S), 'OWN_GEAR_CLASSES'],
  ['own-base', 'FLASK_CLASSES', L(S), 'OWN_FLASKS'],
  ['own-base', 'CURRENCY_LIKE', L(S), 'OWN_CURRENCY'],
  ['own-base', 'OTHER_CLASSES', L(S), 'OWN_OTHER'],
  ['own-base', 'CHEAP_STACKS', L(S)],
  ['own-base', 'NEWEST_FLASKS', L(S)],
  ['own-base', 'UNIQUE_SPECIALS', L(T(S, L(S)))],
  ['own-base', 'UNIQUE_SPECIALS2', L(T(S, L(S)))],
  ['own-base2', 'GEAR_CLASSES_2', L(S)],
  ['own-base2', 'CURRENCY_LIKE', L(S), 'OWN_CURRENCY2'],
  ['own-base2', 'OTHER_CLASSES', L(S), 'OWN_OTHER2'],
  ['own-base2', 'GEM_CLASSES', L(S), 'GEM_CLASSES_2'],
  ['oversocket2', 'OVERSOCKET', L(T(I, L(S)))],
  ['gear-classes2', 'GEAR_CLASS', M(S), 'GEAR_CLASS2'],
  ['gear-classes2', 'SHIELD_CLASS', M(S)],
  ['build-rules', 'WEAPON_CLASSES', L(S)],
  ['build-rules', 'WEAPON_CLASSES2', L(S)],
  ['build-rules', 'CATEGORY_CLASSES', M(L(S))],
  ['build-rules', 'CATEGORY_CLASSES2', M(L(S))],
  ['gear-bases', 'CATEGORY_SLOT', M(S)],
  ['gear-bases', 'ARMOUR_CLASS', M(S)],
  ['gear-bases', 'SLOT2', M(S)],
  ['weights', 'GEAR_CLASSES', L(S)],
  ['weights', 'GEAR_CLASSES_POE2', L(S)],
  ['weights', 'RANK_TINT', M(M(RGB))],
  ['@/web/woke/price-insight/seed', 'DEFAULT_SEED', L(S)],
  ['flask-weights', 'FLASK_BASES', L(S)],
  ['flask-weights', 'TINCTURE_BASES', L(S)],
  ['flask-weights', 'CHARM_BASES', L(S)],
  ['flask-weights', 'LIFE_MANA_BASES', L(S)],
  ['flask-weights', 'DEFAULT_RANK', M(S), 'FLASK_DEFAULT_RANK'],
  ['special-gear', 'SPECIAL_ROWS', ROWS],
  ['flask-classes', 'FLASK_ROWS', ROWS],
  ['league-classes', 'LEAGUE_ROWS', ROWS],
  ['jewel-classes', 'JEWEL_ROWS', ROWS],
  ['jewel-classes', 'JEWEL_ROWS2', ROWS],
  ['map-classes', 'MAP_BANDS', L({ rs: 'MapBand', put: b => `MapBand { from: ${I.put(b.from)}, text: ${L(F).put(b.style.text)}, border: ${L(F).put(b.style.border)}, background: ${L(F).put(b.style.background)} }` })],
  ['special-gear', 'SPECIAL_LOOK', M(LOOK)],
  ['map-classes', 'SPECIAL_MAPS', L(R('SpecialMap', { cat: ['cat', S], name: ['name', S], bts: ['bts', L(S)], ninja: ['ninja', O(L(S))], unique_maps: ['uniqueMaps', B], guess: ['guess', O(F)], conds: ['conds', L(C)] }))],
  ['map-classes', 'MAP_KINDS', L(R('MapKind', { cat: ['cat', S], prefix: ['prefix', S], ninja: ['ninja', S], cond: ['cond', S] }))],
  ['map-classes', 'MAP_LOOK', M(LOOK)],
  ['map-classes', 'MAP_MODES', M(S)],
  ['map-classes', 'MAP_CATEGORIES', CATS],
  ['unique-classes', 'UNIQUE_CATEGORIES', CATS],
  ['unique-classes', 'UNIQUE_LOOK', M(LOOK)],
  ['unique-classes', 'CHASE_LOOKS', L(R('ChaseLook', { id: ['id', S], text: ['text', RGB], edge: ['edge', RGB], bg: ['bg', RGB], color: ['color', S] }))],
  ['unique-classes', 'TIER_CAT', M(S)],
  ['unique-classes', 'GUESS', M(F), 'UNIQUE_GUESS'],
  ['unique-classes', 'SPECIAL_ROLLS', M(S)],
  ['stack-sizes', 'BY_SIZE', { rs: "&'static [(f64, &'static [Str])]", put: v => `&[${Object.entries(v).map(([k, x]) => `(${F.put(k)}, ${L(S).put(x)})`).join(', ')}]` }],
  ['stack-sizes', 'BY_SIZE_POE2', { rs: "&'static [(f64, &'static [Str])]", put: v => `&[${Object.entries(v).map(([k, x]) => `(${F.put(k)}, ${L(S).put(x)})`).join(', ')}]` }],
  ['fragment-classes', 'FRAGMENT_CATEGORIES', CATS],
  ['fragment-classes', 'FRAGMENT_LOOK', M(LOOK)],
  ['card-classes', 'CARD_CATEGORIES', CATS],
  ['card-classes', 'CARD_LOOK', M(LOOK)],
  ['gem-classes', 'GEM_CATEGORIES', CATS],
  ['gem-classes', 'GEM_LOOK', M(LOOK)],
  ['jewel-classes', 'JEWEL_LOOK', M(LOOK)],
  ['league-classes', 'LEAGUE_LOOK', M(LOOK)],
  ['flask-classes', 'FLASK_LOOK', M(LOOK)],
  ['loot-sections', 'CURRENCY_CATEGORIES', CATS],
  ['loot-looks', 'CAT_LOOK', M(LOOK)],
  ['loot-looks', 'TABLET_LOOK', M({ rs: '([f64; 3], Str)', put: v => `(${RGB.put(v.rgb)}, ${S.put(v.color)})` })],
  ['loot-item', 'SHARD_OF', M(S)],
  ['priced-rows', 'STACK_CARDS', L(S)],
  ['priced-rows', 'STACK_SINGLES', L(S)],
  ['league-classes', 'LEAGUE_CATEGORIES', CATS],
  ['jewel-classes', 'JEWEL_CATEGORIES', CATS],
  ['flask-classes', 'FLASK_CATEGORIES', CATS],
  ['special-gear', 'SPECIAL_CATEGORIES', CATS]
]

const HEAD = `//! Made by goldens/loot/tables.golden.ts from today's TypeScript. Don't edit.
use crate::tables::*;
use crate::{Str, l};
`
it('writes the tables', async () => {
  const { more } = await useLootGame()
  let out = HEAD
  for (const [file, name, type, as] of [...TABLES, ...more({ S, F, I, B, U16, O, L, T, M, R, RGB, RGBA, C, LOOK, CATS, OR })]) {
    const m = await import(/* @vite-ignore */ file.startsWith('@') ? file : LF + file)
    const v = m.__consts(name)
    if (v == null) throw new Error(`${file} has no ${name}`)
    out += `pub static ${(as ?? name)}: ${type.rs} = ${type.put(v)};\n`
  }
  fs.writeFileSync(path.join(__dirname, '../../crates/loot/src/tables_gen.rs'), out)
})
