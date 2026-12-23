// PoE 1's Ctrl+Space cards, in the order their groups show. To add one, write
// its provider (../provider.ts) in a module here and list it. PoE 2's are in
// ../poe2/registry.ts.
import type { SearchProvider } from '../provider'
import { fixed } from '../provider'
import { calc, currency, keys, saved } from '../shared-providers'
import { countdownLookup, webLookup } from '../lookups/answers'
import { recipeLookup } from '../lookups/recipes'
import { megaloLookup } from '../lookups/megalo'
import { vaalGemLookup } from '../lookups/vaal-gem'
import { bossDrops, bosses, nightmare, vaults } from './bosses'
import { divCards, mapCards } from './cards'
import { beastRecipes, crafts, flips, mapBonus } from './crafts'
import { gems, pantheon, zones } from './campaign'
import { anoints, forbiddenPairs, passiveLists, passiveTree, ringAnointList, watchersEye } from './tree'
import { listed, netWorth, runs, sales, worthSelling } from './net-worth'
import { betrayal, questItems, session, valdo, viscera } from './league'
import { affixNames, gearLists, keywords, quality, regexWords, skillLists, sums, tradeWords, uniqueLists } from './lists'

export const POE1_PROVIDERS: readonly SearchProvider[] = [
  calc,
  currency,
  fixed('countdowns', countdownLookup),
  bosses,
  nightmare,
  vaults,
  bossDrops,
  divCards,
  mapCards,
  fixed('recipes', recipeLookup),
  flips,
  crafts,
  mapBonus,
  beastRecipes,
  gems,
  fixed('vaal-gems', vaalGemLookup),
  passiveLists,
  passiveTree,
  ringAnointList,
  anoints,
  fixed('megalo', megaloLookup),
  forbiddenPairs,
  watchersEye,
  pantheon,
  zones,
  saved,
  betrayal,
  viscera,
  netWorth,
  worthSelling,
  runs,
  sales,
  listed,
  session,
  valdo,
  uniqueLists,
  gearLists,
  skillLists,
  keywords,
  tradeWords,
  affixNames,
  quality,
  regexWords,
  sums,
  questItems,
  keys,
  fixed('web', webLookup)
]
