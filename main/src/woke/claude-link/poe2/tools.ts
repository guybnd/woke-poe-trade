// The Claude link in PoE 2 (WOKEPOET-729, brief 22): the tools that have
// PoE 2 data behind them, with PoE 2's wording. Loaded with import() only
// when the app starts for PoE 2; PoE 1's list (../tools.ts) is untouched.
//
// A tool joins PoE 2 by adding its name to POE2_TOOLS, once the app keeps
// that tool's records for PoE 2. Left out for now, and why:
//   prices          the Prices tools that save poe.ninja history are PoE 1 only
//   stash, net_worth  PoE 2 has no stash reader
//   saved_searches  Trade searches is PoE 1 only (its links are PoE 1's site)
//   pob_builds, pob_build, current_character  PoE 1's passive tree and PoB
//   atlas_strategies  no atlas strategies in PoE 2
//   suggest_filter_change  the loot filter editor is PoE 1 only
import { has, iso, leagueOf, num, priceLog, shortCheck, str, type LinkDeps, type PriceLogEntryLike } from '../tools'
import type { ToolDef } from '../rpc'

export const POE2_TOOLS = [
  'status',
  'last_item',
  'price_checks',
  'trade_search',
  'suggest_trade_search',
  'settings',
  'suggest_setting',
  'suggestions'
] as const

export const POE2_INSTRUCTIONS = [
  'Woke PoE Trade is running for Path of Exile 2. These tools read its records on this PC: the last item copied in game and the price checks made in this league.',
  'There is no stash, net worth, poe.ninja history, Path of Building or atlas data for PoE 2 here yet.',
  'Prices are in chaos orbs unless a field says otherwise.',
  'You cannot whisper or buy. trade_search shows what is listed on the PoE 2 trade site (prices only, rate limited, use it sparingly); suggest_trade_search hands the player a search to open.',
  'suggest_* tools only add a row to the app\'s Suggestions card. Nothing changes until the player presses Apply. Keep titles short and say why in one line.',
  'Read settings before suggest_setting: only the keys it lists can be suggested, with a value of the same type.'
].join(' ')

const TRADE_BODY = 'the PoE 2 trade site\'s search body: { "query": { "status": { "option": "online" }, "name": ..., "type": ..., "stats": [...], "filters": {...} }, "sort": { "price": "asc" } }, with PoE 2\'s stat ids.'

// PoE 1's price log has no game in it, only the league: PoE 2's checks are
// the ones made in a PoE 2 league, so these read one league, the app's by default.
async function leagueChecks (deps: LinkDeps, league: string): Promise<PriceLogEntryLike[]> {
  return (await priceLog(deps)).filter(e => e.league === league)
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
        return { app: 'Woke PoE Trade', game: 'Path of Exile 2', version: deps.appVersion, league: cfg?.leagueId ?? null, lastItemAt: iso(last?.at), openSuggestions: open }
      }
    },
    last_item: {
      description: 'The last item copied in game (price check or item hotkey), as the game\'s item text, plus the newest price check in the app\'s league.',
      run: async () => {
        const last = deps.lastItem()
        const league = (await deps.config())?.leagueId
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
    trade_search: {
      description: `Runs a search on the PoE 2 trade site through the app's rate limiter and returns the cheapest listings' prices (no seller names). Refused when the limit is close or the last search was under 10 s ago, so it never slows the player's own price checks; wait and try again. query is the same body as suggest_trade_search.`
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

// PoE 2's list, in POE2_TOOLS's order, from PoE 1's.
export function poe2Tools (poe1: ToolDef[], deps: LinkDeps): ToolDef[] {
  const byName = new Map(poe1.map(t => [t.name, t]))
  const over = overrides(deps)
  return POE2_TOOLS.map(name => {
    const base = byName.get(name)
    if (!base) throw new Error(`Claude link: no tool ${name}`)
    return { ...base, ...over[name] }
  })
}
