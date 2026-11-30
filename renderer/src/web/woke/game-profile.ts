// What differs between the two games, in one place (renderer side).
// Mirrors GAMES in main/src/woke/game.ts: keep the folder and title in step.
// Kept free of imports so modules.ts, tests and any tool can read it.
// Code that differs by game asks gameProfile() instead of testing for 'poe2'.

export type Game = 'poe1' | 'poe2'
export type GameChoice = 'auto' | Game

export interface GameProfile {
  id: Game
  name: string
  // Install folder, and the folder under Documents\My Games.
  folder: string
  // The game window's exact title.
  title: string
  // The game's settings file under Documents\My Games\<folder> (main's
  // GAMES configFiles, newest name).
  configFile: string
  // The trade site: API paths sit under /api/<trade>, pages under /<trade>,
  // with the realm segment (PoE 2's is "poe2") before the league.
  trade: { origin: string, path: 'trade' | 'trade2', realm: string | null }
  // poe.ninja's economy pages for this game.
  ninja: string
  // A wiki page is wiki + page name (spaces as _).
  wiki: string
  // poedb's site, before the language segment ("us/").
  poedb: string
  // Client.txt hook: rewrites a line of this game's log into the shape PoE 1's
  // readers parse, or null to drop it. PoE 1: as is. PoE 2: as is too, until
  // a log reader is ported and finds a line that differs.
  logLine: (line: string) => string | null
  // Where a session's profit comes from (Session analytics, Session story):
  // Net worth's stash reads, or your trade site sales where the game has no
  // stash reader (PoE 2: analytics/poe2/sales-income.ts).
  income: 'stash' | 'sales'
}

const asIs = (line: string) => line

export const GAME_PROFILES: Record<Game, GameProfile> = {
  poe1: {
    id: 'poe1',
    name: 'Path of Exile',
    folder: 'Path of Exile',
    title: 'Path of Exile',
    configFile: 'production_Config.ini',
    trade: { origin: 'https://www.pathofexile.com', path: 'trade', realm: null },
    ninja: 'https://poe.ninja/poe1',
    wiki: 'https://www.poewiki.net/wiki/',
    poedb: 'https://poedb.tw/',
    logLine: asIs,
    income: 'stash'
  },
  poe2: {
    id: 'poe2',
    name: 'Path of Exile 2',
    folder: 'Path of Exile 2',
    title: 'Path of Exile 2',
    configFile: 'poe2_production_Config.ini',
    trade: { origin: 'https://www.pathofexile.com', path: 'trade2', realm: 'poe2' },
    ninja: 'https://poe.ninja/poe2',
    wiki: 'https://www.poe2wiki.net/wiki/',
    poedb: 'https://poe2db.tw/',
    logLine: asIs,
    income: 'sales'
  }
}

// The games a tool works in. A tool that doesn't say is PoE 1 only.
export function toolGames (def: { games?: readonly Game[] }): readonly Game[] {
  return def.games ?? ['poe1']
}

// Name of a per-game file or folder in the app's data folder: PoE 1 keeps
// the name it always had, PoE 2 gets its own beside it ("woke-market-poe2").
// main/src/woke/data-files.ts gameDataDir does the same on disk.
export function gameStoreName (name: string, game: Game): string {
  return game === 'poe1' ? name : `${name}-${game}`
}
