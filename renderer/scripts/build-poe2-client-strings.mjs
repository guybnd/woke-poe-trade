// Builds PoE 2's game wording sheet (public/data/poe2/en/client_strings.js)
// in our own format (WOKEPOET-731): PoE 1's English sheet, with the lines PoE 2
// words differently taken from Exiled Exchange 2's sheet, and its PoE 2-only
// lines added at the end. PoE 1's keys keep their types (a RegExp stays a
// RegExp), so every reader step can run on PoE 2 text.
//
//   node scripts/build-poe2-client-strings.mjs <Exiled Exchange 2's en/client_strings.js>
import fs from 'fs'
import path from 'path'
import { fileURLToPath } from 'url'

const DATA = path.join(path.dirname(fileURLToPath(import.meta.url)), '../public/data')

// Same key, same type, PoE 2's wording.
export const FROM_POE2 = ['CRIT_CHANCE', 'BLOCK_CHANCE', 'VEILED_PREFIX', 'VEILED_SUFFIX', 'VOIDSTONE_HELP', 'MODIFIER_LINE', 'CORRUPTED_IMPLICIT', 'MODIFIER_INCREASED']
// Same key in both sheets but a different type: PoE 2's goes in under a new name.
export const RENAMED = { UNIDENTIFIED: 'POE2_UNIDENTIFIED', MAP_TIER: 'POE2_MAP_TIER' }

// PoE 1 mod-name lists for mechanics PoE 2 doesn't have (influence, Delve,
// veiled, Incursion, Infamous mods). PoE 2 reuses some of the names ("Hunter's"
// accuracy, "of Infamy" attack speed), so a kept list tagged them wrongly.
export const EMPTY_IN_POE2 = ['SHAPER_MODS', 'ELDER_MODS', 'CRUSADER_MODS', 'HUNTER_MODS', 'REDEEMER_MODS', 'WARLORD_MODS', 'DELVE_MODS', 'VEILED_MODS', 'INCURSION_MODS', 'INFAMOUS_MODS']

const KEY_LINE = /^ {2}([A-Z0-9_]+):/

export function keyLines (text) {
  const out = new Map()
  for (const line of text.split(/\r?\n/)) {
    const m = KEY_LINE.exec(line)
    if (m) out.set(m[1], line.replace(/,\s*$/, ''))
  }
  return out
}

export function buildSheet (poe1Text, poe2Text) {
  const poe1 = keyLines(poe1Text)
  const poe2 = keyLines(poe2Text)
  const lines = []
  for (const [key, line] of poe1) {
    if (EMPTY_IN_POE2.includes(key)) lines.push(`  ${key}: []`)
    else lines.push(FROM_POE2.includes(key) && poe2.has(key) ? poe2.get(key) : line)
  }
  const added = []
  for (const [key, line] of poe2) {
    if (key in RENAMED) added.push(line.replace(KEY_LINE, `  ${RENAMED[key]}:`))
    else if (!poe1.has(key)) added.push(line)
  }
  return [
    '// @ts-check',
    '// PoE 2\'s wording, built by scripts/build-poe2-client-strings.mjs from PoE 1\'s',
    '// sheet and Exiled Exchange 2\'s (MIT). Edit the script, not this file.',
    '/** @type{import(\'../../../../src/assets/data/interfaces\').TranslationDict} */',
    'export default {',
    [...lines, '  // PoE 2 only', ...added].map((l, i, all) => (l.startsWith('  //') || i === all.length - 1) ? l : l + ',').join('\n'),
    '}',
    ''
  ].join('\n')
}

if (fileURLToPath(import.meta.url) === path.resolve(process.argv[1] ?? '')) {
  const ee2 = process.argv[2]
  if (!ee2) throw new Error('Pass the path of Exiled Exchange 2\'s en/client_strings.js')
  const sheet = buildSheet(fs.readFileSync(path.join(DATA, 'en/client_strings.js'), 'utf8'), fs.readFileSync(ee2, 'utf8'))
  fs.writeFileSync(path.join(DATA, 'poe2/en/client_strings.js'), sheet)
  console.log('wrote poe2/en/client_strings.js')
}
