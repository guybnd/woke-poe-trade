// Price check stat rows: Ctrl + Click, Alt + Click and the right-click menu
// (Guy's cut, 2026-12-23: search only it, leave it out, always tick it).
// Nothing here searches.

import { inject, InjectionKey, provide, Ref, toRaw } from 'vue'
import type { ParsedItem } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import type { FilterOrGroup, ItemFilters, StatFilter } from '@/web/price-check/filters/interfaces'
import { lookupsOf } from '@/web/price-check/filters/util'
import { exclude, include, setFracturedOnly } from './row-search'
import { openMenu, refreshMenu } from '@/web/woke/ui'
import type { MenuEntry } from '@/web/woke/ui'
import { retireHint } from '@/web/woke/shared/hints'

// The tip at the foot of the price check's mods (FiltersBlock.vue) that
// teaches Ctrl / Alt + Click and the right-click menu.
export const MOD_KEYS_HINT = 'price-check-mod-keys'

export interface StatActions {
  /** Ticks this row alone. */
  searchOnly: (filter: StatFilter) => void
  /** Leaves the row out of the search, or searches for it again (Alt + Click on its tick box). */
  toggleExclude: (filter: StatFilter) => void
  canExclude: (filter: StatFilter) => boolean
  menu: (e: MouseEvent, filter: StatFilter) => Promise<void>
}

const KEY: InjectionKey<StatActions> = Symbol('woke-stat-actions')

const isFilter = (s: FilterOrGroup): s is StatFilter => !('group' in s && s.group)

export function provideStatActions (
  item: Ref<ParsedItem>,
  stats: Ref<FilterOrGroup[]>,
  // The item's filters: "search only this" also turns off PoE 2's Mageblood lookup.
  filters?: { readonly value: ItemFilters }
): StatActions {
  // Ticks this row and unticks every other (Ctrl + Click on its tick box).
  function searchOnly (f: StatFilter) {
    retireHint(MOD_KEYS_HINT)
    for (const s of stats.value) {
      if (isFilter(s)) s.disabled = (s !== f)
      else s.meta.disabled = true
    }
    f.disabled = false
    if (!filters) return
    for (const l of lookupsOf(filters.value)) l.disabled = true
    // Mods added with Add a mod stay in the list, unticked (Guy's pick 2026-12-23).
    for (const m of filters.value.addedMods ?? []) m.disabled = true
  }

  // PoE 2's rune and soul core lines too (Guy's pick 2026-12-19): "Not" on the trade site's Augment line.
  const canExclude = (f: StatFilter) =>
    f.tag === ModifierType.Explicit || f.tag === ModifierType.Fractured || f.tag === ModifierType.Crafted || f.origin === 'rune'

  function toggleExclude (f: StatFilter) {
    if (!canExclude(f)) return
    retireHint(MOD_KEYS_HINT)
    if (f.not) { include(f); return }
    // "Items without it" means any copy, not just a fractured one.
    setFracturedOnly(f, item.value, false)
    exclude(f)
  }

  async function menu (e: MouseEvent, f: StatFilter) {
    retireHint(MOD_KEYS_HINT)
    const from = e.target instanceof Element ? e.target : null
    const shownItem = item.value
    // Loaded on the first right-click, not with the price check.
    const { setTickPref, tickPref } = await import('./tick-prefs')
    // A new price check, or this one closed, while it waited: no menu.
    if (item.value !== shownItem || !stats.value.some(s => toRaw(s) === toRaw(f)) ||
      (from && (!from.isConnected || from.getClientRects().length === 0))) return
    const items: MenuEntry[] = [
      { label: 'Search only this', keys: 'Ctrl + Click', action: () => searchOnly(f) }
    ]
    if (canExclude(f)) {
      items.push({ label: 'Leave it out', icon: 'fas fa-ban', keys: 'Alt + Click', checked: f.not === true, action: () => toggleExclude(f) })
    }
    if (!f.not) {
      const pref = tickPref(f)
      // One choice, three states, as a switch (Guy's pick A, 2026-12-17). It stays
      // open on a click, so the lit state follows the choice.
      items.push({ separator: true, heading: 'Next price checks, tick this mod' })
      const sw = { switch: true as const, options: [] as Array<{ label: string, icon?: string, on: boolean, action: () => void, title: string }> }
      const paint = (p: 'on' | 'off' | undefined) => {
        sw.options[0].on = p == null
        sw.options[1].on = p === 'on'
        sw.options[2].on = p === 'off'
      }
      const choose = (p: 'on' | 'off' | undefined) => () => { setTickPref(f, p); paint(p); refreshMenu() }
      sw.options.push(
        { label: 'Auto', on: false, action: choose(undefined), title: 'Ticked or not as the price check decides' },
        { label: 'Always', icon: 'fas fa-check', on: false, action: choose('on'), title: 'Always tick this mod on new price checks' },
        { label: 'Never', icon: 'fas fa-ban', on: false, action: choose('off'), title: 'Never tick this mod on new price checks' })
      paint(pref)
      items.push(sw)
    }
    openMenu(e, items)
  }

  const actions: StatActions = { searchOnly, toggleExclude, canExclude, menu }
  provide(KEY, actions)
  return actions
}

export function useStatActions (): StatActions | undefined {
  return inject(KEY, undefined)
}
