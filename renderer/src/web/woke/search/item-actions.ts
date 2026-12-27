// What Ctrl+Space does with a picked item: price check, trade site, wiki,
// Craft, stash search, copy; and what a card's buttons do.
import { computed } from 'vue'
import type { Ref } from 'vue'
import { ITEM_BY_REF } from '@/assets/data'
import type { BaseType } from '@/assets/data/interfaces'
import { createVirtualItem, ItemRarity } from '@/parser/ParsedItem'
import { Host } from '@/web/background/IPC'
import { useLeagues } from '@/web/background/Leagues'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import { craftKey, craftOn, craftsEntry, entryText, openCraft } from '../craft/open'
import { askLookup } from '../item-lookup/lookup'
import type { LookupTab } from '../item-lookup/lookup'
import { isFoulborn } from '../shared/item-identity'
import { openSavedNatively } from '../shared/native'
import { savedOpenRequest } from '../shared/saved-open'
import { priceCheckTradeStatus } from '../shared/trade-status'
import { isDockOnly, moduleSettingsPage } from '../tab-bar/tools'
import { copyText, toast } from '../ui'
import { refForNamespace, tradeSearch, virtualUnique } from '../ui/tooltip/item-menu-logic'
import { canPriceCheck as canCheckByName, openPriceCheck } from '../ui/tooltip/item-price-check'
import type { ScreenPoint } from '../ui/tooltip/item-price-check'
import { askLookupAny } from '../valdo/skips'
import { visceraByName, visceraItemText } from '../wickerman/viscera'
import { infoFor, nsOf } from './entries'
import type { Entry, ItemEntry, PriceEntry } from './entries'
import type { LookupAction } from './lookups/types'
import { visceraTable } from './poe1/league'
import { openSettings } from './rows/settings'
import type { SearchPrices } from './prices'
import { baseUniqueName, tradeUrl } from './search'

type Item = PriceEntry | ItemEntry
const englishName = (entry: Item) => entry.kind === 'price' ? entry.group.name : entry.info.refName

// From the keyboard there's no pointer: near the top of the window, as a paste opens it.
export function keyboardPoint (): ScreenPoint {
  return { x: window.screenX + window.innerWidth / 2, y: window.screenY + 100 }
}

export function checkItemText (text: string) {
  Host.selfDispatch({
    name: 'MAIN->CLIENT::item-text',
    payload: { clipboard: text, position: keyboardPoint(), focusOverlay: true, target: 'price-check', live: true }
  })
}
export function findInStash (name: string) {
  Host.sendEvent({ name: 'CLIENT->MAIN::user-action', payload: { action: 'stash-search', text: JSON.stringify(name) } })
}
export function copyName (name: string) {
  copyText(name).then(ok => { if (ok) toast(`Copied "${name}"`, { ms: 1800 }) })
}

const NO_LEAGUE = 'Pick a league in the settings first'
export function openUrl (url: string | null) {
  // An item card's trade link is empty without a league (lookups/types.ts CardItem).
  if (url) window.open(url)
  else toast(NO_LEAGUE)
}

export function useItemActions ({ wm, prices, selected, foulPicked, remember, search, hide }: {
  wm: WidgetManager
  prices: SearchPrices
  selected: Ref<Entry | null>
  // A Foulborn kind of this unique is picked in the pane.
  foulPicked: (unique: string) => boolean
  remember: (entry: Entry) => void
  // `keep`: the cursor and the picked card stay (a card's number box).
  search: (query: string, keep?: boolean) => void
  // The palette steps aside.
  hide: () => void
}) {
  const leagues = useLeagues()

  // The item as the item menu names it: a poe.ninja row with its type.
  const menuRef = (entry: Item) => entry.kind === 'price' ? { name: entry.group.name, type: entry.group.type } : { name: entry.info.refName }
  // A Foulborn unique (its row, or a Foulborn kind picked under it).
  const isFoul = (name: string) => isFoulborn(name) || foulPicked(baseUniqueName(name))

  // A Viscera and the version its name says (Wickerman module on).
  function visceraOf (entry: Item) {
    const table = visceraTable()
    if (!table) return null
    const effect = entry.kind === 'price' && entry.group.variants.length === 1 ? entry.group.variants[0].variant : undefined
    return visceraByName(table, englishName(entry), effect)
  }

  function canPriceCheck (entry: Item) {
    // The item data has no Foulborn uniques, so the price check would price the
    // plain one. The trade site searches Foulborn copies.
    if (isFoul(entry.kind === 'price' ? entry.group.name : entry.name)) return false
    const info = infoFor(entry)
    return info?.namespace === 'UNIQUE' || visceraOf(entry) != null || canCheckByName(menuRef(entry), info)
  }

  // Why an item row has no saved price, and what Enter does about it.
  function noPriceNote (entry: ItemEntry) {
    const why = prices.snapshot.value ? 'poe.ninja has no saved price for this.' : `${prices.none.value}.`
    return canPriceCheck(entry) ? `${why} Price check looks up live listings.` : `${why} Trade site lists it.`
  }

  function openLookup (entry: Item, tab: LookupTab) {
    remember(entry)
    const info = infoFor(entry)
    if (!info) return
    askLookup(info.namespace === 'UNIQUE' ? virtualUnique(info) : createVirtualItem({ rarity: ItemRarity.Normal, info }), tab)
  }

  async function priceCheck (entry: Item, at: ScreenPoint) {
    remember(entry)
    // A Viscera: priced as a copy of that version, so its strip can switch versions.
    const viscera = visceraOf(entry)
    if (viscera) {
      // The name as listed: poe.ninja calls a pinnacle Uber version "Greater ...".
      const name = englishName(entry)
      await openPriceCheck({ name, text: visceraItemText(viscera.v, viscera.tier, name) }, at)
      return
    }
    const info = infoFor(entry)
    if (info?.namespace !== 'UNIQUE') {
      // Gems, cards, currency, beasts: as the item menu's Price check does.
      await openPriceCheck(menuRef(entry), at, info)
      return
    }
    // Its mods as stat rows (English data only); one price row says which variant.
    // A Foulborn row is priced as its unique (the data has no Foulborn uniques).
    const variant = entry.kind === 'price' && entry.group.variants.length === 1 ? entry.group.variants[0].variant || undefined : undefined
    await openPriceCheck({ name: info.refName, rarity: 'unique', variant }, at, info)
  }

  function openTrade (entry: Item) {
    remember(entry)
    const league = leagues.selectedId.value
    if (!league) { toast(NO_LEAGUE); return }
    const info = infoFor(entry)
    const name = entry.kind === 'price' ? entry.group.name : entry.name
    // The item menu's query: a transfigured gem as its plain gem plus which one,
    // and a unique on several bases by name alone.
    const ns = info?.namespace ?? (entry.kind === 'price' ? nsOf(entry.group.type) : 'ITEM')
    const kind = ns === 'UNIQUE' ? 'unique' : ns === 'GEM' ? 'gem' : ns === 'DIVINATION_CARD' ? 'card' : 'item'
    // Foulborn: Foulborn copies only. Any other unique: none of them.
    const q = tradeSearch({ name }, kind, info, isFoul(name))
    window.open(tradeUrl(league, { ...q, status: priceCheckTradeStatus(info) }, getTradeEndpoint()))
  }

  // Captured beasts list on trade by their name as the item type.
  function tradeBeast (name: string) {
    const league = leagues.selectedId.value
    if (!league) { toast(NO_LEAGUE); return }
    window.open(tradeUrl(league, { type: name, status: priceCheckTradeStatus() }, getTradeEndpoint()))
  }

  // Craft on the picked item (pick 2 C): a base, Normal at item level 82, or a
  // unique at typical rolls; its button shows the Craft key, which works here too.
  const craftInfo = computed(() => {
    const e = selected.value
    if (e?.kind === 'price' || e?.kind === 'item') return infoFor(e)
    const card = e?.kind === 'lookup' ? e.card.item : null
    return card ? ITEM_BY_REF(card.namespace as BaseType['namespace'], card.name)?.[0] : undefined
  })
  const craftKind = computed(() => craftOn() && craftsEntry(craftInfo.value) ? (craftInfo.value!.namespace === 'UNIQUE' ? 'unique' : 'base') : null)
  const craftKeyNow = computed(() => craftKind.value ? craftKey() : null)
  async function craftSelected (at: ScreenPoint) {
    const info = craftInfo.value
    if (!info || !craftKind.value) return
    const text = await entryText(info)
    if (text) openCraft(text, at)
    else toast(`Craft can't open ${info.refName}`)
  }

  function act (action: LookupAction) {
    if ('url' in action) openUrl(action.url)
    else if ('tool' in action) {
      const w = wm.widgets.value.find(w => w.wmType === action.tool)
      // One with no window (Campaign): its page in Settings, placed or not.
      if (isDockOnly(action.tool)) openSettings(wm, moduleSettingsPage(action.tool, type => type))
      else if (w) wm.show(w.wmId)
      else toast('Place that window from the dock first.', { ms: 2500 })
    } else if ('open' in action) {
      // The tool shows it; the palette steps aside. No window of that tool yet
      // (never placed): say so and stay open.
      const w = wm.widgets.value.find(w => w.wmType === action.open.tool)
      if (!w) {
        toast('Place that window from the dock first.', { ms: 2500 })
        return
      }
      if (!openSavedNatively(w.wmType, action.open.id, w.wmId)) savedOpenRequest.value = { ...action.open, at: Date.now() }
      hide()
    } else if ('priceCheck' in action) {
      // As if the item was pasted; the palette steps aside for the check.
      askLookupAny()
      checkItemText(action.priceCheck)
      hide()
    } else if ('checkItem' in action) {
      const { name, namespace } = action.checkItem
      const info = ITEM_BY_REF(namespace as BaseType['namespace'], name)?.[0]
      askLookupAny()
      // The palette steps aside once the check opens; one that can't be checked says so.
      openPriceCheck(refForNamespace(name, namespace), keyboardPoint(), info).then(ok => {
        if (ok) hide()
        else toast("Can't price check this here: try the trade site")
      })
    } else if ('stash' in action) findInStash(action.stash)
    else if ('trade' in action) tradeBeast(action.trade)
    else if ('copy' in action) copyText(action.copy).then(ok => { if (ok) toast(`Copied ${action.copy}`, { ms: 1800 }) })
    else search(action.search, action.keep)
  }

  return { canPriceCheck, noPriceNote, openLookup, priceCheck, openTrade, tradeBeast, craftKind, craftKeyNow, craftSelected, act }
}
