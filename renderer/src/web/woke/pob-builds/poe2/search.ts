// PoE 2's Character tab in Ctrl+Space (registry.ts finds this file): "character",
// "refund", "respec" or your character's name shows the build in use against
// your character's PoB import: points to take and refund, gear that differs,
// skills you're missing.
import { AppConfig } from '@/web/Config'
import { isWidgetTypeOn } from '../../modules'
import { POB_BUILDS_TYPE } from '../widget'
import type { PobBuildsWidget } from '../widget'
import { useActiveBuild } from '../active'
import { slotLabel } from '../build-model'
import { matchRank } from '../../search/search'
import type { Lookup, LookupCard, LookupRow, LookupSection } from '../../search/lookups/types'
import type { Poe2SearchProvider } from '../../search/poe2/registry'
import { lookForCharacter, poe2CharName, poe2Character, poe2CharacterDiff, poe2CharacterState, poe2TreeNodes } from './character'

const WORDS = /^(character|char\b|chars?$|refund|respec|my char)/i
const LOOK_EVERY = 5 * 60_000
let lookedAt = 0

function pobWidget (): PobBuildsWidget | undefined {
  const cfg = AppConfig()
  if (!isWidgetTypeOn(cfg, POB_BUILDS_TYPE)) return undefined
  return cfg.widgets.find(w => w.wmType === POB_BUILDS_TYPE) as PobBuildsWidget | undefined
}

function makeLookup (): Lookup {
  const build = useActiveBuild()
  const d = build.details.value
  const relPath = build.relPath.value
  const pick = build.loadout.value
  const c = poe2Character.value
  const name = poe2CharName()
  const state = poe2CharacterState.value
  return (query) => {
    const q = query.trim()
    if (q.length < 3) return []
    const named = (name && matchRank(name, q) >= 0 && matchRank(name, q) < 2) || (c && matchRank(c.entry.name, q) === 0)
    if (!WORDS.test(q) && !named) return []
    const w = pobWidget()
    if (!w) return []
    if (!state.pending && Date.now() - lookedAt > LOOK_EVERY) {
      lookedAt = Date.now()
      // Not inside the palette's computed: it reads what this writes.
      setTimeout(() => { lookForCharacter(w).catch(() => {}) }, 0)
    }
    return [card()]
  }
  function card (): LookupCard {
    const open = { label: 'Open in PoB builds', open: { tool: POB_BUILDS_TYPE, id: relPath ?? '' } }
    const base = { id: 'poe2-character', group: 'Your build', icon: 'fas fa-user', actions: relPath ? [open] : [] }
    if (!c) {
      return {
        ...base,
        name: name || 'Your character',
        sub: state.looked ? 'No PoB import yet' : 'Looking for its PoB import…',
        sections: [{ text: [`Import ${name || 'your character'} in Path of Building (PoE 2) (Import/Export Build › Import from website) and save: the Character tab then compares it with your build.`] }]
      }
    }
    const who = c.name || c.entry.name
    if (!d || !relPath || c.entry.relPath === relPath) {
      return { ...base, name: who, sub: 'Pick the build you follow in PoB builds', sections: [{ text: ['The build in use is your character\'s import: pick the build you follow to compare with it.'] }] }
    }
    const diff = poe2CharacterDiff(c, d, poe2TreeNodes().value, pick)
    const buildName = relPath.split('/').pop()!.replace(/\.xml$/i, '')
    const sections: LookupSection[] = []
    if (diff.tree) {
      const rows: LookupRow[] = [
        { label: 'To take', value: String(diff.tree.added) },
        { label: 'To refund', value: String(diff.tree.removed) },
        ...diff.tree.addedNames.slice(0, 5).map(n => ({ label: n.name, value: 'take', dim: true })),
        ...diff.tree.removedNames.slice(0, 5).map(n => ({ label: n.name, value: 'refund', dim: true }))
      ]
      sections.push({ label: 'Passive tree', rows })
    }
    const gear = diff.gear.filter(r => r.build && (r.state === 'differs' || r.state === 'missing'))
    if (gear.length) {
      sections.push({
        label: 'Gear to change',
        rows: gear.map(r => ({
          label: slotLabel(r.slot) || r.slot,
          value: r.build!.name,
          ...(r.build!.rarity === 'UNIQUE' ? { item: { name: r.build!.name } } : {})
        }))
      })
    }
    const missing = diff.gems.flatMap(g => g.gems.filter(x => !x.have).map(x => x.name))
    if (missing.length) {
      sections.push({ label: 'Skills missing', rows: missing.slice(0, 10).map(n => ({ label: n, item: { name: n, type: 'SkillGem' } })) })
    }
    if (!sections.length) sections.push({ text: ['Your character matches the build.'] })
    const sub = [diff.tree ? `${diff.tree.added} to take, ${diff.tree.removed} to refund` : '', gear.length ? `${gear.length} gear` : ''].filter(Boolean).join(' · ')
    return { ...base, name: who, sub: `Against ${buildName}${sub ? ` · ${sub}` : ''}`, sections }
  }
}

export const provider: Poe2SearchProvider = { id: 'character', order: 96, lookup: makeLookup }
