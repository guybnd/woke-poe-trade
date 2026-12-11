// A PoE 2 base's defences, for its Ctrl+Space card and its tooltip. The item
// list can have a base more than once (Runemastered Grasping Mail: one copy
// with Armour, one Evasion, one Energy Shield and one with all three), so
// mixing every copy's numbers would give a base no copy has. One line per set
// of defences instead, the copies that share it joined by "or":
//   Armour: 421                                  (Runemastered Grasping Mail)
//   Armour / Evasion / Energy Shield: 136 / 124 / 38
// When every copy has the same defences, a line each as in the game:
//   Evasion: 120 or 148                          (Ornate Buckler)

export type DefenceKey = 'ar' | 'ev' | 'es'
export type DefenceCopy = Partial<Record<DefenceKey, readonly number[]>> | undefined

const KEYS: readonly DefenceKey[] = ['ar', 'ev', 'es']

const num = (v: readonly number[]) => v[0] === v[v.length - 1] ? String(v[0]) : `${v[0]}-${v[v.length - 1]}`

export function defenceLines (copies: readonly DefenceCopy[], labels: Record<DefenceKey, string>): Array<{ label: string, value: string }> {
  const groups = new Map<string, { keys: DefenceKey[], values: string[] }>()
  for (const copy of copies) {
    const keys = KEYS.filter(k => copy?.[k]?.length)
    if (!keys.length) continue
    const id = keys.join()
    const value = keys.map(k => num(copy![k]!)).join(' / ')
    const group = groups.get(id) ?? { keys, values: [] }
    if (!group.values.includes(value)) group.values.push(value)
    groups.set(id, group)
  }
  const list = [...groups.values()]
  // Every copy has the same defences (most bases): a line each, as the game's
  // tooltip has them.
  if (list.length === 1) {
    const { keys } = list[0]
    return keys.map(k => ({ label: labels[k], value: uniq(copies.flatMap(c => c?.[k]?.length ? [num(c[k]!)] : [])).join(' or ') }))
  }
  return list.map(g => ({ label: g.keys.map(k => labels[k]).join(' / '), value: uniq(g.values).join(' or ') }))
}

const uniq = (values: string[]) => [...new Set(values)].sort((a, b) => parseFloat(a) - parseFloat(b))
