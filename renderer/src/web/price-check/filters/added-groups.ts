import type { AddedGroup, AddedGroupType, AddedMod, ItemFilters } from './interfaces'

// woke: the trade site's stat groups for the mods added under the stats (Guy's pick B:
// groups like the trade site). Filters from before groups have none: one And group.

export const FIRST_GROUP = 0

export const GROUP_TYPES: ReadonlyArray<{ type: AddedGroupType, label: string, hint: string, title: string }> = [
  { type: 'and', label: 'And', hint: 'has all', title: 'Listings have every mod in this group, each in its own range.' },
  { type: 'not', label: 'Not', hint: 'has none', title: 'Listings have none of the mods in this group.' },
  { type: 'if', label: 'If', hint: 'only if present', title: 'A mod\'s range only counts when the listing has the mod: listings without it still show.' },
  { type: 'count', label: 'Count', hint: 'has N of these', title: 'Listings have at least (and at most) this many of the mods, each in its own range.' },
  { type: 'weight', label: 'Weighted sum', hint: 'sum, every range holds', title: 'Each mod\'s value times its weight, added up, must be in the group\'s range. Every mod\'s own range must still hold. Needs you signed in to pathofexile.com.' },
  { type: 'weight2', label: 'Weighted sum v2', hint: 'sum of rows that pass', title: 'Each mod\'s value times its weight, added up, must be in the group\'s range. A mod outside its own range is left out of the sum instead of failing the listing. Needs you signed in to pathofexile.com.' }
]

export function groupTypeInfo (type: AddedGroupType) {
  return GROUP_TYPES.find(t => t.type === type)!
}

export function isWeighted (type: AddedGroupType): boolean {
  return type === 'weight' || type === 'weight2'
}

// Count and the weighted sums take a range on the group line.
export function hasGroupRange (type: AddedGroupType): boolean {
  return type === 'count' || isWeighted(type)
}

export function newGroup (id: number, type: AddedGroupType = 'and'): AddedGroup {
  return { id, type, min: '', max: '' }
}

export function addedGroupsOf (filters: Pick<ItemFilters, 'addedGroups'>): AddedGroup[] {
  return filters.addedGroups?.length ? filters.addedGroups : [newGroup(FIRST_GROUP)]
}

// The Added list shows once there is something in it: a mod, a second group,
// or a first group that isn't a plain And (a Not with nothing in it yet still
// says the add line adds into Not). `opened`: "+ group" just opened it.
export function addedShown (filters: Pick<ItemFilters, 'addedMods' | 'addedGroups'>, opened: boolean): boolean {
  const groups = addedGroupsOf(filters)
  return !!filters.addedMods?.length || groups.length > 1 || groups[0].type !== 'and' || opened
}

// A mod whose group is gone (or missing) sits in the first group.
export function groupOfMod (mod: AddedMod, groups: AddedGroup[]): number {
  const id = mod.group ?? FIRST_GROUP
  return groups.some(g => g.id === id) ? id : groups[0].id
}

export function modsInGroup (filters: Pick<ItemFilters, 'addedMods' | 'addedGroups'>, group: AddedGroup): AddedMod[] {
  const groups = addedGroupsOf(filters)
  return (filters.addedMods ?? []).filter(m => groupOfMod(m, groups) === group.id)
}

export function weightOf (mod: AddedMod): number {
  return typeof mod.weight === 'number' && Number.isFinite(mod.weight) ? mod.weight : 1
}

// The group's own range for the trade site. Count with no min means at least 1.
export function groupRange (group: AddedGroup): { min?: number, max?: number } | undefined {
  if (!hasGroupRange(group.type)) return undefined
  const min = typeof group.min === 'number' ? group.min : (group.type === 'count' ? 1 : undefined)
  const max = typeof group.max === 'number' ? group.max : undefined
  if (min == null && max == null) return undefined
  return { ...(min != null ? { min } : {}), ...(max != null ? { max } : {}) }
}

// Makes the groups list real (so the UI can change it) and returns it.
export function ensureGroups (filters: ItemFilters): AddedGroup[] {
  if (!filters.addedGroups?.length) filters.addedGroups = [newGroup(FIRST_GROUP)]
  return filters.addedGroups
}

export function addGroup (filters: ItemFilters, type: AddedGroupType = 'and'): AddedGroup {
  const groups = ensureGroups(filters)
  const group = newGroup(Math.max(...groups.map(g => g.id)) + 1, type)
  groups.push(group)
  return groups[groups.length - 1]
}

// Removes a group and its mods. The first group always stays.
export function removeGroup (filters: ItemFilters, id: number): void {
  const groups = ensureGroups(filters)
  if (id === groups[0].id) return
  filters.addedMods = (filters.addedMods ?? []).filter(m => groupOfMod(m, groups) !== id)
  filters.addedGroups = groups.filter(g => g.id !== id)
}

// Something in the groups is searched that the plain And search can't do:
// weighted sums need a signed-in search on both trade sites.
export function usesWeighted (filters: Pick<ItemFilters, 'addedMods' | 'addedGroups'>): boolean {
  return addedGroupsOf(filters).some(g => isWeighted(g.type) && modsInGroup(filters, g).some(m => !m.disabled))
}
