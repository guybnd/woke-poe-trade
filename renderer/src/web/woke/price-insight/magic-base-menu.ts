// The magic base / category choice's saving and right-click menu (magic-base.ts).
// Loaded on the first name click or right-click, not with the price check.

import { saveConfigQuietly } from '@/web/Config'
import { openMenu, type MenuEntry } from '@/web/woke/ui/layer'
import { MAGIC_BASE_GROUPS, magicBasePrefs, magicBaseWidget, type MagicBaseMode, type MagicBasePrefs } from './magic-base'

const LABELS: Record<string, string> = {
  weapons: 'Weapons',
  body: 'Body armours',
  helmets: 'Helmets',
  gloves: 'Gloves',
  boots: 'Boots',
  offhand: 'Shields, foci, quivers',
  rings: 'Rings',
  amulets: 'Amulets',
  belts: 'Belts',
  jewels: 'Jewels'
}

function save (prefs: MagicBasePrefs) {
  const w = magicBaseWidget()
  if (!w) return
  w.wokeMagicBase = (prefs.mode === 'group' && !prefs.groups.length) ? undefined : prefs
  // Quietly: the price check is an exclusive window (tick-prefs.ts).
  saveConfigQuietly()
}

export function setMagicBaseMode (mode: MagicBaseMode) {
  save({ ...magicBasePrefs(), mode })
}

export function setGroupOnBase (group: string, on: boolean) {
  const prefs = magicBasePrefs()
  const groups = prefs.groups.filter(g => g !== group)
  if (on) groups.push(group)
  save({ ...prefs, groups })
}

/** Never / Per group / Always, then a ✓ line per group (greyed unless Per
 *  group). `changed` runs after each pick, to set the shown check to match. */
export function openMagicBaseMenu (e: MouseEvent, group: string, changed: () => void) {
  const prefs = magicBasePrefs()
  const mode = (m: MagicBaseMode, label: string): MenuEntry =>
    ({ label, checked: prefs.mode === m, action: () => { setMagicBaseMode(m); changed() } })
  const items: MenuEntry[] = [
    { separator: true, heading: 'Magic gear starts on' },
    mode('never', 'Never the base type'),
    mode('group', 'Per group'),
    mode('always', 'Always the base type'),
    { separator: true, heading: 'Per group: the base type for' }
  ]
  for (const [id] of MAGIC_BASE_GROUPS) {
    const on = prefs.groups.includes(id)
    items.push({
      label: id === group ? `${LABELS[id]} (this item)` : LABELS[id],
      checked: on,
      disabled: prefs.mode !== 'group',
      action: () => { setGroupOnBase(id, !on); changed() }
    })
  }
  openMenu(e, items)
}
