// The loot filter guard (see filter-guard.test.ts for the rule) over every
// pair of presets at their harshest, on the softest and the strictest file
// (a style only changes the looks).
// About a minute of CPU, so it runs on pushes to master (CI sets
// WOKE_FULL_GUARD=1), not on every pull request. filter-guard.test.ts still
// does. Run it yourself with WOKE_FULL_GUARD=1 npx vitest run filter-guard-.
import { describe, it, expect } from 'vitest'
import { PRESET_KEYS, breaches, pairSetups } from '../helpers/filter-guard'

describe.runIf(process.env.WOKE_FULL_GUARD === '1')('every pair of presets at their harshest', () => {
  const pairs = pairSetups()
  // Every pair, whatever presets get added (23 presets: 253 pairs).
  const n = PRESET_KEYS.length
  it.each(['1-REGULAR', '6-UBER-PLUS-STRICT'])('%s: every pair', name => {
    expect(pairs).toHaveLength(n * (n - 1) / 2)
    expect(pairs.flatMap(s => breaches(name, s).map(x => `${s.name}: ${x}`))).toEqual([])
  })
})
