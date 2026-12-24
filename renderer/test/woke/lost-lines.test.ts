import { describe, it, expect } from 'vitest'
import { lineName } from '@/web/woke/shared/lost-lines'

describe('what a lost line is called in its note', () => {
  it('names the search, the buyer or the command', () => {
    expect(lineName('stash search', '"!eflec"')).toBe('the stash search')
    expect(lineName('chat command', '@Kaltenhalt Hi, I\'d like your 200 Chaos Orb')).toBe('your whisper to Kaltenhalt')
    expect(lineName('chat command', '/hideout')).toBe('"/hideout"')
    expect(lineName('chat command', '@last thanks')).toBe('"@last thanks"')
  })
})
