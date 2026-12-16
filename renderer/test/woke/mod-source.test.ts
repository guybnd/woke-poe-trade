// The league or influence icon a trade listing's mod gets from its name: PoE 1
// only. In PoE 2 "Hunter's" is the plain Accuracy prefix (Guy, 16 Dec).
import { describe, it, expect, afterAll } from 'vitest'
import * as Data from '@/assets/data'
import { modSource } from '@/web/woke/price-insight/eldritch-listing'
import type { ListingMod } from '@/web/woke/price-insight/listing-tip'

const named = (name: string) => ({ text: '+306 to Accuracy Rating', mods: [{ name, tier: 'P3', level: 0, magnitudes: [] }] }) as unknown as ListingMod

describe('a listing mod\'s source icon', () => {
  afterAll(() => Data.useGameData('poe1'))

  it('PoE 1: Hunter\'s is a Hunter mod, Veiled is veiled', () => {
    Data.useGameData('poe1')
    expect(modSource(named("Hunter's"))?.label).toBe('Hunter modifier')
    expect(modSource(named('Veiled'))?.label).toBe('Veiled modifier')
    expect(modSource(named('Virile'))).toBeUndefined()
  })

  it('PoE 2: no influence or league icon, whatever the name', () => {
    Data.useGameData('poe2')
    expect(modSource(named("Hunter's"))).toBeUndefined()
    expect(modSource(named('of the Essence'))).toBeUndefined()
    expect(modSource(named('Veiled'))).toBeUndefined()
  })
})
