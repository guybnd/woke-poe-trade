// PoE 2 mod tiers in Ctrl+Space: type part of a mod ("maximum life", "ring
// cold res") and get its tier table, as the price check's tier hover shows it
// (data/poe2/mod-tiers.json, from the game files). A Ctrl+Space provider (registry.ts);
// the data loads the first time the palette searches in PoE 2.
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { shallowRef } from 'vue'
import { loadPoe2ModTiers, template as modTemplate, type Poe2Gen, type Poe2Mod, type Poe2ModTiers } from '@/assets/data/poe2/mod-tiers'
import { modQueryWords, normText, startsWords, wordsOf } from '../mod-words'
import type { Lookup, LookupCard, LookupTableRow } from '../lookups/types'
import type { Poe2SearchProvider } from './registry'

export const MOD_TIERS_GROUP = 'Mod tiers'
const MAX_CARDS = 6
// The chance column is for an item this level: one that rolls every tier.
const CHANCE_LEVEL = 82

// A word for the gear it goes on -> the data's item classes (Poe2ModTierFile cls).
// "armour" is left out: it's a mod word too ("increased Armour").
const SLOTS: Record<string, string[]> = {
  ring: ['Ring'],
  amulet: ['Amulet'],
  belt: ['Belt'],
  helmet: ['Helmet'],
  helm: ['Helmet'],
  gloves: ['Gloves'],
  boots: ['Boots'],
  body: ['Body Armour'],
  chest: ['Body Armour'],
  shield: ['Shield'],
  // 1.0's three shields are one class, told apart by tags.
  targe: ['Shield'],
  crest: ['Shield'],
  tower: ['Shield'],
  buckler: ['Buckler'],
  focus: ['Focus'],
  quiver: ['Quiver'],
  bow: ['Bow'],
  crossbow: ['Crossbow'],
  // Hand cannons are crossbows with their own mod page (Cannons).
  cannon: ['Crossbow'],
  trap: ['TrapTool'],
  wand: ['Wand'],
  staff: ['Staff'],
  quarterstaff: ['Warstaff'],
  sceptre: ['Sceptre'],
  spear: ['Spear'],
  mace: ['One Hand Mace', 'Two Hand Mace'],
  sword: ['One Hand Sword', 'Two Hand Sword'],
  axe: ['One Hand Axe', 'Two Hand Axe'],
  dagger: ['Dagger'],
  claw: ['Claw'],
  flail: ['Flail'],
  talisman: ['Talisman'],
  jewel: ['Jewel'],
  charm: ['UtilityFlask'],
  flask: ['LifeFlask', 'ManaFlask']
}
const slotOf = (word: string) => SLOTS[word] ?? SLOTS[word.replace(/s$/, '')] ?? null

// One mod line's ladder on one kind of gear: every tier of its gen, family and wording.
interface Group {
  kind: string
  cls: string
  gen: Poe2Gen
  template: string
  words: string[]
  mods: Poe2Mod[]
}

const built = new WeakMap<Poe2ModTiers, Group[]>()
function groupsOf (data: Poe2ModTiers): Group[] {
  let out = built.get(data)
  if (out) return out
  out = []
  for (const [kind, c] of Object.entries(data.file.classes)) {
    const byKey = new Map<string, Group>()
    for (const m of data.mods(kind)) {
      const template = modTemplate(m.text)
      const key = `${m.gen}|${m.family}|${template}`
      let g = byKey.get(key)
      if (!g) {
        g = { kind, cls: c.cls, gen: m.gen, template, words: wordsOf(normText(template.replace(/#/g, ' '))), mods: [] }
        byKey.set(key, g)
        out.push(g)
      }
      g.mods.push(m)
    }
  }
  for (const g of out) g.mods.sort((a, b) => a.tier - b.tier || b.level - a.level)
  built.set(data, out)
  return out
}

// "Body_Armours_str" -> "Body Armours (str)", "Time-Lost_Ruby" -> "Time-Lost Ruby".
export function kindName (kind: string): string {
  const m = /^(.+?)_((?:str|dex|int)(?:_(?:str|dex|int))*)$/.exec(kind)
  return m ? `${m[1].replace(/_/g, ' ')} (${m[2].replace(/_/g, '/')})` : kind.replace(/_/g, ' ')
}

// "+(30-39) to maximum Life" -> "+(30-39)": the line's numbers, as the copy shows them.
const rollOf = (text: string) => text.split('\n').map(l => (l.match(/[+-]?\(-?[\d.]+--?[\d.]+\)%?|[+-]?\d+(?:\.\d+)?%?/g) ?? []).join(', ')).join(' / ')

// "+(30-39) to maximum Life" -> "+# to maximum Life": the wording, signs kept.
const shownLine = (text: string) => text.replace(/\(-?[\d.]+--?[\d.]+\)|\d+(?:\.\d+)?/g, '#').replace(/\n/g, ' / ')

// Kinds the game files split off that poe2db shows on another kind's page.
const POE2DB_PAGE: Record<string, string> = { Cannons: 'Crossbows', Bucklers_str_dex: 'Shields_str_dex' }
// One-base kinds (a class's odd base): a mod line's card shows the class's
// own kind rather than one of these when both have the same tiers.
const ONE_BASE = new Set(['Cannons', 'Bucklers_str_dex'])

const pct = (p: number) => p >= 0.1 ? `${Math.round(p * 100)}%` : p >= 0.001 ? `${(p * 100).toFixed(1)}%` : '<0.1%'

function card (data: Poe2ModTiers, g: Group, others: string[]): LookupCard {
  const weighted = g.mods.some(m => m.weight > 0)
  // 1.0's new mods have no weight yet (poe2db lags a patch): the pool misses
  // them, so every chance here reads high.
  const unknown = data.mods(g.kind).filter(m => m.gen === g.gen && !(m.weight > 0)).length
  const rows: LookupTableRow[] = g.mods.map(m => {
    const p = weighted ? data.chance(g.kind, m, CHANCE_LEVEL) : null
    const cells: LookupTableRow['cells'] = [`T${m.tier}`, rollOf(m.text), String(m.level), m.name]
    // A borrowed weight (poe2db gives the top tiers none) reads as a guess.
    if (weighted) cells.push(p == null ? 'not known' : `${m.guessed ? '~' : ''}${pct(p)}`)
    return { cells }
  })
  const head = ['Tier', 'Roll', 'Item level', 'Name']
  if (weighted) head.push(`Chance at ${CHANCE_LEVEL}`)
  const gen = g.gen === 'prefix' ? 'Prefix' : 'Suffix'
  const where = kindName(g.kind)
  const also = others.length ? ` · also ${others.slice(0, 3).join(', ')}${others.length > 3 ? ` +${others.length - 3}` : ''}` : ''
  const text = g.mods[0].text.replace(/\n/g, ' / ')
  return {
    id: `poe2-mod-tiers|${g.kind}|${g.gen}|${g.template}`,
    group: MOD_TIERS_GROUP,
    name: shownLine(g.mods[0].text),
    sub: `${gen} · ${g.mods.length} tier${g.mods.length === 1 ? '' : 's'} · ${where}${also}`,
    icon: 'fas fa-layer-group',
    title: text,
    sections: [
      { label: `${gen} tiers on ${where}`, table: { head, rows } },
      ...(weighted ? [{ text: [`Chance: how likely a new ${g.gen} on an item level ${CHANCE_LEVEL} ${where} is this tier, from poe2db's spawn weights (~: poe2db has none for that tier, so it's worked out from the next one or like items).`] }] : []),
      ...(unknown ? [{ text: [weighted ? `Weights not known for 1.0 yet for ${unknown} ${g.gen}es here: these chances read high.` : 'Chance: weights not known for 1.0 yet.'] }] : [])
    ],
    actions: [{ label: 'Open on poe2db', url: `https://poe2db.tw/us/${encodeURIComponent(POE2DB_PAGE[g.kind] ?? g.kind)}#ModifiersCalc` }]
  }
}

/** The lookup over one loaded table. */
export function poe2ModTierLookup (data: Poe2ModTiers): Lookup {
  return (query) => {
    const all = wordsOf(normText(query)).filter(w => !/^\d+$/.test(w))
    const classes = new Set<string>()
    const rest: string[] = []
    for (const w of all) {
      const slot = slotOf(w)
      if (slot) slot.forEach(c => classes.add(c))
      else rest.push(w)
    }
    // A slot word can be a mod word too ("energy shield", "flask charges",
    // "with bows"): when every word finds a mod line as it is, that reading wins.
    const whole = classes.size ? modQueryWords(all.join(' ')) : []
    const asMods = whole.length ? groupsOf(data).filter(g => startsWords(g.words, whole)) : []
    const parts = modQueryWords(rest.join(' '))
    if (!parts.length && !asMods.length) return []
    const hits = asMods.length ? asMods : groupsOf(data).filter(g => (!classes.size || classes.has(g.cls)) && startsWords(g.words, parts))
    // One card per mod line: the kind of gear with the most tiers of it, the
    // rest named on the card.
    const byLine = new Map<string, Group[]>()
    for (const g of hits) {
      const key = `${g.gen}|${g.template}`
      const list = byLine.get(key) ?? []
      list.push(g)
      byLine.set(key, list)
    }
    return [...byLine.values()]
      .map(list => {
        const best = [...list].sort((a, b) => b.mods.length - a.mods.length || Number(ONE_BASE.has(a.kind)) - Number(ONE_BASE.has(b.kind)) || a.kind.localeCompare(b.kind))[0]
        const others = [...new Set(list.filter(g => g !== best).map(g => kindName(g.kind).replace(/ \(.*\)$/, '')))]
          .filter(n => n !== kindName(best.kind).replace(/ \(.*\)$/, ''))
        return { best, others, score: list.length }
      })
      // Lines on more kinds of gear first (the common mod), then the shorter wording.
      .sort((a, b) => b.score - a.score || a.best.template.length - b.best.template.length)
      .slice(0, MAX_CARDS)
      .map(h => card(data, h.best, h.others))
  }
}

const table = shallowRef<Poe2ModTiers | null>(null)
let started = false
let generation = 0
onSharedDataChange(() => { generation++; started = false; table.value = null })
function lookup (): Lookup {
  if (!table.value) {
    if (!started) {
      started = true
      const mine = generation
      loadPoe2ModTiers().then(t => { if (mine === generation) table.value = t }, (e) => {
        if (mine === generation) started = false
        console.warn('[search] PoE 2 mod tiers did not load', e)
      })
    }
    return () => []
  }
  return poe2ModTierLookup(table.value)
}

export const provider: Poe2SearchProvider = { id: 'mod-tiers', order: 20, lookup }
