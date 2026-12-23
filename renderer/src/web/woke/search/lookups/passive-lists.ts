// Passive lists in Ctrl+Space (Guy's picks, 17 Dec), PoE 1 and PoE 2:
//   "keystones": every keystone, one line each.
//   "necromancer", "infernalist": that ascendancy's notables.
//   "witch ascendancies": the class's ascendancies, each a search.
// Over the tree lookup's passives (tree.ts), so they test without the palette.
import type { Passive } from './tree'
import type { Lookup, LookupRow } from './types'

// PoE 1's classes and their ascendancies (the tree names each node's); one
// the tree doesn't have is left off the class's card.
export const POE1_CLASSES: Array<{ name: string, ascendancies: string[] }> = [
  { name: 'Marauder', ascendancies: ['Juggernaut', 'Berserker', 'Chieftain'] },
  { name: 'Duelist', ascendancies: ['Slayer', 'Gladiator', 'Champion'] },
  { name: 'Ranger', ascendancies: ['Deadeye', 'Warden', 'Pathfinder'] },
  { name: 'Shadow', ascendancies: ['Assassin', 'Trickster', 'Saboteur'] },
  { name: 'Witch', ascendancies: ['Necromancer', 'Elementalist', 'Occultist'] },
  { name: 'Templar', ascendancies: ['Inquisitor', 'Hierophant', 'Guardian'] },
  { name: 'Scion', ascendancies: ['Ascendant', 'Reliquarian'] }
]

// What an ascendancy was called before (Raider became Warden in 3.25).
const OLD_NAMES: Record<string, string> = { raider: 'warden' }

const norm = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')
const first = (stats: readonly string[]) => stats[0] ?? ''

export function passiveListLookup (passives: readonly Passive[] | null, classes: ReadonlyArray<{ name: string, ascendancies: readonly string[] }>): Lookup {
  return (query) => {
    if (!passives) return []
    const q = norm(query)
    if (q.length < 4) return []
    if (/^(keystones?|all keystones|keystone list)$/.test(q)) {
      const list = passives.filter(p => p.kind === 'Keystone' && !p.owner).sort((a, b) => a.name.localeCompare(b.name))
      const seen = new Set<string>()
      const rows: LookupRow[] = list.filter(p => !seen.has(p.name) && seen.add(p.name)).map(p => ({ label: p.name, value: first(p.stats), action: { label: 'Open', search: p.name } }))
      return rows.length
        ? [{ id: 'passives:keystones', group: 'Passives', name: 'Keystones', sub: `${rows.length} · A to Z`, icon: 'fas fa-dharmachakra', sections: [{ rows }], actions: [] }]
        : []
    }
    // "witch ascendancies", "ascendancies witch", "witch ascendancy".
    const cm = /^(?:(.+?) ascendanc(?:y|ies)|ascendanc(?:y|ies) (?:of |for )?(.+))$/.exec(q)
    if (cm) {
      const cls = classes.find(c => norm(c.name) === (cm[1] ?? cm[2]))
      const owners = new Set(passives.map(p => p.owner))
      const named = cls?.ascendancies.filter(a => a && owners.has(a)) ?? []
      if (!cls || !named.length) return []
      return [{
        id: `passives:class:${cls.name}`,
        group: 'Passives',
        name: `${cls.name} ascendancies`,
        sub: named.join(' · '),
        icon: 'fas fa-dharmachakra',
        sections: [{ rows: named.map(a => ({ label: a, value: `${passives.filter(p => p.owner === a && p.kind === 'Ascendancy notable').length} notables`, action: { label: 'Open', search: a } })) }],
        actions: []
      }]
    }
    const owners = [...new Set(passives.map(p => p.owner).filter((o): o is string => !!o))]
    const owner = owners.find(o => norm(o) === q) ?? owners.find(o => norm(o) === OLD_NAMES[q])
    if (!owner) return []
    const notables = passives.filter(p => p.owner === owner && p.kind === 'Ascendancy notable')
    if (!notables.length) return []
    const cls = classes.find(c => c.ascendancies.includes(owner))
    return [{
      id: `passives:asc:${owner}`,
      group: 'Passives',
      name: owner,
      sub: `${cls ? `${cls.name} ascendancy · ` : ''}${notables.length} notables`,
      icon: 'fas fa-dharmachakra',
      sections: notables.map(p => ({ label: p.name, text: p.stats })),
      actions: []
    }]
  }
}
