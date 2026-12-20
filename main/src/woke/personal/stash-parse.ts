// Turns character-window/get-stash-items replies into the small item records
// we keep. Pure, so it is tested with fixtures.

export interface StashTabInfo {
  id: string
  index: number
  name: string
  type: string
  colour: string | null
  hidden: boolean
}

export interface StashItem {
  name: string
  typeLine: string
  baseType: string
  // 0 normal, 1 magic, 2 rare, 3 unique, 4 gem, 5 currency, 6 card, 7 quest, 9 relic.
  frame: number
  stack: number
  icon: string
  ilvl?: number
  gemLevel?: number
  quality?: number
  mapTier?: number
  links?: number
  corrupted?: boolean
  unidentified?: boolean
  foulborn?: boolean
  // Kept for gear, so a later view can price rares.
  mods?: string[]
}

export interface StashReply {
  tabs: StashTabInfo[] | null
  items: StashItem[]
}

export class StashApiError extends Error {
  constructor (message: string, readonly code: number | null) { super(message) }
}

type Raw = Record<string, unknown>

const str = (v: unknown) => typeof v === 'string' ? v : ''
const num = (v: unknown) => typeof v === 'number' && Number.isFinite(v) ? v : undefined

// "20 (Max)", "+20%", "16" -> the first number.
function firstNumber (text: string): number | undefined {
  const m = /-?\d+/.exec(text)
  return m ? Number(m[0]) : undefined
}

function property (item: Raw, name: string): number | undefined {
  const props = Array.isArray(item.properties) ? item.properties as Raw[] : []
  const p = props.find(x => x && x.name === name)
  const values = p && Array.isArray(p.values) ? p.values as unknown[][] : []
  const first = values[0]?.[0]
  return typeof first === 'string' ? firstNumber(first) : undefined
}

function linkCount (item: Raw): number | undefined {
  if (!Array.isArray(item.sockets) || !item.sockets.length) return undefined
  const groups = new Map<number, number>()
  for (const s of item.sockets as Raw[]) {
    const g = num(s?.group) ?? 0
    groups.set(g, (groups.get(g) ?? 0) + 1)
  }
  return Math.max(...groups.values())
}

// The game marks some names with <<set:MS>> style tags.
function clean (s: string) {
  return s.replace(/<<[^>]*>>/g, '').trim()
}

// 9 relic, 10 foil: uniques too (Net worth keys Mageblood and Grand Spectrum by their mods).
const GEAR_FRAMES = new Set([1, 2, 3, 9, 10])

export function parseItem (raw: unknown): StashItem | null {
  if (!raw || typeof raw !== 'object') return null
  const item = raw as Raw
  const typeLine = clean(str(item.typeLine))
  if (!typeLine) return null
  const frame = num(item.frameType) ?? 0
  const out: StashItem = {
    name: clean(str(item.name)),
    typeLine,
    baseType: clean(str(item.baseType)) || typeLine,
    frame,
    stack: Math.max(1, num(item.stackSize) ?? 1),
    icon: str(item.icon)
  }
  const ilvl = num(item.ilvl)
  if (ilvl) out.ilvl = ilvl
  if (frame === 4) {
    out.gemLevel = property(item, 'Level')
    out.quality = property(item, 'Quality') ?? 0
  }
  const tier = property(item, 'Map Tier')
  if (tier) out.mapTier = tier
  const links = linkCount(item)
  if (links) out.links = links
  if (item.corrupted === true) out.corrupted = true
  if (item.identified === false) out.unidentified = true
  if (item.mutated === true) out.foulborn = true
  if (GEAR_FRAMES.has(frame)) {
    const mods: string[] = []
    for (const key of ['enchantMods', 'implicitMods', 'fracturedMods', 'explicitMods', 'craftedMods']) {
      const list = item[key]
      // Plain lines, or 3.30's { description, flags } objects.
      if (Array.isArray(list)) {
        for (const m of list) {
          const text = typeof m === 'string' ? m : m && typeof m === 'object' && typeof (m as Raw).description === 'string' ? (m as Raw).description as string : null
          if (text) mods.push(text)
        }
      }
    }
    if (mods.length) out.mods = mods
  }
  return out
}

function colourOf (tab: Raw): string | null {
  const c = tab.colour as Raw | undefined
  if (!c) return null
  const [r, g, b] = [num(c.r), num(c.g), num(c.b)]
  if (r == null || g == null || b == null) return null
  return `#${[r, g, b].map(v => Math.max(0, Math.min(255, v)).toString(16).padStart(2, '0')).join('')}`
}

export function parseTabs (list: unknown): StashTabInfo[] {
  if (!Array.isArray(list)) return []
  const out: StashTabInfo[] = []
  for (const t of list as Raw[]) {
    if (!t || typeof t !== 'object') continue
    const index = num(t.i)
    if (index == null) continue
    out.push({
      id: str(t.id) || `i${index}`,
      index,
      name: str(t.n) || `Tab ${index + 1}`,
      type: str(t.type),
      colour: colourOf(t),
      hidden: t.hidden === true
    })
  }
  return out
}

export function parseStashReply (body: string): StashReply {
  let json: Raw
  try {
    json = JSON.parse(body) as Raw
  } catch {
    throw new StashApiError('pathofexile.com sent something that isn\'t stash data.', null)
  }
  if (json?.error && typeof json.error === 'object') {
    const e = json.error as Raw
    throw new StashApiError(str(e.message) || 'pathofexile.com refused the read.', num(e.code) ?? null)
  }
  const items: StashItem[] = []
  if (Array.isArray(json.items)) {
    for (const raw of json.items) {
      const item = parseItem(raw)
      if (item) items.push(item)
    }
  }
  return { tabs: 'tabs' in json ? parseTabs(json.tabs) : null, items }
}

// ---------- the map tab, through /api/stash/<league>/<id>[/<child>] ----------
// get-stash-items sends a map tab empty. /api/stash (same login) sends the tab
// with one child per section: each tier, each unique map, and each special map
// (Nightmare, Valdo, guardians, conquerors...), with how many maps it holds.
// A child's own reply carries its items, in the usual item shape.

export interface MapSection {
  id: string
  // 'special', 'unique', 'tier16'...
  section: string
  // The map the section holds, e.g. "Nightmare Map", "The Eradicator".
  name: string
  count: number
}

export interface ApiStashReply {
  id: string
  children: MapSection[]
  items: StashItem[]
}

// The map tab's id in /api/stash: the first 10 characters of the id
// get-stash-items lists it by. Null when that id isn't one.
export function apiStashId (tabId: string): string | null {
  return /^[0-9a-f]{10}/i.test(tabId) ? tabId.slice(0, 10).toLowerCase() : null
}

export function parseApiStash (body: string): ApiStashReply {
  let json: Raw
  try {
    json = JSON.parse(body) as Raw
  } catch {
    throw new StashApiError('pathofexile.com sent something that isn\'t stash data.', null)
  }
  if (json?.error && typeof json.error === 'object') {
    const e = json.error as Raw
    throw new StashApiError(str(e.message) || 'pathofexile.com refused the read.', num(e.code) ?? null)
  }
  const stash = json?.stash && typeof json.stash === 'object' ? json.stash as Raw : null
  if (!stash) throw new StashApiError('pathofexile.com sent something that isn\'t stash data.', null)
  const children: MapSection[] = []
  if (Array.isArray(stash.children)) {
    for (const c of stash.children as Raw[]) {
      if (!c || typeof c !== 'object' || !str(c.id)) continue
      const meta = (c.metadata && typeof c.metadata === 'object' ? c.metadata : {}) as Raw
      const map = (meta.map && typeof meta.map === 'object' ? meta.map : {}) as Raw
      children.push({ id: str(c.id), section: str(map.section), name: clean(str(map.name)), count: Math.max(0, num(meta.items) ?? 0) })
    }
  }
  const items: StashItem[] = []
  if (Array.isArray(stash.items)) {
    for (const raw of stash.items) {
      const item = parseItem(raw)
      if (item) items.push(item)
    }
  }
  return { id: str(stash.id), children, items }
}

// The sections read: special maps only. Tiers and unique maps stay unread.
export function specialSections (children: MapSection[]): MapSection[] {
  return children.filter(c => c.section === 'special')
}

// Tabs never worth reading again on a quiet read: only things to take out.
export function isRemoveOnly (tab: StashTabInfo): boolean {
  return /\(Remove-only\)/i.test(tab.name)
}

// Hideout areas in Client.txt: `Generating level 1 area "HideoutCelestial"`.
const HIDEOUT_LINE = /Generating level \d+ area "Hideout[^"]*"/

export function entersHideout (lines: string[]): boolean {
  return lines.some(l => HIDEOUT_LINE.test(l))
}

const AREA_LINE = /Generating level \d+ area "[^"]+"/

export function entersArea (lines: string[]): boolean {
  return lines.some(l => AREA_LINE.test(l))
}
