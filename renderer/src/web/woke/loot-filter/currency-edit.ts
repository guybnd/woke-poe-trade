// What the Loot tab, the Alt+F card and the Always on page write to the Loot
// settings: each change is a new map in place of the old one, and a value back
// at its default leaves no entry.
import { NORMAL_MAP_CAT } from './map-classes'
import { kindOf, sectionMode } from './loot-sections'
import type { CStep, CurrencySettings, ItemEdit, SectionMode } from './currency-settings'
import type { StylePatch } from './edits'

type Has<K extends keyof CurrencySettings> = Pick<CurrencySettings, K>

// The map with one key set, or without it (null). The old map isn't touched.
export function withKey<T> (map: Readonly<Record<string, T>> | undefined, key: string, value: NoInfer<T> | null): Record<string, T> {
  const next = Object.fromEntries(Object.entries(map ?? {}).filter(([k]) => k !== key))
  if (value != null) next[key] = value
  return next
}

// A section's mode. Kept when it differs from the section's default, so By
// price sticks on an Always-by-default section.
export function setSectionMode (c: Has<'catMode'>, cat: string, mode: string) {
  c.catMode = withKey(c.catMode, cat, mode === sectionMode({ catMode: {} }, cat) ? null : mode as SectionMode)
}

// A section's Price bias, in %.
export function setBias (c: Has<'bias'>, cat: string, pct: number) {
  c.bias = withKey(c.bias, cat, pct === 100 ? null : pct)
}

// Steps off for a page or section. An empty list is every step on, over the
// one above it; null follows that one.
export function setStepsOff (c: Has<'offBy'>, key: string, list: number[] | null) {
  c.offBy = withKey(c.offBy, key, list)
}

// A page's or section's own ruler.
export function setRuler (c: Has<'rulers'>, key: string, starts: number[] | null) {
  c.rulers = withKey(c.rulers, key, starts)
}

// A step's look, whole.
export function setStepLook (c: Has<'steps'>, step: number, p: StylePatch | null) {
  c.steps = withKey(c.steps, String(step), p && Object.keys(p).length ? p : null)
}

// A section's look: a patch goes on top of the one it has.
export function patchSectionLook (c: Has<'cats'>, cat: string, p: StylePatch | null) {
  c.cats = withKey(c.cats, cat, p && { ...c.cats[cat], ...p })
}

// Styles saved from the old Chase uniques and Special maps menus count as part
// of the section's look: they keep working until the section is reset. The
// maps style is one for every special map.
const oldStyle = (cat: string) => cat === 'uniqchase' ? 'chaseLook' : kindOf(cat) === 'maps' && cat !== NORMAL_MAP_CAT ? 'mapLook' : null
export function sectionLookSet (c: Pick<CurrencySettings, 'cats' | 'chaseLook' | 'mapLook'>, cat: string): boolean {
  const old = oldStyle(cat)
  return !!c.cats[cat] || (old != null && c[old] != null)
}
export function resetSectionLook (c: Pick<CurrencySettings, 'cats' | 'chaseLook' | 'mapLook'>, cat: string) {
  patchSectionLook(c, cat, null)
  const old = oldStyle(cat)
  if (old) c[old] = undefined
}
// What a reset goes back to, for its hover.
export const sectionBackTo = (c: Pick<CurrencySettings, 'mapLook'>, cat: string) =>
  oldStyle(cat) === 'mapLook' && c.mapLook ? 'its own colours, and every special map to the tinted card' : 'its own colours'

// An item's whole edit; an empty one is none.
export function setItemEdit (c: Has<'items'>, name: string, e: ItemEdit | null) {
  c.items = withKey(c.items, name, e && Object.keys(e).length ? e : null)
}

// One field of an item's edit; its others stay.
export function setItemField<K extends keyof ItemEdit> (c: Has<'items'>, name: string, field: K, value: ItemEdit[K] | null) {
  setItemEdit(c, name, withKey(c.items?.[name] as Record<string, unknown> | undefined, field, value) as ItemEdit)
}
export function setItemStep (c: Has<'items'>, name: string, step: CStep | null) {
  setItemField(c, name, 'step', step)
}

// Collecting (Guy's star N): at least Normal, at any stack.
export function toggleCollect (c: Has<'items'>, name: string) {
  setItemField(c, name, 'min', c.items[name]?.min ? null : 2)
}

// Show it on several items at once; their other edits stay. Always show and
// Always hide replace an item's own By price estimate, as on its card.
export function setItemsMode (c: Has<'items'>, names: readonly string[], mode: string) {
  const next = { ...c.items }
  for (const name of names) {
    const rest = Object.fromEntries(Object.entries(next[name] ?? {}).filter(([k, x]) => k !== 'step' && !(k === 'supply' && x === 1) && !(k === 'priced' && mode !== 'auto'))) as ItemEdit
    next[name] = mode === 'off' ? { ...rest, step: 0 } : mode === 'always' ? { ...rest, supply: 1 } : rest
  }
  c.items = Object.fromEntries(Object.entries(next).filter(([, e]) => Object.keys(e).length))
}

// Normal maps' Show it; From tier (the slider) is the default.
export function setMapNormal (c: Has<'mapNormal'>, v: string) {
  if (v === 'auto' || v === 'always' || v === 'off') c.mapNormal = v
  else delete c.mapNormal
}
