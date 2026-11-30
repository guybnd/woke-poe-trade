// poe.ninja's PoE 2 prices (WOKEPOET-732). PoE 2 has no dense overview like
// PoE 1's: each exchange category is its own reply, priced in Divine Orbs
// ({ core: { rates: { chaos } }, items: [{ id, name }], lines: [{ id,
// primaryValue, sparkline }] }). They're turned into the text PoE 1's reader
// already searches, priced in Chaos Orbs (PoE 2's chaos is a real orb), so
// every price lookup works unchanged.

// The exchange categories poe.ninja has for PoE 2 (2026-11-29). Omens are in
// Ritual; its 'Omen' category is empty.
export const POE2_EXCHANGE_TYPES = [
  'Currency', 'Fragments', 'Runes', 'Essences', 'SoulCores', 'Abyss', 'UncutGems',
  'Delirium', 'Breach', 'Ritual', 'Expedition', 'LineageSupportGems', 'Idols', 'Verisium'
]

interface ExchangeReply {
  core?: { rates?: Record<string, number>, primary?: string }
  items?: Array<{ id?: string, name?: string }>
  lines?: Array<{ id?: string, primaryValue?: number, sparkline?: { data?: Array<number | null> } }>
}

// One category's reply as PoE 1's dense block: {"type":"Runes","lines":[{"name":..,"chaos":..,"graph":[..]}]}.
// Rows without a name or a price are left out.
export function exchangeBlock (type: string, reply: ExchangeReply): string | null {
  const chaosPerDivine = reply.core?.rates?.chaos
  if (!chaosPerDivine || reply.core?.primary !== 'divine') return null
  const names = new Map((reply.items ?? []).map(i => [i.id, i.name]))
  const rows: string[] = []
  for (const line of reply.lines ?? []) {
    const name = names.get(line.id)
    if (!name || typeof line.primaryValue !== 'number' || !(line.primaryValue > 0)) continue
    const chaos = Number((line.primaryValue * chaosPerDivine).toPrecision(6))
    // No trend: poe.ninja's PoE 2 sparkline is a change against each row's own
    // trading currency, not against chaos, so it would read wrong here.
    rows.push(JSON.stringify({ name, chaos, graph: [] }))
  }
  // The Divine Orb is the unit; give it a row when the reply has none.
  if (type === 'Currency' && !rows.some(r => r.startsWith('{"name":"Divine Orb"'))) {
    rows.push(JSON.stringify({ name: 'Divine Orb', chaos: chaosPerDivine, graph: [] }))
  }
  if (!rows.length) return null
  return `{"type":"${type}","lines":[${rows.join(',')}]}`
}

export function exchangeUrl (league: string, type: string): string {
  return `poe.ninja/poe2/api/economy/exchange/current/overview?league=${encodeURIComponent(league)}&type=${type}`
}

// The last good reply of each category, by league, for a category that fails.
const lastGood = new Map<string, string>()

// Every category, side by side, as one blob. A category that fails keeps its
// last good prices for that league; none at all throws, so the last good
// prices stay.
export async function loadPoe2Overviews (league: string, get: (url: string) => Promise<Response>): Promise<string> {
  const blocks = await Promise.all(POE2_EXCHANGE_TYPES.map(async type => {
    const key = `${league}|${type}`
    try {
      const res = await get(exchangeUrl(league, type))
      const block = res.ok ? exchangeBlock(type, await res.json() as ExchangeReply) : null
      if (block) lastGood.set(key, block)
      return block ?? lastGood.get(key) ?? null
    } catch {
      return lastGood.get(key) ?? null
    }
  }))
  const kept = blocks.filter((b): b is string => b != null)
  if (!kept.length) throw new Error('No PoE 2 prices in the reply')
  return `{"overviews":[${kept.join(',')}]}`
}
