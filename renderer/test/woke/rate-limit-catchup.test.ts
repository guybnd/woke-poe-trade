// The trade site's reply says how many searches this IP has used. The client
// must count all of them, or it believes it has searches left that it hasn't.
import { beforeEach, describe, expect, it, vi } from 'vitest'

const config = vi.hoisted(() => ({ apiLatencySeconds: 2, accountName: '' }))
vi.mock('@/web/background/IPC', () => ({ Host: { proxy: async () => { throw new Error('no network') } } }))
vi.mock('@/web/Config', () => ({
  AppConfig: () => config,
  poeWebApi: () => 'www.pathofexile.com'
}))

/* eslint-disable import-x/first */
import { Host } from '@/web/background/IPC'
import { askTradeSite } from '@/web/price-check/trade/ask-site'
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
  const answers: Array<(r: Response) => void> = []
  beforeEach(() => {
    RATE_LIMIT_RULES.SEARCH.clear()
    answers.length = 0
    vi.spyOn(Host, 'proxy').mockImplementation(() => new Promise(resolve => { answers.push(resolve) }))
  })
  const answer = (used: number) => new Response('{}', { headers: reply(used) })
  const ask = () => askTradeSite('/x', { limits: RATE_LIMIT_RULES.SEARCH })
  const sent = (count: number) => vi.waitFor(() => { expect(answers).toHaveLength(count) })

  it('is taken over once the question has its answer', async () => {
    adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(6))
    const asked = ask()
    await sent(1)
    answers[0](answer(2))
    await asked
    expect(left()).toBe(6)
  })

  it('is taken over from two questions at once, by the higher count, whichever answer comes first', async () => {
    for (const order of [[0, 1], [1, 0]]) {
      RATE_LIMIT_RULES.SEARCH.clear()
      answers.length = 0
      adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(6))
      const both = [ask(), ask()]
      await sent(2)
      for (const i of order) {
        answers[i](answer([2, 3][i]))
        await both[i]
        // Nothing is given back while the other is still under way.
        if (i === order[0]) expect(left()).toBe(0)
      }
      expect(left()).toBe(5)
    }
  })

  it('is taken over with any latency set', async () => {
    // 10 + 6.1 - 6.1 isn't 10.
    config.apiLatencySeconds = 6.1
    adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(6))
    const asked = ask()
    await sent(1)
    answers[0](answer(2))
    await asked
    config.apiLatencySeconds = 2
    expect(left()).toBe(6)
  })

  it('is taken over a minute after a question the site never answered', async () => {
    const now = vi.spyOn(performance, 'now')
    const start = performance.now()
    adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(5))
    const lost = ask()
    await sent(1)
    const second = ask()
    await sent(2)
    answers[1](answer(2))
    await second
    expect(left()).toBe(1)
    now.mockReturnValue(start + 61_000)
    const third = ask()
    await sent(3)
    answers[2](answer(3))
    await third
    expect(left()).toBe(5)
    // Its answer after all changes nothing.
    answers[0](answer(1))
    await lost
    expect(left()).toBe(5)
    now.mockRestore()
  })

  it('is left alone when an answer had no count', async () => {
    adjustRateLimits(RATE_LIMIT_RULES.SEARCH, reply(5))
    const both = [ask(), ask()]
    await sent(2)
    answers[0](new Response('{}'))
    answers[1](answer(2))
    await Promise.all(both)
    expect(left()).toBe(1)
  })

  it('of a rule the site names twice is the fuller one', async () => {
    const asked = ask()
    await sent(1)
    answers[0](new Response('{}', {
      headers: {
        'x-rate-limit-rules': 'Ip,Account',
        'x-rate-limit-ip': '8:10:60',
        'x-rate-limit-ip-state': '7:10:0',
        'x-rate-limit-account': '8:10:60',
        'x-rate-limit-account-state': '1:10:0'
      }
    }))
    await asked
    expect(left()).toBe(1)
  })
})
