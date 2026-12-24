// The item pickers: the list today's app offers for every kind, and what typing
// in the Add box finds. Kinds with no copied item in the fixtures use a text
// with the item's name and base only: their lists don't depend on more.
//
// One line per case: { id, text, kind, options, set?, unknown, asked } or { ..., fails }.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { parseClipboard } from '@/parser'
import { pickList } from '@/web/price-check/filters/pickers/options'
import { matchOptions } from '@/web/price-check/filters/pickers/match'
import { pickerOf } from '@/web/price-check/filters/pickers/pickers'
import type { PickerKind } from '@/web/price-check/filters/interfaces'
import { CLUSTER_TYPES } from '@/web/woke/cluster-type/types'
import { fixture } from '../../../../renderer/test/helpers/game-data'
import { FILES, type Game } from './price-golden'

const QUERIES = ['', 'a', 'attack speed', 'life', 'maximum life', 'increased damage', '%', '30% rarity', "can't", 'the', 'fire', 'ulaman', 'slayer', 'crit', 'spell dam', 'zzz', 'herald of', "gladiator's", 'mana res', '10', 'x y z w', 'recover', 'greater']
const KINDS: Record<Game, PickerKind[]> = {
  poe1: ['ring', 'keystone', 'forbidden', 'megalo', 'cane', 'auls', 'split', 'imbued', 'cluster'],
  poe2: ['ring', 'radius', 'keystone', 'megalo', 'pale', 'grip', 'lich', 'prism', 'split']
}

export async function writePicks (game: Game) {
  const lines: string[] = []
  async function save (id: string, text: string, kind: PickerKind) {
    const res = parseClipboard(text)
    if (res.isErr()) throw new Error(`${id} doesn't read`)
    const out: Record<string, unknown> = { id, text, kind }
    try {
      const l = await pickList(kind, res.value)
      out.options = l.options.map(o => ({ key: o.key, label: o.label, group: o.group, lines: o.lines, cls: o.cls, icon: o.passive?.icon, tag: o.tag, gem: o.gem }))
      out.set = l.set
      out.sets = l.sets?.map(s => s.id)
      out.unknown = l.unknown
      const at = new Map(l.options.map((o, i) => [o, i]))
      out.asked = QUERIES.map(q => [q, matchOptions(l.options, q).map(m => m.line ? [at.get(m.option), m.line] : at.get(m.option))])
    } catch (e) { out.fails = String(e) }
    lines.push(JSON.stringify(out))
  }
  // Every real item with a picker.
  const any = new Map<string, string>()
  for (const id of FILES[game]()) {
    const text = fixture(id)
    const res = parseClipboard(text)
    if (res.isErr()) continue
    any.set('any', any.get('any') ?? text)
    const def = pickerOf(res.value, game)
    if (def) await save(id, text, def.kind)
  }
  // Every kind there is, on any item.
  for (const kind of KINDS[game]) await save(`any/${kind}`, any.get('any')!, kind)
  if (game === 'poe1') {
    // Each jewel of the pair, with and without a notable read; every cluster enchant.
    const jewel = (name: string, base: string, other: string, notable?: string) => ['Item Class: Jewels', 'Rarity: Unique', name, base, '--------', 'Item Level: 86', ...(notable ? ['--------', '{ Unique Modifier }', `Allocates ${notable} if you have the matching modifier on ${other}`] : []), '--------', 'Corrupted'].join('\n')
    for (const notable of [undefined, 'Nine Lives', 'Headsman', 'Endless Hunger']) {
      await save(`flame/${notable}`, jewel('Forbidden Flame', 'Crimson Jewel', 'Forbidden Flesh', notable), 'forbidden')
      await save(`flesh/${notable}`, jewel('Forbidden Flesh', 'Cobalt Jewel', 'Forbidden Flame', notable), 'forbidden')
    }
    for (const size of ['Medium', 'Large'] as const) {
      for (const t of CLUSTER_TYPES[size]) {
        await save(`cluster/${t.name}`, ['Item Class: Jewels', 'Rarity: Normal', `${size} Cluster Jewel`, '--------', 'Item Level: 84', '--------', ...t.enchants.map(e => `${e} (enchant)`)].join('\n'), 'cluster')
      }
    }
  }
  fs.writeFileSync(path.join(__dirname, `picks-${game}.ndjson.gz`), gzipSync(lines.join('\n') + '\n', { level: 9 }))
  console.log(`${game}: ${lines.length} lists`)
}
