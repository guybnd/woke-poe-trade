// What a PoE 1 build's weapons do, as today's item tooltip works it out: every
// item of goldens/loot/build-poe1, and made-up mods on each kind of base. Read by
// crates/builds/tests/all/weapon.rs. PoE 2's have no numbers of their own today.
import fs from 'fs'
import path from 'path'
import { gunzipSync, gzipSync } from 'zlib'
import { expect, it } from 'vitest'
import { weaponBaseIn, weaponStats } from '@/web/woke/ui/tooltip/weapon-stats'
import { parseBuild } from '../../../../main/src/woke/pob-parse'
import { random, readJson } from '../loot/setup'

const LINES = ['Adds 10 to 21 Physical Damage', 'Adds 3.5 to 7 Cold Damage', 'Adds 12 to 30 Fire Damage', 'Adds 1 to 99 Lightning Damage', 'Adds 5 to 9 Chaos Damage', 'Adds 5 to 9 Fire Damage to Attacks', '129% increased Physical Damage', '12% reduced Physical Damage',
  '17% increased Attack Speed', '8% reduced Attack Speed', '24% increased Critical Strike Chance', '+1.5% to Critical Strike Chance', '20% increased Critical Hit Chance', 'No Physical Damage', '+40 to maximum Life', '15% increased Global Physical Damage']

it('weapons', () => {
  const bases = readJson('public/data/tips/bases.json')
  const { xmls } = JSON.parse(gunzipSync(fs.readFileSync(path.join(__dirname, '../loot/build-poe1.json.gz'))).toString()) as { xmls: string[] }
  const r = random(31)
  const real = xmls.flatMap(x => (parseBuild(x).itemSets ?? []).flatMap(s => s.slots.map(v => v.item)))
  const weapons = Object.keys(bases).filter(k => bases[k].ph)
  const made = Array.from({ length: 600 }, () => {
    const base = r.pick(weapons)
    const magic = r.chance(0.3)
    return { name: magic ? `Hale ${base} of the Fox` : 'Doom Bite', base: magic ? '' : base, implicits: r.some(LINES, 0.1), mods: r.some(LINES, 0.3), ...(r.chance(0.5) ? { quality: r.int(1, 30) } : {}) }
  })
  const out = [...real, ...made].filter(Boolean).map((i) => {
    const plain = (i.base || i.name).replace(/\s+\([^()]*\)\s*$/, '')
    const key = bases[plain] ? plain : weaponBaseIn(i.name, bases)
    const w = key ? weaponStats(bases[key], [...i.implicits, ...i.mods], i.quality ?? 0) : null
    return { name: i.name, base: i.base && plain, mods: [...i.implicits, ...i.mods], quality: i.quality ?? 0, is: w && [['physical', 'fire', 'cold', 'lightning', 'chaos'].map(t => (w.damage as Record<string, unknown>)[t] ?? null), w.crit, w.aps, w.pdps, w.edps, w.cdps, w.dps, w.aug.physical, w.aug.crit, w.aug.aps] }
  })
  expect(out.filter(o => o.is).length).toBeGreaterThan(600)
  fs.writeFileSync(path.join(__dirname, 'weapon-poe1.json.gz'), gzipSync(JSON.stringify(out), { level: 9 }))
})
