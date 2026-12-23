// The trade site's link for one Foulborn kind (unique-info.ts), listed as the
// price check lists. Loaded on the click, not with the side list.
import { ITEM_BY_REF, ITEM_BY_TRANSLATED, STAT_BY_MATCH_STR_V2 } from '@/assets/data'
import type { ItemCategory } from '@/parser'
import { ModifierType } from '@/parser/modifiers'
import { _resolveTranslation } from '@/parser/stat-translations'
import { tradeUrl } from '../search/search'
import { priceCheckTradeStatus } from '../shared/trade-status'
import { foulKindQuery, statMatchTexts } from './unique-info'

// The explicit trade id for a mod's text. A wording with a local and a global
// stat (attack speed on a weapon or a ring) is read by the item's category, as
// the price check reads it; other groups give their first that trades as an
// explicit.
function explicitId (text: string, category?: ItemCategory): string | null {
  for (const match of statMatchTexts(text)) {
    const found = STAT_BY_MATCH_STR_V2(match)
    if (!found) continue
    const own = 'stats' in found && found.resolve.strat === 'select' && _resolveTranslation(found, { matchStr: match, modType: ModifierType.Explicit, itemCategory: category, roll: undefined })
    const stats = own ? [own] : 'stats' in found ? found.stats : [found]
    for (const stat of stats) {
      if (!stat.matchers.some(m => m.string === match || m.advanced === match)) continue
      const id = stat.trade.ids.explicit?.[0]
      if (id) return id
    }
  }
  return null
}

export function foulKindUrl (league: string, host: string, base: { name: string, type?: string }, adds: string[]): string {
  const type = base.type && (ITEM_BY_REF('ITEM', base.type) ?? ITEM_BY_TRANSLATED('ITEM', base.type))?.[0]
  const category = (type || undefined)?.craftable?.category
  const query = foulKindQuery(base, adds, text => explicitId(text, category))
  return tradeUrl(league, { ...query, status: priceCheckTradeStatus() }, host)
}
