// The trade site's reply says how many searches this IP has used. The client
// must count all of them, or it believes it has searches left that it hasn't.
import { beforeEach, describe, expect, it, vi } from 'vitest'

vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => { throw new Error('no network') } } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => ({ apiLatencySeconds: 2, accountName: '' }),
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { Host } from '@/web/background/IPC'
import { RATE_LIMIT_RULES, adjustRateLimits } from '@/web/price-check/trade/common'
/* eslint-enable import-x/first */

const reply = (used: number) => new Headers({
  'x-rate-limit-rules': 'Ip',
  'x-rate-limit-ip': '8:10:60',
  'x-rate-limit-ip-state': `${used}:10:0`
})
const left = () => Math.min(...[...RATE_LIMIT_RULES.SEARCH].map(l => l.available))

describe('rate limit catch-up with the server count', () => {
  beforeEach(() => { RATE_LIMIT_RULES.SEARCH.clear() })

  for (const used of [1, 2, 4, 6, 8]) {
    it(`server says ${used} of 8 used: ${8 - used} left`, () => {
      adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(0))
      expect(left()).toBe(8)
      adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(used))
      expect(left()).toBe(8 - used)
    })
  }
})

describe('a server count lower than the app\'s', () => {
  beforeEach(() => { RATE_LIMIT_RULES.SEARCH.clear() })

  it('is taken over when nothing else was asked meanwhile', () => {
    adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(6))
    adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(2), true)
    expect(left()).toBe(6)
  })

  it('is left alone when answers may have crossed, or when no count came', () => {
    adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(6))
    adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(2))
    adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(0), true)
    expect(left()).toBe(2)
  })

  it('from two questions asked at once never frees a place, whichever answer comes first', async () => {
    const { askTradeSite } = await import('@/web/price-check/trade/ask-site')
    adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(0))
    const answers: Array<(r: Response) => void> = []
    vi.spyOn(Host, 'proxy').mockImplementation(() => new Promise(resolve => { answers.push(resolve) }))
    const answer = (used: number) => new Response('{}', { headers: reply(used) })
    const both = [1, 2].map(() => askTradeSite('/x', { limits: RATE_LIMIT_RULES.SEARCH }))
    await vi.waitFor(() => { expect(answers).toHaveLength(2) })
    answers[1](answer(2))
    await both[1]
    answers[0](answer(1))
    await both[0]
    expect(left()).toBe(6)
  })
})
