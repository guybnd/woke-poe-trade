// The right-click menu of any item that shows a game tooltip (pick C): the
// item's name, art and price at the top, then a strip of icon buttons: price
// check, trade site, wiki, copy name, find in stash, watch price. A screen's own
// row menu (openMenu) gets the strip on top of its entries; an item with no
// row menu gets the strip alone.
//
// v-item-tip offers its item by itself. Places with their own tooltip (build
// gear and gems, trade listings) call offerItem / openItemMenu.
import { createVirtualItem, ItemRarity } from '@/parser/ParsedItem'
import { AppConfig } from '@/web/Config'
import { Host } from '@/web/background/IPC'
import { useLeagues } from '@/web/background/Leagues'
import { usePoeninja } from '@/web/background/Prices'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { gameProfile } from '../../game'
import { lookupRequest } from '../../item-lookup/lookup'
import { MARKET_TRACKER_TYPE, marketState } from '../../market/widget'
import type { MarketTrackerWidget } from '../../market/widget'
import { isWidgetTypeOn } from '../../modules'
import { itemKey } from '../../market/types'
import { tradeUrl } from '../../search/search'
import { SEARCH_TYPE, searchRequest } from '../../search/widget'
import type { SearchWidget } from '../../search/widget'
import { priceCheckTradeStatus } from '../../shared/trade-status'
import { copyText } from '../copy'
import { formatUnitPrice } from '../format'
import { gameIcon } from '../game-icons'
import { offerMenuItem, openMenu, toast } from '../layer'
import type { MenuItemAction, MenuItemHead } from '../layer'
import { hideTip } from './tooltip'
import { marketFor } from './item-tip'
import { NS, infoOf, kindOf, nameClass, plainName, priceCheckInput, tradeSearch } from './item-menu-logic'
import type { ItemMenuRef } from './item-menu-logic'
import { openPriceCheck } from './item-price-check'

export type { ItemMenuRef } from './item-menu-logic'

// ---- Market watchlist ----

function marketTracker (): MarketTrackerWidget | undefined {
  const config = AppConfig()
  if (!isWidgetTypeOn(config, MARKET_TRACKER_TYPE)) return undefined
  return config.widgets.find(w => w.wmType === MARKET_TRACKER_TYPE) as MarketTrackerWidget | undefined
}

// ---- the menu ----

// Opens the item on the trade site (the menu's Trade button, item rows).
export function openTrade (ref: ItemMenuRef) {
  const league = useLeagues().selectedId.value
  if (!league) { toast('Pick a league in the settings first'); return }
  const kind = kindOf(ref)
  const info = infoOf(ref, kind)
  const q = tradeSearch(ref, kind, info, AppConfig().language === 'en')
  window.open(tradeUrl(league, { ...q, status: priceCheckTradeStatus(info) }, getTradeEndpoint()))
}

function screenPoint (e: MouseEvent) {
  return { x: e.screenX, y: e.screenY }
}

export function itemMenuHead (ref: ItemMenuRef, at: MouseEvent): MenuItemHead | null {
  if (!ref.name) return null
  const kind = kindOf(ref)
  const info = infoOf(ref, kind)
  const pos = screenPoint(at)

  const market = ref.noPrice || ref.text ? null : marketFor({ name: ref.name, type: ref.type, variant: ref.variant }, kind)
  const divine = usePoeninja().xchgRate.value
  const price = market && !market.varies ? formatUnitPrice(market.chaos, divine) : undefined

  const check = priceCheckInput(ref, kind, info, AppConfig().language === 'en')
  const actions: MenuItemAction[] = [
    {
      label: 'Price',
      title: 'Price check',
      icon: 'fas fa-balance-scale',
      disabled: !check,
      action: async () => { if (check) await openPriceCheck(ref, pos) }
    },
    {
      label: 'Trade',
      title: 'Open on the trade site',
      icon: 'fas fa-external-link-alt',
      action: () => openTrade(ref)
    },
    {
      label: 'Wiki',
      title: 'Open the wiki in the overlay',
      icon: 'fas fa-book-open',
      action: () => {
        hideTip()
        if (info) {
          const rarity = kind === 'unique' ? ItemRarity.Unique : ItemRarity.Normal
          lookupRequest.value = { item: createVirtualItem({ rarity, info }), tab: 'wiki', position: pos }
        } else {
          window.open(`${gameProfile().wiki}${encodeURIComponent((ref.base ?? ref.name).replaceAll(' ', '_'))}`)
        }
      }
    },
    {
      label: 'Copy',
      title: 'Copy the name',
      icon: 'far fa-copy',
      action: () => { copyText(ref.name).then(ok => { if (ok) toast(`Copied "${ref.name}"`, { ms: 1800 }) }) }
    }
  ]
  if (ref.text) {
    const text = ref.text
    actions.push({
      label: 'Text',
      title: 'Copy the item text (paste into PoB or the trade site)',
      icon: 'fas fa-paste',
      action: () => { copyText(text).then(ok => { if (ok) toast('Copied the item text', { ms: 1800 }) }) }
    })
  }
  actions.push({
    label: 'Stash',
    title: 'Find in your stash',
    icon: 'fas fa-search',
    action: () => {
      Host.sendEvent({ name: 'CLIENT->MAIN::user-action', payload: { action: 'stash-search', text: JSON.stringify(ref.name) } })
    }
  })

  // More: Ctrl+Space on the item, for where it drops, recipes, cards that give
  // it, your sales of it (hidden-features audit, C1).
  const config = AppConfig()
  const search = isWidgetTypeOn(config, SEARCH_TYPE) ? config.widgets.find(w => w.wmType === SEARCH_TYPE) as SearchWidget | undefined : undefined
  if (search) {
    const name = ref.name
    actions.push({
      label: 'More',
      title: 'More: where it drops, recipes, your sales',
      keys: search.hotkey ?? undefined,
      icon: 'fas fa-magnifying-glass-plus',
      action: () => {
        hideTip()
        searchRequest.value = { query: name }
      }
    })
  }

  // This game's watchlist (PoE 2 keeps its own).
  const marketWin = marketTracker()
  const tracker = marketWin ? marketState(marketWin) : undefined
  // Market keeps its own Watch nowhere else, so this shows before prices load.
  if (tracker && ref.type) {
    const entry = { type: ref.type, name: ref.name, variant: ref.variant || '' }
    const watched = (tracker.watchlist ?? []).some(w => itemKey(w) === itemKey(entry))
    actions.push({
      label: watched ? 'Unwatch' : 'Watch',
      title: watched ? 'Stop watching its price in Market' : 'Watch its price in Market',
      icon: watched ? 'fas fa-star' : 'far fa-star',
      action: () => {
        const list = marketState(marketWin!, true)
        const before = list.watchlist ?? []
        list.watchlist = watched
          ? before.filter(w => itemKey(w) !== itemKey(entry))
          : [...before, entry]
        // Undo puts back its price alerts too.
        toast(watched ? `Stopped watching ${ref.name}` : `Watching ${ref.name} in Market`, { undo: () => { list.watchlist = before } })
      }
    })
  }

  return {
    name: ref.name,
    nameClass: nameClass(ref, kind, info),
    art: info?.icon ?? gameIcon(plainName(ref.name), NS[kind]),
    price,
    actions
  }
}

// For a control with its own tooltip: the menu this right-click opens (the
// row's, or none) shows the item. Call from @contextmenu.capture.
export function offerItem (e: MouseEvent, ref: ItemMenuRef | null | undefined) {
  if (ref?.name) offerMenuItem(e, () => itemMenuHead(ref, e))
}

// The item's menu alone, where nothing else on the row has one.
export function openItemMenu (e: MouseEvent, ref: ItemMenuRef | null | undefined) {
  if (!ref?.name || e.defaultPrevented) return
  const head = itemMenuHead(ref, e)
  if (head) openMenu(e, [], head)
}
