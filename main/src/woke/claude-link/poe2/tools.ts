// The Claude link in PoE 2 (WOKEPOET-729, brief 22): the tools that have
// PoE 2 data behind them, with PoE 2's wording. Loaded with import() only
// when the app starts for PoE 2; PoE 1's list (../tools.ts) is untouched.
//
// A tool joins PoE 2 by adding its name to POE2_TOOLS, once it reads that
// tool's PoE 2 records. Left out for now, and why:
//   stash, net_worth  PoE 1's read your stash tabs; PoE 2's Net worth is your
//     trade site sales and an experimental public-tab sync, in their own files
//     (net-worth/poe2-stash-sync, trade-history), which no tool reads yet
//   pob_builds, pob_build, current_character  read PoE 1's passive tree; PoE 2's
//     PoB builds and Character tab keep their own
//   atlas_strategies  no atlas strategies in PoE 2
//   suggest_filter_change  edits PoE 1's filter rules; PoE 2's loot filter
//     editor has its own
import { listSettings, settingAllowed } from '../../../../../ipc/claude-link'
import { outcome } from '../suggestions'
import { has, iso, num, priceLog, round, shortCheck, str, type AppConfigLike, type LinkDeps, type PriceLogEntryLike } from '../tools'
import type { ToolDef } from '../rpc'

export const POE2_TOOLS = [
  'status',
  'last_item',
  'price_checks',
  'prices',
  'trade_search',
  'suggest_trade_search',
  'saved_searches',
  'settings',
  'suggest_setting',
  'suggestions'
] as const

export const POE2_INSTRUCTIONS = [
  'Woke PoE Trade is running for Path of Exile 2. These tools read its records on this PC: the last item copied in game, the price checks made in this league, the poe.ninja prices it saved, the PoE 2 trade searches saved in it and its settings.',
  'The app also has PoE 2 sales, a public stash tab sync, Path of Building builds and a loot filter editor, but these tools can\'t read them yet: ask the player to look in the app for those. There are no atlas strategies in PoE 2.',
  'Prices are in chaos orbs unless a field says otherwise. In PoE 2 players price in Exalted Orbs: prices also gives each one in exalts.',
  'You cannot whisper or buy. trade_search shows what is listed on the PoE 2 trade site (prices only, rate limited, use it sparingly); suggest_trade_search hands the player a search to open.',
  'suggest_* tools only add a row to the app\'s Suggestions card. Nothing changes until the player presses Apply. Keep titles short and say why in one line.',
  'Read settings before suggest_setting: only the keys it lists can be suggested, with a value of the same type.'
].join(' ')

const TRADE_BODY = 'the PoE 2 trade site\'s search body: { "query": { "status": { "option": "online" }, "name": ..., "type": ..., "stats": [...], "filters": {...} }, "sort": { "price": "asc" } }, with PoE 2\'s stat ids.'

// PoE 2 keeps its own league pick (renderer Leagues.ts): config.woke.poe2.
function poe2League (cfg: AppConfigLike | null): string | undefined {
  const woke = cfg?.woke as { poe2?: { leagueId?: unknown } } | undefined
  const id = woke?.poe2?.leagueId
  return typeof id === 'string' && id ? id : undefined
}

async function leagueOf (deps: LinkDeps, given: unknown): Promise<string> {
  const g = str(given).trim()
  if (g) return g
  const league = poe2League(await deps.config())
  if (!league) throw new Error("No PoE 2 league is picked in the app's settings. Pass league.")
  return league
}

// One price log for both games: PoE 2's checks carry game 'poe2' (both games
// have a Standard league). Older PoE 2 checks, from before the mark, are left out.
async function leagueChecks (deps: LinkDeps, league: string): Promise<PriceLogEntryLike[]> {
  return (await priceLog(deps)).filter(e => e.game === 'poe2' && e.league === league)
}

// Woke windows that run in PoE 2 (modules.ts games), whose settings Claude may
// suggest; the overlay's own windows (no woke- prefix) and app.* run in both.
// A tool ported to PoE 2 adds its window type here.
export const POE2_WIDGETS = new Set(['woke-regex-library', 'woke-trade-searches', 'woke-market-tracker'])

export function poe2Settings (cfg: AppConfigLike | null): ReturnType<typeof listSettings> {
  const all = listSettings(cfg ?? {})
  return Object.fromEntries(Object.entries(all).filter(([k]) => {
    const type = k.slice(0, k.indexOf('.'))
    return !type.startsWith('woke-') || POE2_WIDGETS.has(type)
  }))
}

const leagueArg = { type: 'string', description: 'Default: the app\'s league' }

// Each PoE 2 tool: PoE 1's, with these fields put over it.
function overrides (deps: LinkDeps): Record<string, Partial<ToolDef>> {
  return {
    status: {
      description: 'The game (Path of Exile 2), the app version, the league picked in its settings, when an item was last copied, and how many suggestions wait.',
      run: async () => {
        const cfg = await deps.config()
        const last = deps.lastItem()
        const open = (await deps.suggestions.list()).filter(s => s.status === 'new').length
        return { app: 'Woke PoE Trade', game: 'Path of Exile 2', version: deps.appVersion, league: poe2League(cfg) ?? null, lastItemAt: iso(last?.at), openSuggestions: open }
      }
    },
    last_item: {
      description: 'The last item copied in game (price check or item hotkey), as the game\'s item text, plus the newest price check in the app\'s league.',
      run: async () => {
        const last = deps.lastItem()
        const league = poe2League(await deps.config())
        const checks = league ? await leagueChecks(deps, league) : []
        const check = checks.length ? checks[checks.length - 1] : null
        return {
          item: last ? { copiedAt: iso(last.at), text: last.text } : null,
          lastPriceCheck: check ? shortCheck(check) : null,
          note: last ? undefined : 'No item copied since the app started.'
        }
      }
    },
    price_checks: {
      description: 'Price checks recorded on this PC in one league, newest first: the search label, fair, low and high price in chaos, and how many listings backed it.',
      inputSchema: {
        type: 'object',
        properties: {
          search: { type: 'string', description: 'Only checks whose label contains this' },
          limit: { type: 'number', description: 'Most to return, default 20, max 200' },
          league: leagueArg
        }
      },
      run: async (a) => {
        const league = await leagueOf(deps, a.league)
        const search = str(a.search)
        const list = (await leagueChecks(deps, league)).filter(e => !search || has(e.label, search)).reverse().slice(0, num(a.limit, 20, 1, 200))
        return { league, count: list.length, checks: list.map(shortCheck) }
      }
    },
    // PoE 2's saved searches are their own list on the Trade searches window
    // (renderer trade-searches/game-list.ts): `poe2.entries`, never PoE 1's.
    saved_searches: {
      description: 'Trade searches saved in the app for PoE 2, with folder, tags, notes and PoE 2 trade site link.',
      run: async (a) => {
        const search = str(a.search)
        const cfg = await deps.config()
        const entries = (cfg?.widgets ?? [])
          .filter(w => w && w.wmType === 'woke-trade-searches')
          .flatMap(w => {
            const list = (w as { poe2?: { entries?: unknown } }).poe2?.entries
            return Array.isArray(list) ? list as Array<Record<string, unknown>> : []
          })
        const rows = entries
          .map(e => ({ name: str(e.name), folder: str(e.category) || 'Uncategorized', tags: Array.isArray(e.tags) ? e.tags : [], notes: str(e.notes) || undefined, url: str(e.url), pinned: e.pinned === true || undefined, opened: typeof e.openCount === 'number' ? e.openCount : undefined, lastOpened: iso(e.lastOpened as number) ?? undefined }))
          .filter(e => !search || has(`${e.name} ${e.folder} ${e.tags.join(' ')} ${e.notes ?? ''}`, search))
        return { count: rows.length, searches: rows }
      }
    },
    trade_search: {
      description: `Runs a search on the PoE 2 trade site through the app's rate limiter and returns the cheapest listings' prices (no seller names). Refused when the limit is close or the last search was under 10 s ago, so it never slows the player's own price checks; wait and try again. query is the same body as suggest_trade_search.`
    },
    settings: {
      description: 'App settings you may suggest changing, as key: current value. Keys are "<window type>.<field>" or "app.<field>". Only settings of what runs in PoE 2.',
      run: async (a) => {
        const search = str(a.search)
        return Object.fromEntries(Object.entries(poe2Settings(await deps.config())).filter(([k]) => !search || has(k, search)))
      }
    },
    suggest_setting: {
      run: async (a) => {
        const all = poe2Settings(await deps.config())
        return outcome(await deps.suggestions.add('setting', a, (key, value) => {
          if (!(key in all)) return `Unknown or locked setting: ${key}. Call settings for the list.`
          if (!settingAllowed(key, all[key], value)) return `${key} takes a ${typeof all[key]} (now ${JSON.stringify(all[key])}).`
          return null
        }))
      }
    },
    suggest_trade_search: {
      description: `Adds a trade search to the app's Suggestions card. Apply opens it on the PoE 2 trade site. query is ${TRADE_BODY}`,
      inputSchema: {
        type: 'object',
        properties: {
          title: { type: 'string', description: 'Short, e.g. "Expert Hunter\'s Bow, +3 projectile skills"' },
          why: { type: 'string', description: 'One line on why' },
          query: { type: 'object', description: 'Trade site search body with "query" and optional "sort"' },
          league: leagueArg
        },
        required: ['title', 'query']
      }
    }
  }
}

// prices in PoE 2: PoE 1's, in PoE 2's league (the market history is PoE 2's
// own folder), with each price in Exalted Orbs too.
function poe2Prices (base: ToolDef, deps: LinkDeps): Partial<ToolDef> {
  return {
    description: 'poe.ninja prices the app saved for PoE 2: the latest price of items whose name matches (chaos, exalts and divines), the exalt and divine rates, and daily history of the best match.',
    run: async (a) => {
      const league = await leagueOf(deps, a.league)
      const out = await base.run({ ...a, league }) as { matches?: Array<{ name: string, chaos: number | null }> } & Record<string, unknown>
      const snaps = await deps.op('market-latest', { league, count: 1 }) as Array<{ items: Array<{ type: string, name: string, variant: string, chaos: number }> }> | null
      const exalt = snaps?.[snaps.length - 1]?.items.find(i => i.type === 'Currency' && i.name === 'Exalted Orb' && !i.variant)?.chaos
      if (!exalt || !(exalt > 0) || !out.matches) return out
      return {
        ...out,
        exaltInChaos: round(exalt),
        matches: out.matches.map(m => ({ ...m, exalts: m.chaos != null ? round(m.chaos / exalt) : null }))
      }
    }
  }
}

// PoE 2's list, in POE2_TOOLS's order, from PoE 1's.
export function poe2Tools (poe1: ToolDef[], deps: LinkDeps): ToolDef[] {
  const byName = new Map(poe1.map(t => [t.name, t]))
  const over = overrides(deps)
  const prices = byName.get('prices')
  if (prices) over.prices = poe2Prices(prices, deps)
  return POE2_TOOLS.map(name => {
    const base = byName.get(name)
    if (!base) throw new Error(`Claude link: no tool ${name}`)
    return { ...base, ...over[name] }
  })
}
