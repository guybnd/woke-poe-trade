// Whispers and log lines as today's reader takes them, and random sessions:
// lines, clicks and dropped lines, with the whole book after each. Times are
// coarse on purpose, so that offers tie.
import fs from 'fs'
import path from 'path'
import { gzipSync } from 'zlib'
import { CURRENCY_TAGS, artNames, offerLabel, parseOffer, parsePrice, parseTradeLine, priceLabel, useTradeReader } from '@/web/woke/trade/whispers'
import { POE2_CURRENCY_TAGS, POE2_TRADE_READER, parsePoe2Offer } from '@/web/woke/trade/poe2/trade-lines'
import * as B from '@/web/woke/trade/book'
import type { Offer, SentLine } from '@/web/woke/trade/book'
import { DEFAULT_REPLIES, REPLY_LABELS, STEP_LABELS, replyText } from '@/web/woke/trade/widget'
import { bulkDelta, deltaTone, priceChaos } from '@/web/woke/trade/value'
import { tradeTotals } from '@/web/woke/trade/log-store'

let seed = 7
const rnd = () => {
  seed = (seed + 0x6D2B79F5) | 0
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed)
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296
}
const one = <T>(list: readonly T[]): T => list[Math.floor(rnd() * list.length)]
const copy = <T>(v: T): T => JSON.parse(JSON.stringify(v))

const PRE = '2026/11/04 21:40:11 400705000 cff94598 [INFO Client 21088] '
const ITEMS = {
  poe1: ['Headhunter Leather Belt', 'A Note in the Wind', "Doedre's Damning, Paua Ring", 'level 21 20% Vaal Grace', 'Tabula Rasa Simple Robe', 'The Doctor', 'Maelström Staff'],
  poe2: ['Tabula Rasa Garment', 'Bristleboar Leather Vest', 'Soul Mantle Sacrificial Mantle', 'level 19 0% Spark', 'Waystone (Tier 15)', 'A Note in the Wind']
}
const TAB = ['(stash tab "Sale"; position: left 3, top 5)', '(stash tab "~price 1 "x" (y)"; position: left 12, top 12)', '(stash tab ""; position: left 1, top 1)']
const PEOPLE = ['Kaltenhalt', 'xXLeagueStartXx', 'Ozzy_Seller', 'Ünï_Côde']

it('writes the trades goldens', () => {
  const out: unknown[] = []
  for (const game of ['poe1', 'poe2'] as const) {
    const poe2 = game === 'poe2'
    useTradeReader(poe2 ? POE2_TRADE_READER : null)
    const offerOf = poe2 ? parsePoe2Offer : parseOffer
    const tags = poe2 ? { ...CURRENCY_TAGS, ...POE2_CURRENCY_TAGS } : { ...CURRENCY_TAGS, ...POE2_CURRENCY_TAGS }
    const words = [...Object.keys(tags), ...Object.values(tags), 'Orb of Nothing', 'mirror', 'DIVINE', 'Chaos  Orb']
    const own = { ...DEFAULT_REPLIES, busy: ' ', sold: '{item}{item} $& {who}', thanks: '' }

    // Every currency by its tag and its name.
    const bodies: string[] = []
    for (const w of words) bodies.push(`Hi, I would like to buy your Ring listed for ${one(['1', '1.5', '1,5', '0.123', '1234.567', '10'])} ${w} in Standard ${TAB[0]}`)
    for (const item of ITEMS[game]) for (const tab of [...TAB.map(t => ' ' + t), '', '.', ' (stash tab "x")']) {
      for (const cost of ['', ' listed for 5 chaos', ' listed for exalted', ' listed for 1.25 divine']) {
        for (const league of ['', ' in Settlers', ' in Runes of Aldur', ' in Hardcore SSF (PL123)']) for (const note of ['', ' 4c? in cash']) bodies.push(`Hi, I would like to buy your ${item}${cost}${league}${tab}${note}`)
      }
    }
    for (const what of ['10 Divine Orb', 'Divine Orb', '1.5 Exalted Orb', '300 Chaos Orb', '0 Chaos Orb', '1 Divine Orb']) for (const paid of ['1450 Chaos Orb', '1 mirror', 'Chaos Orb', '2,5 Divine Orb']) {
      for (const end of ['', '.', '. thanks', '.  4 only.', ' ']) bodies.push(`Hi, I'd like to buy your ${what} for my ${paid} in Settlers${end}`)
    }
    bodies.push('you on?', 'Hi, I would like to buy your', 'hi, I would like to buy your Ring', '')
    const px = { price: (n: string) => n === 'Divine Orb' ? 160 : n === 'Exalted Orb' ? 12.5 : n === 'Orb of Nothing' ? 0 : null }
    for (const body of bodies) {
      const o = offerOf(body)
      const full = o && { ...o, who: 'Buyer', body, dir: one(['sell', 'buy']) } as unknown as Offer
      out.push({ kind: 'body', game, body, asked: o, ...full && {
        dir: full.dir, label: offerLabel(full), price: priceLabel(full.price), names: artNames(full.item), chaos: priceChaos(full.price, px), delta: bulkDelta(full, px),
        good: bulkDelta(full, px) == null ? null : deltaTone(full.dir, bulkDelta(full, px)!) === 'w-up',
        said: [...B.stepsOf(full), 'busy', 'sold', 'still', 'again'].map(s => [s, replyText(DEFAULT_REPLIES, full, s as any), replyText(own, full, s as any)])
      } })
    }
    for (const t of ['5 chaos', ' 5 chaos ', '5', 'chaos', '1.2.3 chaos', '-5 chaos', '5\u00a0divine', '1e3 chaos']) out.push({ kind: 'price', game, text: t, price: parsePrice(t) })

    const lines = [
      ': Kaltenhalt has joined the area.', ': Kaltenhalt has left the area.', ': Two Words has joined the area.', ': Trade accepted.', ': Trade cancelled.', ': Trade accepted. ', ': That character is not online.',
      ': AFK mode is now ON. Autoreply "brb"', ': AFK mode is now OFF.', ': DND mode is now ON. Autoreply "x"', ": You have entered Lioneye's Watch.", ': Buyer is not online.', 'Generating level 79 area "HideoutFelled" with seed 1',
      '#Faker: : Buyer has joined the area.', '#Faker: Trade accepted.', '%Party: : Trade accepted.', '$Trade: @From X: Hi', '&<GLD> Pal: : AFK mode is now ON', '[SCENE] Set Source [The Grelwood]', '',
      '@From <GLD> Buyer: Hi, I would like to buy your Ring listed for 5 chaos in Standard ' + TAB[0], '@To Buyer: hello: there', '@From Friend: you on?', '@From Friend: ', '@From : x', '@From <a> <b> C: y', '@From A] B: c', '@Buyer x', '@To Ünï: Hi'
    ]
    for (const l of lines) for (const full of [PRE + l, PRE.replace('INFO', 'DEBUG') + l, PRE + l + '\r', l]) out.push({ kind: 'line', game, line: full, event: parseTradeLine(full, 5) })

    for (let n = 0; n < 1000; n++) {
      // Half of them mostly trade, quickly.
      const busy = n % 2 === 1
      const book = B.newBook()
      const ids = new Map<string, string>()
      const seen: Offer[] = []
      let sent: SentLine[] = []
      let at = Date.UTC(2026, 10, 4, 21, 40)
      const items = ITEMS[game].slice(0, 1 + Math.floor(rnd() * 3))
      const people = PEOPLE.slice(0, 1 + Math.floor(rnd() * PEOPLE.length))
      const steps: unknown[] = []
      const id = (o: Offer | null | undefined) => o ? ids.get(o.id) : null
      const snap = () => ({ offers: copy(book.offers).map(o => ({ ...o, id: ids.get(o.id), states: B.stepsOf(o).map(s => B.stepState(o, s)), next: B.nextStep(o), keep: B.belongsInHistory(o) })), queue: B.queue(book).map(id), front: id(B.front(book)), target: book.lastTarget, afk: book.afk })
      for (let k = 0; k < 30; k++) {
        at += one(busy ? [0, 0, 0, 1000, 1000, 2000] : [0, 0, 1000, 1000, 2000, 5000, 20_000, 100_000, 400_000, ...rnd() < 0.05 ? [1_900_000] : []])
        const o = book.offers.length ? one(book.offers) : null
        const what = one(busy ? ['line', 'line', 'line', 'line', 'send', 'send', 'send', 'lost', 'lost', 'skip'] : ['line', 'line', 'line', 'line', 'send', 'send', 'send', 'send', 'lost', 'lost', 'skip', 'dismiss', 'reopen', 'traded', 'prune'])
        let op: Record<string, unknown>
        if (what === 'line') {
          const who = one(people)
          const line = PRE + one(busy && rnd() < 0.6 ? [`: ${who} has joined the area.`, `: ${who} has left the area.`, ': Trade accepted.'] : [
            `@From ${who}: Hi, I would like to buy your ${one(items)} listed for ${one(['5 chaos', '2 divine'])} in Settlers ${one(TAB)}`, `@From ${who}: Hi, I would like to buy your ${one(items)} listed for 5 chaos in Settlers ${TAB[0]}`,
            `@To ${who}: Hi, I would like to buy your ${one(items)} listed for 5 chaos in Settlers ${TAB[0]}`,
            `@From ${who}: ${one(['4c?', 'hello', 'still there'])}`, `@To ${who}: Thanks`, `: ${who} has joined the area.`, `: ${who} has joined the area.`, `: ${who} has left the area.`, ': Trade accepted.', ': Trade accepted.', ': Trade cancelled.',
            ': That character is not online.', `: ${who} is not online.`, ': You have entered Celestial Hideout.', 'Generating level 68 area "HideoutCelestial" with seed 1', `: AFK mode is now ${one(['ON', 'OFF'])}.`
          ])
          const ev = parseTradeLine(line, at)
          const did = ev ? B.applyEvent(book, { ...ev, at }) : {}
          if (did.added) { ids.set(did.added.id, `o${ids.size}`); seen.push(did.added) }
          op = { line, added: id(did.added), finished: id(did.finished), record: did.finished ? B.recordFor(did.finished, at, 1.5, null) : null }
        } else if (what === 'send' && o) {
          const say = one(busy && o.dir === 'sell' ? ['trade', 'trade', 'kick', 'sold', 'invite', 'thanks'] : [...B.stepsOf(o), ...B.stepsOf(o), 'busy', 'sold', 'still', 'again']) as any
          if (sent.length && (sent[0].o !== o || at - sent[0].at > 5000)) sent = []
          sent.push(B.sentLine(book, o, say, at))
          op = { send: id(o), say, first: sent.length === 1 }
        } else if (what === 'lost' && sent.length && at - sent[0].at <= 5000) {
          B.takeBack(book, sent)
          sent = sent.slice(1)
          op = { lost: true }
        } else if (what === 'skip' && o && B.isOpen(o)) { B.skip(o, at); op = { skip: id(o) } }
        else if (what === 'dismiss' && o) { B.dismiss(o, at); op = { dismiss: id(o) } }
        else if (what === 'traded' && o) { op = { traded: id(o), log: B.markTraded(o, at) != null, record: B.recordFor(o, at, null, 160, true) } }
        else if (what === 'reopen' && seen.length) {
          const old = one(seen)
          if (sent[0]?.o === old && !book.offers.includes(old)) sent = []
          const saved = copy({ ...old, id: id(old) })
          op = { reopen: saved, now: id(B.reopen(book, old, at)) }
        } else op = { prune: B.prune(book, at) }
        steps.push({ at, ...op, after: snap() })
      }
      out.push({ kind: 'session', game, steps })
    }
    const trades = Array.from({ length: 40 }, (_, i) => ({ id: `${i}`, dir: one(['sell', 'buy']), who: 'x', item: 'A', qty: 1, price: null, chaos: one([null, 0, 1.5, 100, 0.1]), divine: 160, league: 'L', at: i })) as B.TradeRecord[]
    out.push({ kind: 'totals', game, trades, totals: tradeTotals(trades) })
  }
  useTradeReader(null)
  out.push({ kind: 'words', game: 'poe1', replies: Object.entries(REPLY_LABELS).map(([k, l]) => [k, l, (DEFAULT_REPLIES as any)[k]]), steps: STEP_LABELS })
  fs.writeFileSync(path.join(__dirname, 'trades.ndjson.gz'), gzipSync(out.map(l => JSON.stringify(l)).join('\n'), { level: 9 }))
  console.log(out.length, 'lines')
})
