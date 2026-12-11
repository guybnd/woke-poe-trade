// Trade searches per game (WOKEPOET-729, wave 1). PoE 2 keeps a saved list of
// its own on the same widget under `poe2`, so the two games' searches never mix
// and PoE 1's list stays exactly as it was. In PoE 1 every function here hands
// back PoE 1's list and PoE 1's URL rules unchanged. Kept outside a poe2/
// folder: it is the game switch itself, needed at startup in both games.
import { toRaw } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { leagueOf, withLeague } from './widget'
import type { TradeSearchList, TradeSearchesWidget } from './widget'

// The list the current game uses: the widget itself in PoE 1, its `poe2`
// list in PoE 2 (made empty the first time). It is made through the
// reactive widget, so a computed that read the list before (gameListRead in
// Settings) sees it; the next save carries it.
export function gameList (widget: TradeSearchesWidget, poe2 = isPoe2Data()): TradeSearchList {
  if (!poe2) return widget
  const raw = toRaw(widget)
  if (!raw.poe2 || !Array.isArray(raw.poe2.entries)) widget.poe2 = { entries: [] }
  return widget.poe2!
}

// The same list for reading only: PoE 2's is never made here, so a window
// that only looks (Settings, hotkeys, Ctrl+Space) never changes the settings.
const NO_SEARCHES: TradeSearchList = Object.freeze({ entries: Object.freeze([]) as unknown as TradeSearchList['entries'] })
export function gameListRead (widget: TradeSearchesWidget, poe2 = isPoe2Data()): TradeSearchList {
  if (!poe2) return widget
  return Array.isArray(widget.poe2?.entries) ? widget.poe2! : NO_SEARCHES
}

// PoE 2's trade URLs: /trade2/search/poe2/<League>/<id> (and /exchange/).
const POE2_LEAGUE_IN_URL = /(\/trade2\/(?:search|exchange)\/poe2\/)([^/?#]+)/

export function poe2LeagueOf (url: string): string | null {
  const m = POE2_LEAGUE_IN_URL.exec(url)
  if (!m) return null
  try { return decodeURIComponent(m[2]) } catch { return m[2] }
}

export function poe2WithLeague (url: string, league: string | null | undefined): string {
  if (!league) return url
  return url.replace(POE2_LEAGUE_IN_URL, (_all, head: string) => head + encodeURIComponent(league))
}

// The league in a saved search's URL, and the URL in another league, by the
// current game's URL shape.
export function gameLeagueOf (url: string, poe2 = isPoe2Data()): string | null {
  return poe2 ? poe2LeagueOf(url) : leagueOf(url)
}
export function gameWithLeague (url: string, league: string | null | undefined, poe2 = isPoe2Data()): string {
  return poe2 ? poe2WithLeague(url, league) : withLeague(url, league)
}

// The editor's example link in PoE 2.
export const POE2_URL_PLACEHOLDER = 'https://www.pathofexile.com/trade2/search/poe2/…'
