// An item from pathofexile.com's character window (character-sync.ts), as a
// PoB-shaped item, so it reads like one from a build.
import type { PobItem, PobModKind, PobRarity } from '../pob-parse'

// 10: supporter foil uniques. A frame we don't know counts as a unique.
const RARITY: Record<number, PobRarity> = { 0: 'NORMAL', 1: 'MAGIC', 2: 'RARE', 3: 'UNIQUE', 9: 'RELIC', 10: 'UNIQUE' }

const INFLUENCE: Record<string, string> = {
  shaper: 'Shaper', elder: 'Elder', crusader: 'Crusader', redeemer: 'Redeemer', hunter: 'Hunter', warlord: 'Warlord'
}

type Raw = Record<string, unknown>

const str = (v: unknown) => typeof v === 'string' ? v : ''
// Mod lines come as plain strings, or (3.30's replies) as { description,
// flags: { crafted, fractured } } objects.
interface ModLine { text: string, kind: PobModKind, vestigial?: boolean }
function modLines (v: unknown, kind: PobModKind = ''): ModLine[] {
  if (!Array.isArray(v)) return []
  const out: ModLine[] = []
  for (const x of v) {
    // A mod spanning two lines (a flask's two immunities) stays one entry:
    // the game's stat for it has the line break in it too.
    if (typeof x === 'string') {
      const text = cleanMod(x.replace(/\r\n/g, '\n'))
      if (text) out.push({ text, kind })
    } else if (x && typeof x === 'object' && typeof (x as Raw).description === 'string') {
      const flags = ((x as Raw).flags ?? {}) as Raw
      const k: PobModKind = flags.fractured === true ? 'fractured' : flags.crafted === true ? 'crafted' : kind
      const text = cleanMod(((x as Raw).description as string).replace(/\r\n/g, '\n'))
      if (text) out.push({ text, kind: k, ...(flags.vestigial === true ? { vestigial: true } : {}) })
    }
  }
  return out
}
const lines = (v: unknown): string[] => modLines(v).map(m => m.text)

// Newer replies mark terms up: "[ElementalDamage|Elemental Damage]" -> "Elemental Damage".
export function cleanMod (line: string): string {
  return line.replace(/\[([^\]|]*)\|([^\]]*)\]/g, '$2').replace(/\[([^\]|]*)\]/g, '$1').trim()
}

// The game marks some names with <<set:MS>> style tags.
const tagless = (s: string) => s.replace(/<<[^>]*>>/g, '').trim()

function property (item: Raw, name: string): number | undefined {
  const props = Array.isArray(item.properties) ? item.properties as Raw[] : []
  const p = props.find(x => x && x.name === name)
  const first = p && Array.isArray(p.values) ? (p.values as unknown[][])[0]?.[0] : undefined
  if (typeof first !== 'string') return undefined
  const m = /-?\d+/.exec(first)
  return m ? Number(m[0]) : undefined
}

// A text property's first value, e.g. a jewel's "Radius": "Large".
function textProperty (item: Raw, name: string): string | undefined {
  const props = Array.isArray(item.properties) ? item.properties as Raw[] : []
  const p = props.find(x => x && x.name === name)
  const first = p && Array.isArray(p.values) ? (p.values as unknown[][])[0]?.[0] : undefined
  return typeof first === 'string' && first.trim() ? first.trim() : undefined
}

// "Quality (Resistance Modifiers)": a catalyst's quality, not the item's own.
function catalystQuality (item: Raw): number | undefined {
  const props = Array.isArray(item.properties) ? item.properties as Raw[] : []
  const p = props.find(x => x && typeof x.name === 'string' && /^Quality \(.+\)$/.test(x.name))
  const first = p && Array.isArray(p.values) ? (p.values as unknown[][])[0]?.[0] : undefined
  const m = typeof first === 'string' ? /\d+/.exec(first) : null
  return m ? Number(m[0]) : undefined
}

// R, G, B, W or A (abyss). Older replies name the colour (sColour); newer
// ones may only give the attribute (attr: S, D, I, G for white, A, DV).
const ATTR_COLOUR: Record<string, string> = { S: 'R', D: 'G', I: 'B', G: 'W', A: 'A', DV: 'A' }
export function socketColour (s: Raw | undefined): string {
  const c = str(s?.sColour)
  if (c) return c === 'DV' ? 'A' : c
  return ATTR_COLOUR[str(s?.attr)] ?? 'W'
}

// "R-G-B G": sockets in one group are linked.
function socketText (item: Raw): string {
  const sockets = Array.isArray(item.sockets) ? item.sockets as Raw[] : []
  let out = ''
  let group: unknown = null
  for (const s of sockets) {
    if (out) out += s?.group === group ? '-' : ' '
    out += socketColour(s)
    group = s?.group
  }
  return out
}

export function wornItem (raw: Raw): PobItem {
  const rarity = RARITY[typeof raw.frameType === 'number' ? raw.frameType : -1] ?? 'UNIQUE'
  const name = tagless(str(raw.name))
  const typeLine = tagless(str(raw.typeLine))
  const baseType = tagless(str(raw.baseType)) || typeLine
  const named = rarity === 'RARE' || rarity === 'UNIQUE' || rarity === 'RELIC'

  const enchants = lines(raw.enchantMods)
  // A Vestigial unique's inherited implicit is flagged. Its base stays the plain
  // one, for PoB text and weapon stats.
  const implicitLines = modLines(raw.implicitMods)
  const implicits = implicitLines.map(m => m.text)
  // Older replies list fractured and crafted mods apart; newer ones flag them
  // among the explicit ones. Fractured first, crafted last, as PoB orders them.
  // Foulborn uniques' mutated mods, and a flask's utility mods, count like any other.
  const all = [
    ...modLines(raw.fracturedMods, 'fractured'),
    ...modLines(raw.utilityMods),
    ...modLines(raw.explicitMods),
    ...modLines(raw.mutatedMods),
    ...modLines(raw.craftedMods, 'crafted')
  ]
  const order: Record<string, number> = { fractured: 0, '': 1, crafted: 2 }
  const sorted = all.map((m, i) => ({ m, i })).sort((a, b) => order[a.m.kind] - order[b.m.kind] || a.i - b.i).map(x => x.m)
  const mods = sorted.map(m => m.text)
  const modKinds: PobModKind[] = sorted.map(m => m.kind)

  const influences = raw.influences && typeof raw.influences === 'object'
    ? Object.keys(raw.influences).filter(k => (raw.influences as Raw)[k] === true && INFLUENCE[k]).map(k => INFLUENCE[k])
    : []

  const item: PobItem = {
    rarity,
    // A normal item's typeLine may carry "Superior" or "Synthesised": the base reads surely.
    name: named ? name : rarity === 'NORMAL' ? baseType : typeLine,
    base: named ? baseType : '',
    sockets: socketText(raw),
    // PoB needs it to find the passives a radius jewel (timeless, Thread of Hope) touches.
    radius: textProperty(raw, 'Radius'),
    // item-text.ts writes implicits PoB marks crafted as enchants.
    implicits: [...enchants, ...implicits],
    implicitKinds: [...enchants.map(() => 'crafted' as const), ...implicitLines.map(m => m.vestigial ? 'vestigial' as const : '' as const)],
    mods,
    modKinds,
    itemLevel: typeof raw.ilvl === 'number' ? raw.ilvl : undefined,
    quality: property(raw, 'Quality'),
    catalystQuality: catalystQuality(raw),
    armour: property(raw, 'Armour'),
    evasion: property(raw, 'Evasion Rating'),
    energyShield: property(raw, 'Energy Shield'),
    ward: property(raw, 'Ward'),
    corrupted: raw.corrupted === true || undefined,
    mirrored: raw.duplicated === true || undefined,
    influences: influences.length ? influences : undefined,
    vestigial: raw.vestigial === true || undefined
  }
  return item
}

export const SIGNED_OUT = 'Signed out of pathofexile.com.'

// Which character to read, from a get-characters reply: the one the site
// marks as last played; else the game log's name if it is yours; else your
// highest level one in the league the app is set to, else in any league. The
// site's whole entry (league, class, level); null: the reply isn't a
// character list.
export function characterEntry (body: string, hint: string, league: string | null): Raw | null {
  let json: unknown
  try {
    json = JSON.parse(body)
  } catch {
    return null
  }
  const raw = Array.isArray(json) ? json : (json as Raw | null)?.characters
  if (!Array.isArray(raw)) return null
  const list = (raw as Raw[]).filter(c => c && typeof c.name === 'string')
  const active = list.find(c => c.lastActive === true)
  if (active) return active
  const named = hint ? list.find(c => c.name === hint) : undefined
  if (named) return named
  const level = (c: Raw) => typeof c.level === 'number' ? c.level : 0
  const best = (cs: Raw[]) => cs.slice().sort((x, y) => level(y) - level(x))[0] as Raw | undefined
  return best(list.filter(c => league != null && c.league === league)) ?? best(list) ?? null
}
