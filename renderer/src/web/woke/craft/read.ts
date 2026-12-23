// A game copy (or a base from the list) as the item Craft works on, with what
// its base brings. Pure, both games.
import type { ParsedItem } from '@/parser'
import { ANOINT_CLASS, anointLines } from './anoint'
import { defenceBaseOf } from './defence'
import { enchantLines, matchMods, readCraftItem, type KindOf } from './item'
import { statLines, type BaseNumbers } from './numbers'
import { ModPool, type CraftGame, type CraftModFile } from './pool'
import { simItemOf, type SimItem } from './sim'
import { implicitLines, weaponBaseOf } from './weapon'

/** A base's mod list, its copy (implicits) and its weapon or defence numbers. */
export interface BaseCtx extends BaseNumbers { pool: ModPool, copy: string, itemClass: string }

/** The item in a copy; null when there is no mod list for its kind. */
export function readCopy (game: CraftGame, text: string, parsed: ParsedItem, file: CraftModFile, kindOf: KindOf): { item: SimItem, ctx: BaseCtx } | { item: null, itemClass: string } {
  const raw = readCraftItem(game, text, parsed, file, kindOf)
  // A unique has no mod list (its mods are its own): Divine, Vaal and the like still work.
  if (!raw.kind && raw.rarity !== 'unique') return { item: null, itemClass: raw.itemClass }
  const pool = new ModPool(game, raw.kind ?? '', file)
  const item = simItemOf(matchMods(raw, pool), game === 'poe2' ? parsed.runeSockets ?? 0 : 0, parsed.runeMods ?? [])
  // Its anoint (PoE 2: instilled notable), both games.
  const anointed = ANOINT_CLASS.test(raw.itemClass) ? anointLines(text) : []
  if (anointed.length) item.anoints = anointed
  // A corrupted copy's enchantments: two make it twice corrupted.
  if (game === 'poe2' && raw.corrupted) {
    const [e1, e2] = enchantLines(text)
    item.enchant = e1 ?? null
    item.enchant2 = e2 ?? null
  }
  // PoE 1: a Vaal Orb's implicits show and count like its own.
  const vaaled = implicitLines(text, true)
  if (vaaled.length) item.implicits = [...implicitLines(text), ...vaaled]
  const lines = statLines(item, [])
  const weapon = weaponBaseOf(text, lines)
  const defence = weapon ? null : defenceBaseOf(text, lines, item.implicits ?? implicitLines(text))
  return { item, ctx: { pool, copy: text, weapon, defence, itemClass: raw.itemClass } }
}
