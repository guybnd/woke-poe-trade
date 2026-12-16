// The magic base / category choice's saving and right-click menu (magic-base.ts).
// Loaded on the first name click or right-click, not with the price check.

import { saveConfigQuietly } from '@/web/Config'
import { openMenu, type MenuEntry } from '@/web/woke/ui/layer'
import { gameIcon } from '@/web/woke/ui/game-icons'
import { MAGIC_BASE_GROUPS, magicBasePrefs, magicBaseWidget, type MagicBaseMode, type MagicBasePrefs } from './magic-base'

// Each group's name, and bases to draw it with: the first one the loaded game has art for
// (PoE 1 names first, then PoE 2's), else the Font Awesome icon.
const GROUPS: Record<string, { label: string, art: string[], icon: string }> = {
  weapons: { label: 'Weapons', art: ['Crude Bow'], icon: 'fas fa-khanda' },
  body: { label: 'Body armours', art: ['Plate Vest', 'Rusted Cuirass'], icon: 'fas fa-shirt' },
  helmets: { label: 'Helmets', art: ['Iron Hat', 'Rusted Greathelm'], icon: 'fas fa-helmet-safety' },
  gloves: { label: 'Gloves', art: ['Iron Gauntlets', 'Stocky Mitts'], icon: 'fas fa-mitten' },
  boots: { label: 'Boots', art: ['Iron Greaves'], icon: 'fas fa-shoe-prints' },
  offhand: { label: 'Shields, foci, quivers', art: ['Splintered Tower Shield'], icon: 'fas fa-shield-halved' },
  rings: { label: 'Rings', art: ['Iron Ring'], icon: 'fas fa-ring' },
  amulets: { label: 'Amulets', art: ['Jade Amulet'], icon: 'fas fa-gem' },
  belts: { label: 'Belts', art: ['Heavy Belt'], icon: 'fas fa-grip-lines' },
  jewels: { label: 'Jewels', art: ['Cobalt Jewel', 'Sapphire'], icon: 'fas fa-gem' }
}

function groupArt (id: string): string | undefined {
  for (const name of GROUPS[id].art) {
    const src = gameIcon(name)
    if (src) return src
  }
  return undefined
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

/** "Use base type" Never / Per group / Always, then a ✓ line per group (greyed
 *  unless Per group). `changed` runs after each pick, to set the shown check to match. */
export function openMagicBaseMenu (e: MouseEvent, group: string, changed: () => void) {
  const prefs = magicBasePrefs()
  const mode = (m: MagicBaseMode, label: string, icon: string, title: string): MenuEntry =>
    ({ label, icon, title, checked: prefs.mode === m, action: () => { setMagicBaseMode(m); changed() } })
  const items: MenuEntry[] = [
    { separator: true, heading: 'Magic items: use base type?' },
    mode('never', 'Never: any item of the category', 'fas fa-layer-group',
      'Magic items always open on their category, e.g. any Helmet. The name click still switches one check.'),
    mode('group', 'Per group: the ones ticked below', 'fas fa-list-check',
      'Each group remembers its own choice. Clicking an item\'s name ticks or unticks its group.'),
    mode('always', 'Always: this exact base type', 'fas fa-thumbtack',
      'Magic items always open on their own base type, e.g. Jade Tiara.'),
    { separator: true, heading: prefs.mode === 'group' ? 'Use base type for' : 'Use base type for (Per group only)' }
  ]
  for (const [id] of MAGIC_BASE_GROUPS) {
    const on = prefs.groups.includes(id)
    const art = groupArt(id)
    items.push({
      label: id === group ? `${GROUPS[id].label} (this item)` : GROUPS[id].label,
      gameIcon: art,
      icon: art ? undefined : GROUPS[id].icon,
      checked: on,
      disabled: prefs.mode !== 'group',
      action: () => { setGroupOnBase(id, !on); changed() }
    })
  }
  openMenu(e, items)
}
