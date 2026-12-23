// Skill lists in Ctrl+Space (Guy's picks, 17 Dec): "crossbow skills" lists the
// skill gems a weapon uses (PoE 2: the gem's weapon list; PoE 1: its Bow tag),
// and any gem tag works the same: "minion skills", "totem spells", "aura gems",
// "fire supports". Plain functions; skill-data loading is at the bottom.
import { shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { dataFileUrl, onSharedDataChange } from '@/web/woke/app/live-data'
import { parseClass } from './unique-lists'
import type { Lookup, LookupRow } from './types'

export interface SkillEntry {
  name: string
  tags: string[]
  support: boolean
  // Item classes it needs (PoE 2), as unique-lists' CLASS_WORDS name them.
  weapons: string[]
  // PoE 2: the gem's tier; PoE 1: its level 1 requirement.
  tier?: number
  level?: number
}

const norm = (s: string) => s.trim().toLowerCase().replace(/\s+/g, ' ')
const Q = /^(?:(.+?) (skills?|gems?|spells?|attacks?|supports?)|(skills?|gems?|supports?) (?:for|with|of) (.+))$/

// PoE 2's weapon words ("Two Hand Mace", "Quarterstaff", "Trap") to item classes.
const WEAPON_CLASS: Record<string, string> = { Quarterstaff: 'Warstaff', Trap: 'TrapTool' }
export function weaponClasses (list: readonly string[]): string[] {
  return [...new Set(list.flatMap(w => w.split(',')).map(w => w.trim()).filter(Boolean)
    .map(w => WEAPON_CLASS[w] ?? w.replace(/^(One|Two) Hand /, '$1-Handed ')))]
}

export const SKILL_LIMIT = 40

export function skillListLookup (skills: readonly SkillEntry[]): Lookup {
  return (query) => {
    const m = Q.exec(norm(query))
    if (!m) return []
    const word = m[1] ?? m[4]
    const kind = m[2] ?? m[3]
    const supports = /^support/.test(kind)
    const extra = /^spell/.test(kind) ? 'Spell' : /^attack/.test(kind) ? 'Attack' : null
    let { cls } = parseClass(word)
    // No PoE 2 skill needs a staff: "staff skills" means the quarterstaff's.
    if (cls?.label === 'Staves' && !skills.some(s => s.weapons.includes('Staff'))) cls = parseClass('quarterstaff').cls
    let hits: SkillEntry[]
    let label: string
    // Supports name no weapon, and PoE 1's Trap is only a tag: both go by tag.
    const byWeapon = cls && cls.label !== 'Weapons' && !supports
      ? skills.filter(s => !s.support && (s.weapons.some(w => cls.classes.includes(w)) || (cls.classes.includes('Bow') && s.tags.includes('Bow'))))
      : []
    if (cls && byWeapon.length) {
      hits = byWeapon
      label = `${cls.words[0].replace(/^./, c => c.toUpperCase())} skills`
    } else {
      // A tag: "minion", "totem", "fire"; plural or not.
      const t = word.replace(/s$/, '')
      const tag = skills.flatMap(s => s.tags).find(x => x.toLowerCase() === word || x.toLowerCase() === t)
      if (!tag) return []
      hits = skills.filter(s => s.support === supports && s.tags.includes(tag))
      label = `${tag} ${supports ? 'supports' : extra ? `${extra.toLowerCase()}s` : 'skills'}`
    }
    if (extra) hits = hits.filter(s => s.tags.includes(extra))
    if (!hits.length) return []
    hits = [...hits].sort((a, b) => (a.tier ?? a.level ?? 0) - (b.tier ?? b.level ?? 0) || a.name.localeCompare(b.name))
    const shown = hits.slice(0, SKILL_LIMIT)
    const rows: LookupRow[] = shown.map(s => ({
      label: s.name,
      item: { name: s.name },
      note: [s.tier != null ? `tier ${s.tier}` : s.level != null ? `lv ${s.level}` : '', s.tags.filter(x => x !== 'Support').slice(0, 3).join(', ')].filter(Boolean).join(' · ')
    }))
    return [{
      id: `skills:${label}`,
      group: 'Gems',
      name: label,
      sub: `${hits.length} · ${hits[0].tier != null ? 'by tier' : 'by level'}`,
      icon: 'fas fa-gem',
      sections: [
        { rows },
        ...hits.length > SKILL_LIMIT ? [{ text: [`And ${hits.length - SKILL_LIMIT} more.`] }] : []
      ],
      actions: []
    }]
  }
}

// ---- data ----
type Poe1Gem = { t?: string[], lv?: Record<string, { r?: number }> }
export function poe1Skills (gems: Record<string, Poe1Gem>): SkillEntry[] {
  return Object.entries(gems).map(([name, g]) => ({
    name,
    tags: g.t ?? [],
    support: (g.t ?? []).includes('Support'),
    weapons: (g.t ?? []).includes('Bow') ? ['Bow'] : [],
    level: g.lv?.['1']?.r
  }))
}
type Poe2Text = { class?: string, tags?: string[], tier?: number }
export function poe2Skills (text: Record<string, Poe2Text>, levels: Record<string, { weapons?: string[] }>): SkillEntry[] {
  return Object.entries(text).filter(([, g]) => g.class !== 'meta').map(([name, g]) => ({
    name,
    tags: g.tags ?? [],
    support: g.class === 'support',
    weapons: weaponClasses(levels[name]?.weapons ?? []),
    tier: g.tier
  }))
}

const data = shallowRef<SkillEntry[] | null>(null)
let job: Promise<void> | null = null
let generation = 0
onSharedDataChange(() => { generation++; data.value = null; job = null })
const json = async (f: string) => { const r = await fetch(dataFileUrl(f)); if (!r.ok) throw new Error(`${f}: HTTP ${r.status}`); return await r.json() }

/** Every skill gem, or null while loading (asking starts the load). */
export function skillData (): SkillEntry[] | null {
  if (data.value) return data.value
  if (!job) {
    const mine = generation
    job = (isPoe2Data()
      ? Promise.all([json('poe2/item-text.json'), json('poe2/gem-levels.json')]).then(([t, l]) => poe2Skills(t.gems, l.gems))
      : json('tips/gems.json').then(poe1Skills))
      .then(list => { if (mine === generation) data.value = list })
      .catch(e => { if (mine === generation) setTimeout(() => { job = null }, 60_000); console.warn('[search] skill data', e) })
  }
  return null
}
