// Splits item text so the words that carry meaning get their colour (Guy's
// tooltip colour picks, 2026-12-19, WOKEPOET-1076): the damage types, Life,
// Mana and Energy Shield, and the ailments in their element's colour. Only the
// game's capitalised words: "Monsters fire 2 additional Projectiles" stays
// plain. A rolled number with its range ("130(120-149)") splits into the roll
// and the range. The colours live in item-words.css (.w-ele[data-ele]).
export type WordColour = 'fire' | 'cold' | 'lightning' | 'chaos' | 'physical' | 'life' | 'mana' | 'es' | 'poison' | 'bleed'
export type ElementPart = { text: string, ele?: WordColour, roll?: true, range?: true }

const COLOUR: Record<string, WordColour> = {
  'Fire': 'fire',
  'Cold': 'cold',
  'Lightning': 'lightning',
  'Chaos': 'chaos',
  'Physical': 'physical',
  'Life': 'life',
  'Mana': 'mana',
  'Energy Shield': 'es'
}
// Ailments take their element's colour; Poison and Bleeding their own.
const AILMENT: Array<[RegExp, WordColour]> = [
  [/^(?:Ignit|Scorch)/, 'fire'],
  [/^(?:Shock|Electrocut)/, 'lightning'],
  [/^(?:Freez|Frozen|Chill)/, 'cold'],
  [/^Poison/, 'poison'],
  [/^Bleed/, 'bleed']
]
const AILMENTS = 'Ignit(?:e[sd]?|ing|ion)|Scorch(?:e[sd]|ing)?|Shock(?:ed|s|ing)?|Electrocut(?:e[sd]?|ion)|Freez(?:e[sd]?|ing)|Frozen|Chill(?:ed|s|ing)?|Poison(?:ed|s|ous)?|Bleed(?:ing|s)?'
const WORDS = new RegExp(`(\\d[\\d,]*(?:\\.\\d+)?)(\\(-?[\\d.]+-[\\d.]+\\))|\\b(Fire|Cold|Lightning|Chaos|Physical|Life|Mana|Energy Shield|${AILMENTS})\\b`, 'g')

export function wordColour (word: string): WordColour | undefined {
  return COLOUR[word] ?? AILMENT.find(([re]) => re.test(word))?.[1]
}

// The same lines show on every hover: split each once.
const cache = new Map<string, ElementPart[]>()

export function elementParts (text: string): ElementPart[] {
  let hit = cache.get(text)
  if (!hit) {
    if (cache.size > 4000) cache.clear()
    hit = split(text)
    cache.set(text, hit)
  }
  return hit
}

function split (text: string): ElementPart[] {
  const out: ElementPart[] = []
  let at = 0
  for (const m of text.matchAll(WORDS)) {
    if (m.index! > at) out.push({ text: text.slice(at, m.index) })
    if (m[1]) {
      out.push({ text: m[1], roll: true })
      out.push({ text: m[2], range: true })
    } else out.push({ text: m[3], ele: wordColour(m[3]) })
    at = m.index! + m[0].length
  }
  if (at < text.length || !out.length) out.push({ text: text.slice(at) })
  return out
}
