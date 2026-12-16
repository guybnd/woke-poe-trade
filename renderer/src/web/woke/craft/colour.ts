// Mod text split for colour: numbers bright, and the words that say what a
// line is about (damage types, resistances, life, mana, speed, crit) in their
// colour, so a tooltip reads at a glance. Colours live in CraftText.vue.
export interface TextPart { text: string, tone?: string }

const TONES: Array<[RegExp, string]> = [
  [/^Physical$/, 'physical'],
  [/^Fire$/, 'fire'],
  [/^Cold$/, 'cold'],
  [/^Lightning$/, 'lightning'],
  [/^Chaos$/, 'chaos'],
  [/^(?:all Elemental Resistances|Elemental Damage|Elemental)$/, 'elemental'],
  [/^(?:maximum Life|Life)$/, 'life'],
  [/^(?:maximum Mana|Mana)$/, 'mana'],
  [/^(?:maximum Energy Shield|Energy Shield)$/, 'es'],
  [/^(?:Armour|Evasion Rating|Evasion)$/, 'defence'],
  [/^(?:Attack Speed|Cast Speed|Movement Speed)$/, 'speed'],
  [/^Critical (?:Hit|Strike) (?:Chance|Multiplier)$|^Critical Damage Bonus$/, 'crit'],
  [/^(?:Strength|Dexterity|Intelligence|all Attributes)$/, 'attribute'],
  [/^(?:Rarity of Items found|Item Rarity)$/, 'rarity']
]

// A rolled number with its tier's range, as an advanced copy shows it: "10(6-10)".
const ROLLED = '([+-]?\\d[\\d,]*(?:\\.\\d+)?)\\((-?[\\d.]+)-(-?[\\d.]+)\\)(%?)'
const WORDS = new RegExp(`${ROLLED}|` + /([+-]?\(?-?\d[\d,]*(?:\.\d+)?(?:--?\d+(?:\.\d+)?\))?%?)|(all Elemental Resistances|Elemental Damage|maximum Energy Shield|Energy Shield|maximum Life|maximum Mana|Evasion Rating|Attack Speed|Cast Speed|Movement Speed|Critical (?:Hit|Strike) (?:Chance|Multiplier)|Critical Damage Bonus|Rarity of Items found|all Attributes|Physical|Fire|Cold|Lightning|Chaos|Elemental|Life|Mana|Armour|Evasion|Strength|Dexterity|Intelligence)/.source, 'g')

// The same lines show again on every press and hover: split each once.
const cache = new Map<string, TextPart[]>()

export function textParts (text: string): TextPart[] {
  let hit = cache.get(text)
  if (!hit) {
    if (cache.size > 4000) cache.clear()
    hit = split(text)
    cache.set(text, hit)
  }
  return hit
}

function split (text: string): TextPart[] {
  const out: TextPart[] = []
  let at = 0
  for (const m of text.matchAll(WORDS)) {
    if (m.index! > at) out.push({ text: text.slice(at, m.index) })
    if (m[1]) {
      out.push({ text: `${m[1]}${m[4]}`, tone: 'num' })
      out.push({ text: ` (${m[2]}–${m[3]})`, tone: 'range' })
    } else if (m[5]) out.push({ text: m[5], tone: 'num' })
    else out.push({ text: m[6], tone: TONES.find(([re]) => re.test(m[6]))?.[1] })
    at = m.index! + m[0].length
  }
  if (at < text.length || !out.length) out.push({ text: text.slice(at) })
  return out
}
