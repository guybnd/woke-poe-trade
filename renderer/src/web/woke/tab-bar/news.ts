// What's new, said in game: a tool with something new gets a "New" seal in
// All tools until the player points at it, the rail's All tools button counts
// them, and a What's new icon in the dock lists each line until it's shown or
// dismissed. Add a line here with a feature that's worth a look; take old
// lines out after a release or two. Players who just installed see none.
import type { WokeModulesConfig } from '../modules'
import type { Game } from '../game-profile'

export interface NewsItem {
  // Stays the same for the life of the line: it's what "seen" remembers.
  id: string
  wmType: string
  // The tool's name, as the dock's What's new card heads the line.
  name: string
  // Shown along the launcher's foot when the row is pointed at, and in the
  // dock's What's new card.
  note: string
  // Where the card's "Show me" goes: the tab of the tool (goto.ts
  // GOTO_TARGETS; required for a tool that has tabs there), or a Settings
  // page by its name instead.
  goto?: string
  settingsPage?: string
  // Price check has many lines: the dock's What's new card groups them by
  // this under the tool's name ("Price check · Tooltips"). Required there
  // (news.test.ts), left out elsewhere.
  topic?: NewsTopic
  // The release the line ships in (main/package.json's version, patch + 1).
  // It stops showing two releases later, so lines nobody took out still go.
  since: string
  // The games the line is news in (game-profile.ts). Left out: PoE 1 only, so
  // a PoE 2 player isn't told about a PoE 1 feature of a tool both games have.
  games?: readonly Game[]
}

export type NewsTopic = 'Tooltips' | 'Maps' | 'Prices & search' | 'Related'

export const NEWS: NewsItem[] = [
  { id: 'map-mods-trials-poe2', since: '1.330.26', games: ['poe2'], wmType: 'woke-map-mods', goto: 'trials', name: 'Map mods', note: 'New: in PoE 2, a Trials tab: rate each trial modifier and affliction; Ctrl+Space shows your ratings' },
  { id: 'map-mods-juice-poe2', since: '1.330.26', games: ['poe2'], wmType: 'woke-map-mods', goto: 'juice', name: 'Map mods', note: 'New: in PoE 2, a Juice tab: pick a goal (rarity, Breach) for the tablet and waystone mods that give it' },
  { id: 'price-check-seller-hover', since: '1.330.25', wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: point at a Listed time to see its seller, and their other listings light up' },
  { id: 'price-check-card-set', since: '1.330.24', wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: a div card\'s quick price card shows what its full set gives, and both prices' },
  { id: 'watchers-eye-finder', since: '1.330.24', wmType: 'woke-watchers-eye', name: "Watcher's Eye finder", note: "New: tick your auras, pick Watcher's Eye mods from the full list, and price that jewel in one search" },
  { id: 'search-unique-mods', since: '1.330.23', wmType: 'woke-search', name: 'Search', note: 'New: type part of a mod ("item rarity 50") for every unique with it, priced; Foulborn and Vestigial too' },
  { id: 'map-price-check-exclude-bad-mods', since: '1.330.22', wmType: 'price-check', name: 'Price check', topic: 'Maps', note: 'New: Exclude my bad mods on a map\'s Farming template leaves out maps with any of its Not mods' },
  { id: 'pob-import-all-sites', since: '1.330.22', wmType: 'woke-pob-builds', goto: 'builds', name: 'PoB builds', note: 'New: import poe.ninja, maxroll and pob.codes build links; your list follows PoB\'s own builds folder' },
  { id: 'atlas-results-from-runs', since: '1.330.22', wmType: 'woke-atlas-strategies', goto: 'strategies', name: 'Atlas strategies', note: 'New: each strategy shows what your strategy runs of the same name earn per hour and per map' },
  { id: 'essence-tip-slots', since: '1.330.21', wmType: 'price-check', name: 'Price check', topic: 'Tooltips', note: 'New: an essence\'s tooltip lists the mod it forces on each slot' },
  { id: 'price-check-mod-tiers', since: '1.330.21', wmType: 'price-check', name: 'Price check', topic: 'Tooltips', note: 'New: hover a mod for its tiers, the item level each needs, and the bench craft for it' },
  { id: 'search-keys-list', since: '1.330.21', wmType: 'woke-search', name: 'Search', note: 'New: type "keys" for every hotkey you have set and every mouse trick, in one list' },
  { id: 'valdo-map-skips', since: '1.330.20', wmType: 'price-check', name: 'Price check', topic: 'Maps', note: 'New: on a Valdo map, set a mod Not and listings with it are hidden; remembered per profile' },
  { id: 'search-recent-queries', since: '1.330.20', wmType: 'woke-search', name: 'Search', note: 'New: your last 3 searches wait under Recent, even ones you only looked at. Enter or a click puts one back' },
  { id: 'price-check-related-upgrades', since: '1.330.20', wmType: 'price-check', name: 'Price check', topic: 'Related', note: 'New: beside a unique, its upgrade, where it drops and the cards that give it, with prices' },
  { id: 'price-check-unique-recipe', since: '1.330.20', wmType: 'price-check', name: 'Price check', topic: 'Related', note: 'New: a recipe part (Lost Unity rings) lists the other parts and what they make, with prices' },
  { id: 'price-check-ninja-trust', since: '1.330.19', wmType: 'price-check', name: 'Price check', topic: 'Prices & search', note: 'New: the instant card says when poe.ninja\'s price looks fake, with the item\'s usual price' },
  { id: 'listed-still-cheapest', since: '1.330.19', wmType: 'woke-net-worth', name: 'Net worth', goto: 'listed', note: 'New: Check on a Listed row says if anyone sells it cheaper (one trade search)' },
  { id: 'div-card-map-chance', since: '1.330.19', wmType: 'woke-search', name: 'Search', note: 'New: type a map to see how likely each of its cards is, and what one is worth on average' },
  { id: 'map-mods-t17-planner', since: '1.330.18', wmType: 'woke-map-mods', name: 'Map mods', goto: 'planner', note: 'New: a Planner tab for T17 maps, and what each mod adds to a map' },
  { id: 'atlas-planner-links', since: '1.330.18', wmType: 'woke-atlas-strategies', goto: 'strategies', name: 'Atlas strategies', note: 'New: imports poeatlasplanner.com links' },
  { id: 'net-worth-listed', since: '1.330.18', wmType: 'woke-net-worth', name: 'Net worth', goto: 'listed', note: 'New: a Listed tab: what you have up at Faustus, unsold, and for how long' }
]

// New lines go in their own file, news/<branch>.ts (export default [ ...lines ]),
// so two pull requests never edit the same lines of this file and merging one
// doesn't put the other in conflict. They come first, newest release first.
// news-files.ts gathers them (import.meta.glob, so the app's main.ts and the
// unit tests' setup import it; it stays out of this file, which node-side e2e
// code imports too, and testing/e2e/news-all.ts reads the folder there).
export function newsFromFiles (mods: Record<string, { default: NewsItem[] }>): NewsItem[] {
  const ver = (s: string) => s.split('.').map(n => n.padStart(6, '0')).join('.')
  return Object.keys(mods).sort()
    .flatMap(k => mods[k].default)
    .map((n, i) => ({ n, i }))
    .sort((a, b) => ver(b.n.since).localeCompare(ver(a.n.since)) || a.i - b.i)
    .map(x => x.n)
}

// A line shows for the release it ships in and the next one, then expires.
// A new league (major.LEAGUE.patch) restarts the count, so the league's first
// release still shows the old league's last lines and its .1 drops them. A
// version that isn't a release (the fake app's 0.0.0-test) expires nothing.
export const NEWS_RELEASES = 2
export function newsExpired (since: string, version: string): boolean {
  const v = version.match(/^(\d+)\.(\d+)\.(\d+)$/)?.slice(1).map(Number)
  const s = since.match(/^(\d+)\.(\d+)\.(\d+)$/)?.slice(1).map(Number)
  if (!v || !s || v[0] === 0) return false
  if (v[0] !== s[0] || v[1] !== s[1]) return v[0] > s[0] || (v[0] === s[0] && v[1] > s[1]) ? v[2] >= NEWS_RELEASES - 1 : false
  return v[2] >= s[2] + NEWS_RELEASES
}

// This start's game (game.ts loadGame sets it), kept here so this file
// loads outside the app too.
let newsGame: Game = 'poe1'
export function setNewsGame (game: Game) { newsGame = game }
export const newsInGame = (n: NewsItem, game: Game = newsGame) => (n.games ?? ['poe1']).includes(game)

// The lines still showing on the running version (MainProcess.version;
// passed in, so this file loads outside the app too), in this start's game.
export function liveNews (version: string): NewsItem[] {
  return NEWS.filter(n => !newsExpired(n.since, version) && newsInGame(n))
}

export function newsFor (wmType: string, seen: readonly string[] | undefined, version: string): NewsItem | null {
  return liveNews(version).find(n => n.wmType === wmType && !seen?.includes(n.id)) ?? null
}

// Seen ones are kept only while their line is here.
export function markNewsSeen (woke: WokeModulesConfig, ids: string[]): void {
  const keep = new Set([...(woke.seenNews ?? []), ...ids])
  woke.seenNews = NEWS.map(n => n.id).filter(id => keep.has(id))
}

export function markAllNewsSeen (woke: WokeModulesConfig): void {
  markNewsSeen(woke, NEWS.map(n => n.id))
}

// What's new is off: switched off in Settings, or its dock icon dismissed for
// good ("Always", or its Show switch in Settings › Icon row). A player who hid
// the icon meant "stop telling me": no NEW seals or rail count after the next
// update either (they used to come back with every update).
export function newsIsOff (woke: WokeModulesConfig | undefined): boolean {
  return !!(woke?.newsOff || woke?.dock?.hidden?.includes('whats-new'))
}

// What counts as seen. Before setup's first Finish (or with it closed
// unfinished) it's all of it: a new player has nothing "new". The same with
// What's new switched off, for players who update every day or two.
export function seenNewsIds (woke: WokeModulesConfig | undefined): readonly string[] {
  return woke?.setupDone && !newsIsOff(woke) ? (woke.seenNews ?? []) : NEWS.map(n => n.id)
}

// Lines not seen yet. Like the All tools count, a switched-off tool's line
// counts too: the launcher lists it, and turning it on is one click.
export function unseenNews (woke: WokeModulesConfig | undefined, version: string): NewsItem[] {
  const seen = seenNewsIds(woke)
  return liveNews(version).filter(n => !seen.includes(n.id))
}
