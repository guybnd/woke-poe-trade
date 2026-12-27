// The in-overlay page for an item: which sites it has, their links, and what a
// hotkey does while the page is open.
import { shallowRef } from 'vue'
import type { ParsedItem } from '@/parser'
import { lookupNatively } from '../shared/native'

export type LookupTab = 'wiki' | 'poedb' | 'coe'

export const TAB_LABELS: Record<LookupTab, string> = {
  wiki: 'Wiki',
  poedb: 'poedb',
  coe: 'Craft of Exile'
}

// The panel's other two tabs: the saved list, and a saved page you opened from it.
export type PanelTab = LookupTab | 'bookmarks' | 'page'

// Each tab's small site glyph (polish round 2), the same in both games (PoE
// 2's tabs are poe2wiki, poe2db and Craft of Exile's PoE 2 calculator).
export const TAB_GLYPHS: Record<PanelTab, string> = {
  wiki: 'fas fa-book',
  poedb: 'fas fa-database',
  coe: 'fas fa-hammer',
  bookmarks: 'fas fa-star',
  page: 'fas fa-bookmark'
}

export type LookupKeys = Record<LookupTab | 'bookmarks', string | null>

export interface Bookmark {
  id: number
  name: string
  url: string
}

export interface LookupRequest {
  // No item when the bookmarks hotkey opened it.
  item: ParsedItem | null
  tab: LookupTab | 'bookmarks'
  // Screen position of the hotkey press, which picks the panel's side.
  position?: { x: number, y: number }
}

// The hotkey event for opening the panel on its bookmarks, with no item.
export const BOOKMARKS_TARGET = 'item-lookup-bookmarks'

// Read by the item info widget, which shows the panel.
export const lookupRequest = shallowRef<LookupRequest | null>(null)

// Opens an item's page: in the item info widget, or in the native app's own window.
export function askLookup (item: ParsedItem, tab: LookupTab, position?: { x: number, y: number }) {
  const { name, refName } = item.info
  const right = position && position.x > window.screenX + window.innerWidth / 2
  if (lookupNatively(tab, { name, refName, text: item.rawText, craft: canCraft(item) }, right)) return
  lookupRequest.value = { item, tab, position }
}

export type UrlItem = Pick<ParsedItem, 'rawText'> & { info: Pick<ParsedItem['info'], 'refName'> }
export type LookupUrlFn = (tab: LookupTab, item: UrlItem) => string

// The other game's sites (PoE 2: item-lookup/poe2/links.ts, set by game.ts).
let gameLookupUrl: LookupUrlFn | null = null
export function useGameLookupUrl (fn: LookupUrlFn | null) { gameLookupUrl = fn }

export function lookupUrl (tab: LookupTab, item: UrlItem): string {
  if (gameLookupUrl) return gameLookupUrl(tab, item)
  const refName = item.info.refName
  switch (tab) {
    case 'wiki':
      // 3.30 maps copy as plain "Map", with no area: the wiki's list of maps.
      if (refName === 'Map') return 'https://www.poewiki.net/wiki/List_of_maps'
      return `https://www.poewiki.net/wiki/${encodeURIComponent(refName.replaceAll(' ', '_'))}`
    case 'poedb': {
      const slug = encodeURIComponent(refName.replaceAll("'", '').replaceAll(' ', '_'))
      return `https://poedb.tw/us/${slug}`
    }
    case 'coe':
      return `https://craftofexile.com/?game=poe1&eimport=${encodeURIComponent(item.rawText)}`
  }
}

// An item the app's data doesn't know yet (new in a patch: PoE 2 1.0's new
// bases and uniques) can't be read in full, and its wiki key did nothing. It
// still has a page under the name on its copy: a unique's own name, a rare's
// base, a quality item's base without "Superior", anything else's name line.
// An identified magic item's name has its affixes in it, and which words are
// the base isn't known without the data: no page for that one. English
// copies only; another language's names wouldn't find the English wiki.
export function namePlateItem (text: string): ParsedItem | null {
  const blocks = text.split(/\r?\n--------/).map(b => b.split(/\r?\n/).map(l => plainName(l.trim())).filter(Boolean))
  const plate = blocks[0]
  if (plate.length && /^Item Class: /.test(plate[0])) plate.shift()
  // PoE 2 puts "You cannot use this item..." under the rarity when the
  // character can't, and the name in the next block.
  if (plate.length === 2 && /^You cannot use this item/.test(plate[1])) plate.splice(1, 1, ...(blocks[1] ?? []))
  const rarity = /^Rarity: (.+)$/.exec(plate[0] ?? '')?.[1]
  if (!rarity) return null
  const [name, base] = plate.slice(1)
  if (!name) return null
  if (rarity === 'Magic' && !/^Unidentified( \(Tier \d+\))?$/m.test(text)) return null
  // PoE 2's Verisium gear reads "Exceptional Vaal Tower Shield": the base is the rest.
  const refName = rarity === 'Rare' && base
    ? base.replace(/^Exceptional /, '')
    : rarity === 'Normal' ? name.replace(/^Superior /, '').replace(/^Exceptional /, '') : name
  // Built by hand: the website loads this file and has no runtime parser code.
  return {
    info: { name: refName, refName, namespace: 'ITEM', icon: '' },
    isUnidentified: false,
    isCorrupted: /^Corrupted$/m.test(text),
    newMods: [],
    statsByType: [],
    unknownModifiers: [],
    influences: [],
    rawText: text
  }
}

// The copy's markup, as the parser drops it: <<set:..>> goes, and an
// <if:..>{..} keeps its text.
function plainName (line: string): string {
  return line
    .replace(/<<set:.+?>>/g, '')
    .replace(/<(if:.+?|elif:.+?|else)>{(.+?)}/g, (_, type: string, body: string) => type.startsWith('if:') ? body : '')
}

type CraftFacts = { info: { craftable?: { category: string } }, isCorrupted: boolean, isMirrored?: boolean }

// The other game's Craft of Exile classes (PoE 2: item-lookup/poe2/links.ts,
// set by game.ts): its data marks gems and currency craftable too.
let gameCraftable: ((category: string) => boolean) | null = null
export function useGameCraftable (fn: ((category: string) => boolean) | null) { gameCraftable = fn }

export function canCraft (item: CraftFacts): boolean {
  const c = item.info.craftable
  return Boolean(c) && (gameCraftable?.(c!.category) ?? true) && !item.isCorrupted && !item.isMirrored
}

// Craft of Exile can't do anything with a corrupted or mirrored item, so it only
// gets a tab for those when you asked for it by its hotkey.
export function lookupTabs (item: CraftFacts | null, opened: LookupTab | 'bookmarks'): LookupTab[] {
  if (!item) return []
  return canCraft(item) || opened === 'coe' ? ['wiki', 'poedb', 'coe'] : ['wiki', 'poedb']
}

export type LookupKeyAction =
  { type: 'popout' } |
  { type: 'switch', tab: LookupTab | 'bookmarks' } |
  null

// The key of the tab you're on sends it to your browser; another tab's key goes
// to that tab, if the item has it.
export function lookupKeyAction (key: string, active: PanelTab, tabs: LookupTab[], keys: LookupKeys): LookupKeyAction {
  if (active === 'bookmarks' && keys.bookmarks === key) return null
  if (active !== 'page' && keys[active] === key) return { type: 'popout' }
  if (keys.bookmarks === key) return { type: 'switch', tab: 'bookmarks' }
  const tab = tabs.find(t => keys[t] === key)
  return tab ? { type: 'switch', tab } : null
}

export function isWebUrl (url: string | undefined): url is string {
  if (!url) return false
  try {
    const { protocol } = new URL(url)
    return protocol === 'https:' || protocol === 'http:'
  } catch {
    return false
  }
}

// Only web pages go out to the OS shell, whatever a page navigated to.
export function popOutUrl (current: string | undefined, fallback: string): string {
  return isWebUrl(current) ? current : fallback
}

// Saves the page, or removes it if it's already saved. A page that isn't a web
// page is never saved.
export function toggleBookmark (list: Bookmark[], url: string | undefined, title: string | undefined): Bookmark[] {
  if (!isWebUrl(url)) return list
  if (list.some(b => b.url === url)) return list.filter(b => b.url !== url)
  const name = title?.trim() || new URL(url).hostname
  return [...list, { id: Math.max(0, ...list.map(b => b.id)) + 1, name, url }]
}

export function matchBookmarks (list: Bookmark[], filter: string): Bookmark[] {
  const needle = filter.trim().toLowerCase()
  return list.filter(b => isWebUrl(b.url) && (!needle || b.name.toLowerCase().includes(needle) || b.url.toLowerCase().includes(needle)))
}

// The page gets the keyboard, so a key with no Ctrl or Alt would be taken from
// whatever you type into it. Such a key doesn't work inside the panel.
export function panelKey (key: string | null): string | null {
  if (!key) return null
  return /^F\d+$/.test(key) || /(^|\+ )(Ctrl|Alt) \+/.test(key) ? key : null
}

// A key press this soon after opening is a held key or a double tap, not a
// request to leave the overlay.
export const POP_OUT_GUARD_MS = 400
