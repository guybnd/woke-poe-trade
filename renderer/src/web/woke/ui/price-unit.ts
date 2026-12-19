// The unit prices read in, one pick per game (Guy's picks, 2026-12-19):
// PoE 2 Exalted (the default), Chaos or Divines; PoE 1 Chaos (the default)
// or Divines. Kept in config.woke.priceUnit and set in Settings > General or
// by right-clicking any price (price-unit-menu.ts): every window follows.
import type { Game } from '../game-profile'
import type { WokeModulesConfig } from '../modules'
import type { PriceUnit } from './small-unit'

type ConfigLike = { woke?: Pick<WokeModulesConfig, 'poe2' | 'priceUnit'> }

export interface PriceUnitOption { unit: PriceUnit, label: string, orb: string }

/** The units a game offers, in menu order. */
export function priceUnitOptions (game: Game): PriceUnitOption[] {
  const chaos = { unit: 'chaos' as const, label: 'Chaos', orb: 'Chaos Orb' }
  const div = { unit: 'div' as const, label: 'Divines', orb: 'Divine Orb' }
  return game === 'poe2' ? [{ unit: 'ex', label: 'Exalted', orb: 'Exalted Orb' }, chaos, div] : [chaos, div]
}

/** The player's unit for `game`. PoE 2 falls back on its older pick (poe2.smallUnit). */
export function priceUnitFor (config: ConfigLike, game: Game): PriceUnit {
  const p = config.woke?.priceUnit?.[game]
  if (game === 'poe1') return p === 'div' ? 'div' : 'chaos'
  if (p === 'ex' || p === 'chaos' || p === 'div') return p
  return config.woke?.poe2?.smallUnit === 'chaos' ? 'chaos' : 'ex'
}

/** Saves `unit` as `game`'s pick (a unit the game doesn't offer becomes its default). */
export function setPriceUnitFor (config: ConfigLike, game: Game, unit: PriceUnit): void {
  config.woke ??= {} as NonNullable<ConfigLike['woke']>
  const woke = config.woke
  if (game === 'poe1') woke.priceUnit = { ...woke.priceUnit, poe1: unit === 'div' ? 'div' : 'chaos' }
  else woke.priceUnit = { ...woke.priceUnit, poe2: unit }
}
