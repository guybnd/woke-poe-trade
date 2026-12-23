// PoE 1's lists and typed answers in Ctrl+Space: uniques by slot, bases, mods,
// skills, keywords, trade searches, affix names, regexes, sums. What PoE 2's providers of
// the same name answer, on PoE 1's data; each file loads only once a search
// asks for it.
import { shallowRef } from 'vue'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { gameKeywords } from '../../ui/tooltip/keywords'
import { gearData } from '../lookups/gear-data'
import { gearLookup, sumsLookup } from '../lookups/both-games'
import { keywordLookup } from '../lookups/keyword-search'
import { commonSources, uniqueThings } from '../lookups/keyword-sources'
import { POE1_QUALITY, qualityLookup } from '../lookups/quality'
import { regexWordsLookup } from '../lookups/regex-words'
import { skillData, skillListLookup } from '../lookups/skill-lists'
import { huntedStat } from '../lookups/stat-sources'
import { appTradeUrl, namedItem, statTradeIds, tradeWordsLookup } from '../lookups/trade-words'
import { asksLevel, loadUniques, uniqueListLookup } from '../lookups/unique-lists'
import type { Lookup } from '../lookups/types'
import { modIndex } from '../mod-search'
import { fixed } from '../provider'
import type { SearchProvider } from '../provider'
import { treePassives } from './tree'

const none: Lookup = () => []

// Levels only for "uniques lvl 30".
export const uniqueLists: SearchProvider = {
  id: 'unique-lists',
  lookup: (typed) => {
    const gear = asksLevel(typed()) ? gearData() : null
    return uniqueListLookup(loadUniques(), gear ? u => gear.uniqueLevel(u.name) ?? gear.baseLevel(u.base) : undefined)
  }
}

// "crossbow bases", "ring mods", "crit bonus".
export const gearLists: SearchProvider = {
  id: 'gear-lists',
  lookup: (typed) => /\b(bases?|mods?|modifiers?|affix(es)?)\b/i.test(typed()) || huntedStat(typed(), 'poe1') ? gearLookup() : none
}

// "bow skills", "minion supports".
export const skillLists: SearchProvider = {
  id: 'skill-lists',
  lookup: (typed) => {
    const list = /\b(skills?|gems?|spells?|attacks?|supports?)\b/i.test(typed()) ? skillData() : null
    return list ? skillListLookup(list) : none
  }
}

// "onslaught", "blind": a tooltip keyword's definition and what mentions it
// (keyword-search.ts). Mods load only once a search is a keyword.
export const keywords: SearchProvider = {
  id: 'keywords',
  lookup: (typed) => {
    const kw = typed().trim().length < 3 ? null : gameKeywords()
    return kw
      ? keywordLookup(kw, () => [
          { label: 'Uniques', things: () => { const lines = modIndex(); return lines ? uniqueThings(lines) : null } },
          ...commonSources(kw, gearData, treePassives)
        ], true)
      : none
  }
}

export const tradeWords: SearchProvider = { id: 'trade-words', lookup: () => tradeWordsLookup(statTradeIds, namedItem, appTradeUrl(getTradeEndpoint())) }

// "dictators siege axe": a base with an affix by its name (lookups/affix-names.ts),
// its own chunk, with the Craft data, once two words or a long one are typed.
const affixes = shallowRef<typeof import('../lookups/affix-names') | null>(null)
let affixesAsked = false
export const affixNames: SearchProvider = {
  id: 'affix-names',
  lookup: (typed) => {
    if (typed().trim().length < 5) return none
    if (!affixes.value && !affixesAsked) {
      affixesAsked = true
      import('../lookups/affix-names').then(m => { affixes.value = m }).catch(e => { affixesAsked = false; console.warn('[search] affix names', e) })
    }
    return affixes.value?.poe1AffixNames() ?? none
  }
}

export const quality = fixed('quality', qualityLookup(POE1_QUALITY))
export const regexWords = fixed('regex-words', regexWordsLookup('poe1'))
export const sums = fixed('sums', sumsLookup('poe1'))
