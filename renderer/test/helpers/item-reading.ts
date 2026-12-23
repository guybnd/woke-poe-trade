// One item copy's reading as text: what it is, its numbers and marks, and each
// mod with its roll. For test/woke/item-readings.test.ts.
import type { ParsedItem } from '@/parser'
import type { ParsedModifier } from '@/parser/advanced-mod-desc'
import type { ParsedStat } from '@/parser/stat-translations'

// Told in another way, or as long as the copy itself.
const LEFT_OUT = new Set(['info', 'uniqueBase', 'infoVariants', 'name', 'baseType', 'rarity', 'category', 'newMods', 'statsByType', 'unknownModifiers', 'rawText', 'mercenarySkills', 'logbookAreaMods'])
const range = (r: { min: number, max: number }) => `${r.min} to ${r.max}`

function statLine ({ stat, translation, roll }: ParsedStat): string {
  const parts = [stat.ref]
  if (translation.string !== stat.ref) parts.push(`worded ${JSON.stringify(translation.string)}`)
  if (roll) {
    parts.push(`= ${roll.value}`)
    if (roll.min !== roll.value || roll.max !== roll.value) parts.push(`(${range(roll)})`)
    if (roll.pair) parts.push(`pair ${roll.pair.join(' and ')}`)
    if (roll.generation) parts.push(roll.generation)
    if (roll.unscalable) parts.push('unscalable')
  }
  return parts.join(' ')
}

function modLines ({ info, stats }: ParsedModifier): string[] {
  const { tags, ...rest } = info
  const head = Object.entries(rest).filter(([, v]) => v !== undefined).sort(([a], [b]) => a < b ? -1 : 1).map(([k, v]) => `${k} ${v}`)
  if (tags.length) head.push(`tags ${tags.join(', ')}`)
  return [`  [${head.join('; ')}]`, ...stats.map(s => `    ${statLine(s)}`)]
}

// A value that is an item's data entry (a map's area, a Vaal gem's gem) is its name.
const plain = (value: unknown): string => typeof value === 'object' && value !== null && 'refName' in value
  ? String(value.refName)
  : JSON.stringify(value)

export function itemReading (item: ParsedItem): string {
  const { info, uniqueBase } = item
  const numbers = Object.entries(item)
    .filter(([key, value]) => !LEFT_OUT.has(key) && value !== undefined && value !== false && !(Array.isArray(value) && !value.length))
    .sort(([a], [b]) => a < b ? -1 : 1)
    .map(([key, value]) => `  ${key}: ${plain(value)}`)
  // What the search adds up, where a stat has more than one mod.
  const totals = item.statsByType.filter(c => c.sources.length > 1)
    .map(c => `  total ${c.type} ${c.stat.ref}: ${c.sources.map(s => s.contributes?.value ?? 'no number').join(' + ')}`)
  return [
    [item.rarity, item.category, info.refName, uniqueBase && `on ${uniqueBase.refName}`].filter(Boolean).join(' · '),
    ...numbers,
    ...item.newMods.flatMap(modLines),
    ...(item.logbookAreaMods ?? []).flatMap(area => ['  area', ...area.flatMap(modLines)]),
    ...(item.mercenarySkills ?? []).map(group => `  skill ${group.map(statLine).join(' + ')}`),
    ...totals,
    ...item.unknownModifiers.map(u => `  not read [${u.type}]: ${JSON.stringify(u.text)}`)
  ].join('\n')
}
