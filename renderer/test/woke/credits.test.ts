// The Credits page lists every outside project once, each with a working kind
// of link and a line on what we use it for.
import { describe, it, expect } from 'vitest'
import { CREDIT_GROUPS, CREDIT_NAMES } from '@/web/woke/settings/credits'

const all = CREDIT_GROUPS.flatMap(g => g.credits)

describe('Credits', () => {
  it('gives every project a name, an https link and its use', () => {
    for (const c of all) {
      expect(c.name.trim()).not.toBe('')
      expect(c.url).toMatch(/^https:\/\//)
      expect(c.use.trim()).not.toBe('')
    }
  })

  it('lists each project once', () => {
    expect(new Set(CREDIT_NAMES).size).toBe(CREDIT_NAMES.length)
  })

  it('shows the fork base first, with its license', () => {
    expect(CREDIT_GROUPS[0].credits[0]).toMatchObject({ name: 'Awakened PoE Trade', license: 'MIT' })
  })

  it('lists the websites panels load, such as the lab and the challenge guide', () => {
    const sites = CREDIT_GROUPS.find(g => g.id === 'websites')!.credits.map(c => c.url)
    expect(sites).toContain('https://www.poelab.com/')
    expect(sites).toContain('https://craniumviolence.github.io/')
  })

  it('states the license of what we copy into the app', () => {
    const copied = ['exile-leveling', 'GemCheck', 'NeverSink filter']
    for (const name of copied) {
      expect(all.find(c => c.name === name)?.license).toBe('MIT')
    }
  })
})

describe('Credits data and licences', () => {
  it('credits the wikis whose data we ship, with their share-alike licence', () => {
    const data = CREDIT_GROUPS.find(g => g.id === 'data')!.credits
    for (const name of ['Path of Exile Wiki data', 'Path of Exile 2 Wiki data']) {
      expect(data.find(c => c.name === name)?.license).toBe('CC BY-NC-SA 3.0')
    }
    expect(data.map(c => c.name)).toContain('poedb and poe2db data')
  })

  it('credits the game files we copy and the fonts we ship', () => {
    const names = all.map(c => c.name)
    for (const name of ['Path of Exile art and sounds', 'Fontin', 'Exo 2', 'Inter', 'JetBrains Mono']) expect(names).toContain(name)
  })
})
