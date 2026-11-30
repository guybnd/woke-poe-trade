// Trades in PoE 2 (WOKEPOET-729): the Client.txt lines the trade assistant
// reads, as PoE 2 writes them. Loaded only when the overlay runs for PoE 2
// (web/woke/game.ts swaps it in with useTradeReader); PoE 1 keeps whispers.ts.
//
// What differs from PoE 1 (checked against live trade2 listings, 2026-12-01):
// - Item whispers from trade2's whisper button use PoE 1's text word for word:
//   "Hi, I would like to buy your <item> listed for <n> <tag> in <league>
//   (stash tab "<tab>"; position: left <x>, top <y>)".
// - Bulk (exchange) whispers drop the full stop at the end:
//   "Hi, I'd like to buy your 49 Exalted Orb for my 1 Chaos Orb in Runes of Aldur".
// - Prices use trade2's own currency tags (greater-exalted-orb, artificers...).
// - No "You have entered <zone>." line: a new area ("Generating level ...")
//   is what tells us the players from before aren't with you now.
// The rest (whispers, joined / left, trade accepted / cancelled, AFK) reads as
// in PoE 1; see poe2/client-log.md for which of those a live log has shown.
import { lineTime } from '../../campaign/log-tail'
import { parsePoe2Line } from '../../poe2/client-log'
import { localizedWhisper, parseOffer, parsePrice } from '../whispers'
import type { TradeEvent, TradeOffer, TradePrice, TradeReader } from '../whispers'

// trade2's currency tags (api/trade2/data/static, "Currency", 2026-12-01).
export const POE2_CURRENCY_TAGS: Record<string, string> = {
  'wisdom': 'Scroll of Wisdom',
  'transmute': 'Orb of Transmutation',
  'greater-orb-of-transmutation': 'Greater Orb of Transmutation',
  'perfect-orb-of-transmutation': 'Perfect Orb of Transmutation',
  'aug': 'Orb of Augmentation',
  'greater-orb-of-augmentation': 'Greater Orb of Augmentation',
  'perfect-orb-of-augmentation': 'Perfect Orb of Augmentation',
  'chance': 'Orb of Chance',
  'alch': 'Orb of Alchemy',
  'chaos': 'Chaos Orb',
  'greater-chaos-orb': 'Greater Chaos Orb',
  'perfect-chaos-orb': 'Perfect Chaos Orb',
  'vaal': 'Vaal Orb',
  'regal': 'Regal Orb',
  'greater-regal-orb': 'Greater Regal Orb',
  'perfect-regal-orb': 'Perfect Regal Orb',
  'exalted': 'Exalted Orb',
  'greater-exalted-orb': 'Greater Exalted Orb',
  'perfect-exalted-orb': 'Perfect Exalted Orb',
  'divine': 'Divine Orb',
  'annul': 'Orb of Annulment',
  'artificers': "Artificer's Orb",
  'fracturing-orb': 'Fracturing Orb',
  'mirror': 'Mirror of Kalandra',
  'hinekoras-lock': "Hinekora's Lock",
  'cryptic-key': 'Cryptic Key',
  'lesser-jewellers-orb': "Lesser Jeweller's Orb",
  'greater-jewellers-orb': "Greater Jeweller's Orb",
  'perfect-jewellers-orb': "Perfect Jeweller's Orb",
  'scrap': "Armourer's Scrap",
  'whetstone': "Blacksmith's Whetstone",
  'etcher': "Arcanist's Etcher",
  'bauble': "Glassblower's Bauble",
  'gcp': "Gemcutter's Prism",
  'transmutation-shard': 'Transmutation Shard',
  'chance-shard': 'Chance Shard',
  'regal-shard': 'Regal Shard',
  'artificers-shard': "Artificer's Shard"
}

// A tag PoE 1's list doesn't know comes back as written: name it from trade2's.
function poe2Price (p: TradePrice | null): TradePrice | null {
  if (!p) return null
  return { amount: p.amount, currency: POE2_CURRENCY_TAGS[p.currency.toLowerCase()] ?? p.currency }
}

// No full stop after the league, so the league runs to the end of the line.
const BULK_RE = /^Hi, I'd like to buy your (?<item>.+?) for my (?<price>.+?) in (?<league>.+?)\.?$/

function splitQty (text: string): { qty: number, item: string } {
  const m = /^(\d+(?:[.,]\d+)?)\s+(.+)$/.exec(text.trim())
  if (!m) return { qty: 1, item: text.trim() }
  return { qty: Number(m[1].replace(',', '.')), item: m[2] }
}

export function parsePoe2Offer (body: string): TradeOffer | null {
  // PoE 1's forms first: item whispers, and a bulk one with its full stop
  // (and a note after it).
  const offer = parseOffer(body)
  if (offer) return { ...offer, price: poe2Price(offer.price) }
  const m = BULK_RE.exec(body)
  if (!m?.groups) return null
  const g = m.groups
  const { qty, item } = splitQty(g.item)
  return { item, qty, price: poe2Price(parsePrice(g.price)), league: g.league, tab: null, note: '', bulk: true }
}

const OFFLINE_RE = /^: (\S+) is not online\.$/

export function parsePoe2TradeLine (line: string, fallbackAt: number, language: string): TradeEvent | null {
  const ev = parsePoe2Line(line)
  const at = lineTime(line) ?? fallbackAt
  if (!ev) {
    const cut = line.indexOf('] ')
    if (cut < 0) return null
    const text = line.slice(cut + 2).trimEnd()
    // PoE 2 names who isn't online (Guy's Client.txt); PoE 1's wording just in case.
    const off = OFFLINE_RE.exec(text)
    if (off) return { kind: 'offline', at, who: off[1] }
    if (text === ': That character is not online.') return { kind: 'offline', at }
    // Whispers in another client language: APT's chat parser.
    if (text.startsWith('@') && language !== 'en') {
      const loc = localizedWhisper(line, at, language)
      if (loc && (loc.kind === 'whisper-in' || loc.kind === 'whisper-out') && loc.offer) {
        loc.offer = { ...loc.offer, price: poe2Price(loc.offer.price) }
      }
      return loc
    }
    return null
  }
  switch (ev.kind) {
    case 'whisper':
      return { kind: ev.to ? 'whisper-out' : 'whisper-in', at, who: ev.charName, body: ev.body, offer: parsePoe2Offer(ev.body) }
    case 'party':
      return { kind: ev.joined ? 'joined' : 'left', at, who: ev.charName }
    // A new instance: the players in the last one aren't with you now.
    case 'area':
      return { kind: 'entered', at }
    case 'trade':
      return { kind: ev.accepted ? 'trade-accepted' : 'trade-cancelled', at }
    // AFK only, as in PoE 1.
    case 'afk':
      return ev.mode === 'afk' ? { kind: 'afk', at, on: ev.on } : null
    default:
      return null
  }
}

// Price units: div and c as in PoE 1, ex for the Exalted Orb PoE 2 trades in
// (pick A), the trade site's tag when it's short, else the full name.
export function poe2Unit (currency: string): string {
  if (currency === 'Divine Orb') return 'div'
  if (currency === 'Chaos Orb') return 'c'
  if (currency === 'Exalted Orb') return 'ex'
  const tag = Object.entries(POE2_CURRENCY_TAGS).find(([, name]) => name === currency)?.[0]
  return tag && !tag.includes('-') ? tag : currency
}

export const POE2_TRADE_READER: TradeReader = { parse: parsePoe2TradeLine, unit: poe2Unit }
