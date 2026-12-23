// poeprices.info: a guess at what a rare is worth, learned from past listings.
import type { ParsedItem } from '@/parser'
import { isPoe2Data } from '@/assets/data'
import { Host } from '@/web/background/IPC'
import { useLeagues } from '@/web/background/Leagues'
import { usePoeninja } from '@/web/background/Prices'
import { Cache } from '../trade/Cache'

const ANSWER_SECONDS = 300
// The name the site knows this app by.
const SOURCE = 'awakened-poe-trade'

interface Answer {
  currency: 'chaos' | 'divine' | 'exalt'
  error: number
  error_msg: string
  min: number
  max: number
  pred_confidence_score: number
  /** Which lines made the price, and each one's share from -1 to 1. */
  pred_explanation: Array<[line: string, share: number]>
}

export interface RareItemPrice {
  min: number
  max: number
  currency: 'chaos' | 'div'
  confidence: number
  explanation: Array<{ name: string, contrib: number }>
}

/** poeprices.info prices PoE 1 items only; a PoE 2 rare is never sent. */
export const poepricesWorks = () => !isPoe2Data()

const answers = new Cache()
// The improved price view asks about the same item as the prediction box: one
// request serves both.
const underWay = new Map<string, Promise<RareItemPrice>>()

export function requestPoeprices (item: ParsedItem): Promise<RareItemPrice> {
  if (!poepricesWorks()) return Promise.reject(new Error('poeprices.info has no PoE 2 prices.'))

  const query = itemQuery(item)
  let price = underWay.get(query)
  if (!price) {
    price = ask(query).then(readPrice).finally(() => { underWay.delete(query) })
    underWay.set(query, price)
  }
  return price
}

/** The site's own page for the item. */
export function getExternalLink (item: ParsedItem): string {
  return `https://www.poeprices.info/api?${itemQuery(item)}&w=1`
}

export async function sendFeedback (
  feedback: { text: string, option: 'fair' | 'low' | 'high' },
  prediction: Pick<Answer, 'min' | 'max' | 'currency'>,
  item: ParsedItem
): Promise<void> {
  const body = new FormData()
  const fields = {
    selector: feedback.option,
    feedbacktxt: feedback.text,
    qitem_txt: toBase64(simpleText(item.rawText)),
    source: SOURCE,
    min: String(prediction.min),
    max: String(prediction.max),
    currency: prediction.currency,
    league: useLeagues().selectedId.value!
  }
  for (const [name, value] of Object.entries(fields)) body.append(name, value)

  const response = await Host.proxy('www.poeprices.info/send_feedback', { method: 'POST', body })
  // Read to its end, so that the connection is let go.
  await response.text()
}

async function ask (query: string): Promise<Answer> {
  const known = answers.get<Answer>(query)
  if (known) return known

  const response = await Host.proxy(`www.poeprices.info/api?${query}`)
  let answer: Answer
  try {
    answer = await response.json() as Answer
  } catch {
    // Too busy, it answers with a web page.
    throw new Error(`${response.status}, poeprices.info API is under load or down.`)
  }
  if (answer.error !== 0) throw new Error(answer.error_msg)

  answers.set(query, answer, ANSWER_SECONDS)
  return answer
}

function readPrice (answer: Answer): RareItemPrice {
  return {
    ...inKnownCurrency(answer),
    confidence: Math.round(answer.pred_confidence_score),
    explanation: answer.pred_explanation.map(([line, share]) => ({ name: line, contrib: Math.round(share * 100) }))
  }
}

function inKnownCurrency ({ min, max, currency }: Answer): Pick<RareItemPrice, 'min' | 'max' | 'currency'> {
  switch (currency) {
    case 'chaos': return { min, max, currency }
    case 'divine': return { min, max, currency: 'div' }
    case 'exalt': {
      const { findPriceByQuery, autoCurrency } = usePoeninja()
      const exalted = findPriceByQuery({ ns: 'ITEM', name: 'Exalted Orb', variant: undefined })
      if (!exalted) throw new Error('poeprices.info gave the price in Exalted Orbs.')
      const price = autoCurrency([min * exalted.chaos, max * exalted.chaos])
      return { min: price.min, max: price.max, currency: price.currency === 'div' ? 'div' : 'chaos' }
    }
    default: throw new Error('poeprices.info gave the price in unknown currency.')
  }
}

function itemQuery (item: ParsedItem): string {
  const fields = { i: toBase64(simpleText(item.rawText)), l: useLeagues().selectedId.value!, s: SOURCE }
  return Object.entries(fields).map(([name, value]) => `${name}=${encodeURIComponent(value)}`).join('&')
}

// The site reads the game's simple copy text. The advanced one adds a line in
// braces above each mod and the roll's range behind each number.
function simpleText (rawText: string): string {
  return rawText
    .replace(/^\{.+\}\n/gm, '')
    .replace(/(?<=\d)\([^)]+\)/g, '')
}

function toBase64 (text: string): string {
  return btoa(String.fromCharCode(...new TextEncoder().encode(text)))
}
