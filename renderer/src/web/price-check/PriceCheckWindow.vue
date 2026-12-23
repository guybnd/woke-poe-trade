<template>
  <div ref="pieceEl"
    style="top: 0; left: 0; height: 100%; width: 100%; position: absolute;"
    :style="[floating ? { paddingTop: `${floating.top}px` } : {}, pinFaded ? { opacity: PINNED_OPACITY } : {}, settling ? { opacity: 0 } : {}]"
    :data-price-pinned="pinned ? '' : undefined" :data-price-ready="warmed ? '' : undefined"
    class="flex grow h-full pointer-events-none" :class="{
    'flex-row': clickPosition === 'stash',
    'flex-row-reverse': clickPosition === 'inventory',
    [$style.warmDraw]: warmDraw && config.wmWants !== 'show'
  }">
    <instant-ninja-card v-if="instant && item?.isOk()" :key="instantKey" :item="item.value" :at="instant"
      :active="config.wmWants === 'show'" :again-keys="config.hotkey && !advancedCheck ? `${config.hotkeyHold} + ${config.hotkey}` : null"
      @placed="instantPlaced" @live="openWindow(true, $event === true)" @close="closePriceCheck" @check="checkRelated">
      <template #verdict>
        <div v-if="item.value.info.refName === 'Stacked Deck'" :class="$style.instantVerdict">
          <woke-deck-verdict-chip :item="item.value" />
        </div>
      </template>
      <related-items :class="[$style.zoomed, $style.instantSide]" :item="item.value" click-position="stash" no-full-stack @check="checkRelated" />
      <beast-altar v-if="isBeast" :class="[$style.zoomed, $style.instantSide]" :item="item.value" @check="checkRelated" />
    </instant-ninja-card>
    <template v-else>
    <!-- The circle on the checked item: outside the window, so it stays on the
      item while the window is dragged (Guy, 22 Dec). Under the window, the side
      cards and the trade site, as before (z-index -1); zoomed like the window's
      body, so it keeps its size. -->
    <div v-if="showCheckPos" class="absolute" style="z-index: -1;" :class="$style.zoomed">
      <check-position-circle :position="checkPosition" />
    </div>
    <div v-if="!isBrowserShown" class="layout-column shrink-0"
      :style="{ width: floating ? `${floating.gap}px` : 'var(--game-panel)' }">
    </div>
    <div id="price-window" ref="windowEl" data-w-window-sized class="layout-column shrink-0 text-gray-200 pointer-events-auto relative"
      :class="{ [$style.movable]: !isBrowserShown, 'w-poe': poeOn }" :style="windowStyle" @mousedown="startMove"
      v-on="poeOn ? { keydown: onEsc } : {}">
      <AppTitleBar :class="$style.zoomed" @close="closePriceCheck" @click="openLeagueSelection" :title="title" :hint="titleHint">
        <!-- woke: pinned, the window stays open while you go and buy (WOKEPOET-1092, pick A). -->
        <button v-if="!isBrowserShown" data-testid="price-window-pin" :class="$style.pin" :data-on="pinned ? '' : undefined"
          :title="pinTitle" :aria-label="pinned ? 'Unpin the price check' : 'Pin the price check open'" :aria-pressed="pinned"
          @click="togglePin($event)"><i class="fas fa-thumbtack" /></button>
        <button v-if="floating" data-testid="price-window-dock" title="Back to the side of the screen" @click="dock">
          <i class="fas fa-columns" />
        </button>
        <!-- woke: the divine rate, the same chip in both games, in the player's unit (pick 5 A, DivRateChip.vue). -->
        <div-rate-chip />
        <template #end>
          <!-- woke: Craft on the checked item (pick 1 A): the Craft key's window, from here. -->
          <!-- Packed right, beside the look menu (which drops its own auto margin): after the divine chip it sat under the centred league name. -->
          <button v-if="craftText" data-testid="price-window-craft" class="whitespace-nowrap ml-auto" :title="craftTitle" aria-label="Craft" @click="craftIt"><i class="fas fa-hammer" /></button>
          <!-- woke (Guy, 22 Dec): poe.ninja's mark for the checked item (FilterName teleports it here). -->
          <span data-pc-title-ninja class="flex items-center" :class="{ 'ml-auto': !craftText }" />
          <price-style-menu :style="{ marginLeft: '0' }" />
        </template>
      </AppTitleBar>
      <div class="grow layout-column min-h-0 bg-gray-800" :class="$style.zoomed">
        <background-info />
        <!-- woke: an item the data doesn't have yet is searched by name. -->
        <!-- woke: a quest item: what it does and where it's from, not a price. -->
        <quest-item-check v-if="questName" :name="questName" :game="questGame" />
        <new-item-search v-else-if="newItem && leagues.selectedId.value"
          :query="newItem" :league="leagues.selectedId.value" />
        <template v-else-if="item?.isErr()">
          <ui-error-box class="m-4">
            <template #name>{{ t(item.error.name) }}</template>
            <p>{{ t(item.error.message) }}</p>
          </ui-error-box>
          <!-- woke: a way on from an item that can't be read -->
          <unreadable-item :raw-text="item.error.rawText" :league="leagues.selectedId.value ?? null" :unsupported="!!item.error.unsupported" />
          <pre class="bg-gray-900 rounded m-4 overflow-x-hidden p-2 whitespace-pre-wrap break-words">{{ item.error.rawText }}</pre>
        </template>
        <template v-else-if="item?.isOk()">
          <unidentified-resolver :item="item.value" @identify="handleIdentification($event)" />
          <checked-item v-if="isLeagueSelected"
            :item="item.value" :advanced-check="advancedCheck" :live="liveCheck" :warm="warming" @build-error="buildError" />
        </template>
        <div v-if="isBrowserShown" class="bg-gray-900 px-6 py-2 truncate">
          <i18n-t keypath="app.toggle_browser_hint" tag="div">
            <span class="bg-gray-400 text-gray-900 rounded px-1">{{ overlayKey }}</span>
          </i18n-t>
        </div>
        <!-- woke: the trade allowance, only once past half (placement B). -->
        <allowance-meter v-if="item?.isOk()" variant="bar" />
      </div>
      <template v-if="!isBrowserShown">
        <span :class="$style.edgeX" @mousedown.stop="startResize($event, true, false)" />
        <span :class="$style.edgeY" @mousedown.stop="startResize($event, false, true)" />
        <span :class="$style.corner" data-testid="price-window-resize" @mousedown.stop="startResize($event, true, true)" />
      </template>
      <!-- woke: a one-off tour of the window on the 3rd check (shared/hints.ts). -->
      <price-check-tour v-if="tourMay" :key="instantKey" />
    </div>
    <webview v-if="isBrowserShown" ref="iframeEl"
      class="pointer-events-auto flex-1"
      width="100%" height="100%" />
    <div v-else class="layout-column flex-1 min-w-0" data-w-window-sized>
      <div class="flex" :class="{
        [$style.zoomed]: true,
        'flex-row': clickPosition === 'stash',
        'flex-row-reverse': clickPosition === 'inventory'
      }">
        <div v-if="item?.isOk()" class="layout-column" :class="$style.dragSide">
          <related-items class="pointer-events-auto"
            :item="item.value" :click-position="clickPosition" @check="checkRelated" />
          <beast-altar v-if="isBeast" :item="item.value" @check="checkRelated" />
        </div>
      </div>
    </div>
    </template>
  </div>
</template>

<script lang="ts">
import { defineComponent, inject, PropType, shallowRef, watch, computed, nextTick, onUnmounted, provide } from 'vue'
import { lazyPart } from '@/web/price-check/lazy-part'
import { Result, ok, err } from '@/util/result'
import { useI18n } from 'vue-i18n'
import UiErrorBox from '@/web/ui/UiErrorBox.vue'
import CheckedItem from './CheckedItem.vue'
import BackgroundInfo from './BackgroundInfo.vue'
import { MainProcess, Host } from '@/web/background/IPC'
import { usePoeninja } from '../background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import { AppConfig, rootFontPx } from '@/web/Config'
import { ItemCategory, ItemRarity, parseClipboard, ParsedItem } from '@/parser'
import { lastParseFailure } from '@/parser/Parser'
import { uiTrace } from '@/web/woke/app/ui-trace'
import RelatedItems from './related-items/RelatedItems.vue'
import CheckPositionCircle from './CheckPositionCircle.vue'
import UnreadableItem from '@/web/woke/new-item/UnreadableItem.vue'
import { newItemQuery } from '@/web/woke/new-item/query'
import { questItemName } from '@/web/woke/quest-items/quest-name'
import { isPoe2Data } from '@/assets/data'
import AppTitleBar from '@/web/ui/AppTitlebar.vue'
import { shortLeagueName } from '@/web/background/league-name'
import PriceStyleMenu from '@/web/woke/price-insight/PriceStyleMenu.vue'
import DivRateChip from '@/web/woke/price-insight/DivRateChip.vue'
import { PriceCheckWidget, WidgetManager, WidgetSpec } from '../overlay/interfaces'
import { clampDrag, releaseWebviewsForDrag, swallowNextClick } from '@/web/woke/ui/drag'
import { poeOn } from '@/web/woke/price-insight/window-style'
import { artShown, ART_FRAME_INSET } from '@/web/woke/ui/theme'
import { uiZoom } from '@/web/woke/ui/ui-size'
import '@/web/woke/price-insight/poe-mode.css'
import { watchTitleBar } from './title-bar-fit'
import { floatingArea, floatingLayout, movedPosition, resizedPosition } from './window-position'
import { dispatchPriceCheck } from '@/web/woke/ui/tooltip/item-price-check'
import { craftKey, craftOn, craftsCopy, openCraft } from '@/web/woke/craft/open'
import { exactDetailsId } from './trends/getDetailsId'
import { instantCardShown } from '@/web/woke/price-insight/view'
import { countPriceCheck, hintsOff, isHintDone } from '@/web/woke/shared/hints'
import { PRICE_CHECK_TOUR, TOUR_AT_CHECK, TOUR_SHOWS } from '@/web/woke/price-insight/tour-steps'
import { instantCardKind, chaosOrbRow } from '@/web/woke/price-insight/ninja-first'
import { isRetiredItem } from '@/web/woke/price-insight/retired-item'
import { useHoverZone } from '@/web/woke/shared/hover'
import { hasLastCheck, pinFlags, pricePinned, PINNED_OPACITY, PRICE_PIN_TARGET, reopensOnMiss } from './pin'
import { useOnePiece } from './one-piece'
import { whenIdle } from '@/web/woke/shared/perf'

type ParseError = { name: string; message: string; rawText: ParsedItem['rawText']; unsupported?: boolean }
const UNSUPPORTED = 'woke.unsupported'

const DRAG_START_PX = 4
const WARM_AFTER_MS = 1500
// woke: how long the price check hotkey pressed again on the instant card's item means "live offers".
const AGAIN_MS = 15_000
const WINDOW_REM = 28.75
// The related items' column beside the window: 17.5rem and a margin (RelatedItems.vue).
const RELATED_REM = 18.5
// The game art keeps a buffer inside the frame; the window grows by it so the table keeps its room.
// Screen px: UI size zooms the title bar and body (.zoomed), not the frame.
function windowWidth () {
  return WINDOW_REM * rootFontPx() * uiZoom() + (artShown() ? 2 * ART_FRAME_INSET : 0)
}

export default defineComponent({
  widget: {
    type: 'price-check',
    instances: 'single',
    initInstance: (): PriceCheckWidget => {
      return {
        wmId: 0,
        wmType: 'price-check',
        wmTitle: '',
        wmWants: 'hide',
        wmZorder: 'exclusive',
        wmFlags: ['hide-on-blur', 'menu::skip'],
        showRateLimitState: false,
        apiLatencySeconds: 2,
        collapseListings: 'api',
        smartInitialSearch: true,
        lockedInitialSearch: true,
        activateStockFilter: false,
        builtinBrowser: false,
        // The check that stays open; the one that closes on a mouse move has no key (Guy, 2026-12-23).
        hotkey: null,
        hotkeyHold: 'Ctrl',
        hotkeyLocked: 'Ctrl + D',
        showSeller: false,
        searchStatRange: 10,
        showCursor: true,
        requestPricePrediction: false,
        merchantOnly: true,
        defaultCurrency: null
      }
    }
  } satisfies WidgetSpec,
  components: {
    AppTitleBar,
    CheckedItem,
    // woke: loaded on the first price check, not at startup (it guesses from the art, WOKEPOET-481).
    UnidentifiedResolver: lazyPart(() => import('./unidentified-resolver/UnidentifiedResolver.vue')),
    BackgroundInfo,
    RelatedItems,
    // Loaded on the first price check, not at startup (startup JS budget).
    AllowanceMeter: lazyPart(() => import('@/web/woke/trade-allowance/AllowanceMeter.vue')),
    CheckPositionCircle,
    DivRateChip,
    UiErrorBox,
    // Only for items the game data doesn't know yet: loaded on first use.
    NewItemSearch: lazyPart(() => import('@/web/woke/new-item/NewItemSearch.vue')),
    // A quest item's card: loaded on the first one checked.
    QuestItemCheck: lazyPart(() => import('@/web/woke/quest-items/QuestItemCheck.vue')),
    InstantNinjaCard: lazyPart(() => import('@/web/woke/price-insight/InstantNinjaCard.vue')),
    // A captured beast's Blood Altar recipes (WOKEPOET-485).
    BeastAltar: lazyPart(() => import('@/web/woke/price-insight/BeastAltar.vue')),
    PriceCheckTour: lazyPart(() => import('@/web/woke/price-insight/PriceCheckTour.vue')),
    // A Stacked Deck's open-or-sell verdict on its instant card.
    WokeDeckVerdictChip: lazyPart(() => import('@/web/woke/stacked-decks/DeckVerdictChip.vue')),
    UnreadableItem,
    PriceStyleMenu
  },
  props: {
    config: {
      type: Object as PropType<PriceCheckWidget>,
      required: true
    }
  },
  setup (props) {
    const wm = inject<WidgetManager>('wm')!
    const { queuePricesFetch } = usePoeninja()

    nextTick(() => {
      props.config.wmWants = 'hide'
      props.config.wmFlags = ['hide-on-blur', 'menu::skip']
      // A pin doesn't outlive the app: it starts as the usual exclusive window.
      props.config.wmZorder = 'exclusive'
      pricePinned.value = false
    })

    const item = shallowRef<null | Result<ParsedItem, ParseError>>(null)
    // woke: the checked item is a quest item (English item text): its card shows instead.
    const questName = shallowRef<string | null>(null)
    // The game is set before the window starts: a plain value.
    const questGame = isPoe2Data() ? 'poe2' as const : 'poe1' as const
    const advancedCheck = shallowRef(false)
    const liveCheck = shallowRef(false)
    const checkPosition = shallowRef({ x: 1, y: 1 })

    // woke: the window shows in one piece once its parts have drawn (one-piece.ts, pick B).
    const pieceEl = shallowRef<HTMLElement | null>(null)
    const { settling, start: settleThenShow, cancel: stopSettling } = useOnePiece(pieceEl)

    MainProcess.onEvent('MAIN->CLIENT::item-text', (e) => {
      if (e.target !== 'price-check') return
      const got = performance.now()

      // First, so the area below is for the window as it will show: an open
      // browser forces the docked layout.
      closeBrowser()
      // woke: an exchange item poe.ninja prices gets the small card by the item (instant check).
      const parsed = (e.item ? ok(e.item as ParsedItem) : parseClipboard(e.clipboard))
      // A quest item the parser doesn't know gets its quest card. One it knows (PoE 1 invitations,
      // PoE 2 Breachstones) is traded: it keeps its price check.
      questName.value = AppConfig().language === 'en' && !parsed.isOk() ? questItemName(e.clipboard) : null
      // For both price check hotkeys (quick and locked). A check started in the overlay
      // (a menu, Ctrl+Space, a pasted item) comes with `live` and opens the window.
      // The hotkey again on the item the card shows: live offers, without moving to the card.
      // Only while the card is up: once it closed (the mouse moved away), the hotkey shows it again.
      const again = instant.value != null && props.config.wmWants === 'show' &&
        e.clipboard === instantText && Date.now() - instantAt < AGAIN_MS
      // woke: pinned, a check stays in the window (the card has no pin and goes on the mouse leaving).
      const quick = !again && !e.live && !pricePinned.value && parsed.isOk() && instantCheck(parsed.value)
      instantText = quick ? e.clipboard : ''
      instantAt = Date.now()
      instantKey.value += 1
      instant.value = quick ? { x: e.position.x - window.screenX, y: e.position.y - window.screenY } : null
      trackFrom = e.position
      // The card's area is sent once it's placed (instantPlaced).
      if (Host.isElectron && !e.focusOverlay && !quick) {
        trackWindowArea(e.position)
      }
      // The key again on the card's item stays where it is: only a new check waits to show whole.
      if (!again) settleThenShow(performance.now() - got + (e.pressedMs ?? 0))
      wm.show(props.config.wmId)
      checkPosition.value = e.position
      advancedCheck.value = e.focusOverlay
      liveCheck.value = e.live === true || again

      warming.value = warmDraw.value = false
      item.value = parsed
        .andThen(item => (
          (item.category === ItemCategory.Sentinel && item.rarity !== ItemRarity.Unique))
          // woke: a known item that's not priced, so not searched by name either.
          ? err(UNSUPPORTED)
          : ok(item))
        .mapErr(err => ({
          name: err === UNSUPPORTED ? 'item.unknown' : `${err}`,
          message: err === UNSUPPORTED ? 'item.unknown_help' : `${err}_help`,
          unsupported: err === UNSUPPORTED,
          rawText: e.clipboard
        }))

      if (item.value.isOk()) {
        queuePricesFetch()
        if (!quick) countPriceCheck()
      } else if (item.value.error.name === 'item.parse_error') {
        // Seen once in PoE 2 right after start and never again: the log says why next time.
        uiTrace(`price check: item not read: ${lastParseFailure() || 'its first lines are not an item\'s'}`)
      }
    })

    // woke: the first check of a session is as quick as the next ones: once the overlay has
    // settled, the hidden window draws a few sample items (warm-check.ts). They aren't checks:
    // no search, no website asked, nothing to reopen.
    const warming = shallowRef(false)
    // Laid out unseen while they draw: a window that isn't laid out leaves the styles, fonts
    // and pictures for the first real check.
    const warmDraw = shallowRef(false)
    // For the tests: the samples are done.
    const warmed = shallowRef(false)
    let warmStop: (() => void) | null = null
    let warmTimer: ReturnType<typeof setTimeout> | undefined
    let gone = false
    // A real check came first (or is up): nothing left to ready.
    const warmOver = () => props.config.wmWants === 'show' || (item.value != null && !warming.value)
    function warmDown () {
      if (warming.value) item.value = null
      warming.value = warmDraw.value = false
    }
    async function warmUp () {
      if (warmed.value || gone) return
      // Not while you use the overlay: it would take time from what you're doing.
      if (wm.active.value) { warmLater(); return }
      const { warmItems, warmParts, warmPause } = await import('./warm-check')
      warmParts(questGame)
      // The samples are English. A check that came first (a small card, a quest item) leaves
      // the window's code ready at least; its item stays.
      if (AppConfig().language !== 'en') return
      for (const sample of warmItems(questGame)) {
        if (gone || warmOver()) return
        if (wm.active.value) { warmDown(); warmLater(); return }
        warming.value = warmDraw.value = true
        item.value = ok(sample())
        await warmPause(pieceEl)
      }
      if (warmOver()) return
      // Taken down again: a sample left in the hidden window would keep its memory and its
      // timers (one asks the app every 5 s) while you play.
      warmDown()
      warmed.value = true
    }
    // Once you're back in the game.
    function warmLater () {
      warmStop?.()
      warmStop = watch(wm.active, (on) => { if (!on) warmSoon() })
    }
    function warmSoon () {
      warmStop?.()
      warmStop = null
      clearTimeout(warmTimer)
      warmTimer = setTimeout(() => { whenIdle(() => { warmUp().catch(warmDown) }) }, WARM_AFTER_MS)
    }

    // woke: CheckedItem couldn't build the item's rows: the error box with the
    // item's text, never the previous item's rows (PR 1716).
    function buildError () {
      const it = item.value
      if (!it?.isOk()) return
      instant.value = null
      item.value = err({ name: 'item.parse_error', message: 'item.parse_error_help', rawText: it.value.rawText })
    }

    // woke: the instant check (InstantNinjaCard.vue): where the card sits, or null for the window.
    const instant = shallowRef<{ x: number, y: number } | null>(null)
    let trackFrom = { x: 0, y: 0 }
    const poeninja = usePoeninja()
    function instantCheck (it: ParsedItem): boolean {
      const cfg = props.config
      if (cfg.wokeNinjaFirst === false || cfg.wokeNinjaInstant === false) return false
      // An item the trade site dropped (PoE 1's old scarabs): the window, which says it's
      // retired, not a card promising live offers on a key.
      if (isRetiredItem(it, leagues.selectedId.value)) return false
      const q = exactDetailsId(it)
      if (!instantCardKind(it, q?.variant) || !leagues.selectedId.value) return false
      if (chaosOrbRow(it, poeninja.xchgRate.value) ?? (q && (poeninja.findPriceByQuery(q)?.chaos ?? 0) > 0)) return true
      // A divination card poe.ninja doesn't price yet (a new league) still gets the
      // card, for what its set gives; a search waits for Space (Guy, 2026-11-28).
      return it.info.namespace === 'DIVINATION_CARD' && poeninja.updatedAt.value != null
    }
    // A new card each check, so it measures itself and reports its area again.
    const instantKey = shallowRef(0)
    // A captured beast gets its Blood Altar recipes beside the check.
    const isBeast = computed(() => {
      const it = item.value
      return it != null && it.isOk() && it.value.info.namespace === 'CAPTURED_BEAST'
    })
    // woke: the overlay doesn't darken the game behind the card (OverlayWindow.vue), on the locked key too.
    watch(() => instant.value != null && props.config.wmWants === 'show', (on) => { instantCardShown.value = on }, { immediate: true })
    let instantText = ''
    let instantAt = 0
    function sendTrackArea (from: { x: number, y: number }, area: { x: number, y: number, width: number, height: number }) {
      MainProcess.sendEvent({
        name: 'OVERLAY->MAIN::track-area',
        payload: {
          holdKey: props.config.hotkeyHold,
          closeThreshold: 2.5 * rootFontPx() * uiZoom(),
          from,
          area,
          dpr: window.devicePixelRatio
        }
      })
    }
    // The mouse is tracked into the window (docked or where it was moved), everything in CSS pixels.
    function trackWindowArea (from: { x: number, y: number }) {
      const width = windowWidth()
      const screenX = ((from.x - window.screenX) > window.innerWidth / 2)
        ? (window.screenX + window.innerWidth) - wm.poePanelWidth.value - width
        : window.screenX + wm.poePanelWidth.value
      const placed = floating.value ? floatingArea(floating.value, screenSize()) : null
      const area = placed
        ? { ...placed, x: window.screenX + placed.x, y: window.screenY + placed.y }
        : { x: screenX, y: window.screenY, width, height: window.innerHeight }
      // woke: the related items beside the window count as the window, or moving onto
      // them hands the mouse back to the game and closes it. They sit on the screen's
      // middle side of it (clickPosition: 'inventory' puts them on the left).
      // Clipped short of where the item was checked, which stays the game's.
      const related = RELATED_REM * rootFontPx() * uiZoom()
      const clear = 2.5 * rootFontPx() * uiZoom()
      const leftSide = floating.value ? floating.value.side === 'inventory' : (from.x - window.screenX) > window.innerWidth / 2
      if (leftSide) {
        const edge = from.x < area.x ? Math.max(area.x - related, from.x + clear) : area.x - related
        const grow = Math.max(0, area.x - edge)
        area.x -= grow
        area.width += grow
      } else {
        const right = area.x + area.width
        const edge = from.x > right ? Math.min(right + related, from.x - clear) : right + related
        area.width += Math.max(0, edge - right)
      }
      sendTrackArea(from, area)
    }
    function instantPlaced (rect: DOMRect) {
      if (!Host.isElectron || advancedCheck.value || !rect.width || props.config.wmWants !== 'show') return
      sendTrackArea(trackFrom, { x: window.screenX + rect.x, y: window.screenY + rect.y, width: rect.width, height: rect.height })
    }
    // From the card to the window (live: with a search). The
    // mouse is tracked into the window now, or leaving the card would close it.
    // A click on the card already gave the overlay the mouse (and ended the
    // tracking), so only a key (Space) needs the window tracked from here.
    function openWindow (live: boolean, byKey = false) {
      liveCheck.value = live
      // woke: the small card opened into the window counts as a check there.
      if (instant.value != null) { countPriceCheck(); settleThenShow() }
      instant.value = null
      if (byKey && Host.isElectron && !advancedCheck.value) trackWindowArea(trackFrom)
    }

    function handleIdentification (identified: ParsedItem) {
      item.value = ok(identified)
    }
    // woke: a panel prices a version of the item it doesn't hold (a Viscera tier).
    provide<(other: ParsedItem) => void>('price-check-replace-item', (other) => { item.value = ok(other) })
    // woke: lets the price history fetch only while the window is on screen (WOKEPOET-922).
    provide('price-check-shown', computed(() => props.config.wmWants === 'show'))

    MainProcess.onEvent('MAIN->OVERLAY::hide-exclusive-widget', () => {
      // The mouse left the tracked window: a pinned one stays.
      if (pricePinned.value) return
      wm.hide(props.config.wmId)
    })

    watch(() => props.config.wmWants, (state) => {
      if (state === 'hide') {
        stopSettling()
        closeBrowser()
        // woke: hidden by any way, it's no longer pinned.
        setPinned(false)
      }
    })

    const leagues = useLeagues()
    // The rows need a league. A moment after it's known, so launch work goes first.
    if (leagues.selectedId.value) warmSoon()
    else warmStop = watch(() => leagues.selectedId.value, (id) => { if (id) warmSoon() })
    onUnmounted(() => { gone = true; warmStop?.(); clearTimeout(warmTimer) })
    // woke: the league's short name ("Conquerors"), the full one on hover.
    const title = computed(() => leagues.selectedId.value ? shortLeagueName(leagues.selectedId.value) : 'Awakened PoE Trade')
    const titleHint = computed(() => leagues.selectedId.value && title.value !== leagues.selectedId.value ? leagues.selectedId.value : undefined)
    const isBrowserShown = computed(() => props.config.wmFlags.includes('has-browser'))

    // woke: the tour waits for the 3rd check in the window, and goes once done.
    // Mounted only while the window shows and the tour can still show (2 checks at most).
    const tourMay = computed(() => {
      const h = AppConfig().woke?.hints
      return props.config.wmWants === 'show' && !isBrowserShown.value && instant.value == null && item.value?.isOk() === true &&
        !hintsOff() && !isHintDone(PRICE_CHECK_TOUR) && (h?.checks ?? 0) >= TOUR_AT_CHECK && (h?.shows?.[PRICE_CHECK_TOUR] ?? 0) < TOUR_SHOWS
    })
    const overlayKey = computed(() => AppConfig().overlayKey)
    const showCheckPos = computed(() => wm.active.value && props.config.showCursor)
    const isLeagueSelected = computed(() => Boolean(leagues.selectedId.value))
    // woke: a new league's item, before the item data has it.
    const newItem = computed(() => {
      const res = item.value
      if (!res?.isErr() || res.error.name !== 'item.unknown' || res.error.unsupported || AppConfig().language !== 'en') return null
      return newItemQuery(res.error.rawText)
    })

    // woke: the window can be dragged and resized. A saved position replaces
    // the docked spot, except beside the built-in browser, which needs the
    // rest of the screen.
    function screenSize () {
      return { w: wm.size.value.width, h: wm.size.value.height }
    }
    const floating = computed(() => {
      const pos = props.config.wokeWindow
      if (!pos || isBrowserShown.value) return null
      return floatingLayout(pos, screenSize(), windowWidth())
    })
    // While the edges are dragged the window shows its full saved height, so the
    // edge follows the mouse and the size saved is the one you see.
    const resizing = shallowRef(false)
    const windowStyle = computed(() => {
      if (isBrowserShown.value) return { width: `${windowWidth()}px` }
      const f = floating.value
      // A resized window's height is the most it grows to, so a check with no
      // results yet hugs its filters instead of a tall empty frame (Guy, 14 Dec).
      return {
        width: `${f ? f.width : windowWidth()}px`,
        height: (resizing.value && f?.height) ? `${f.height}px` : 'auto',
        maxHeight: f?.height ? `min(${f.height}px, 100%)` : '100%',
        alignSelf: 'flex-start'
      }
    })

    const windowEl = shallowRef<HTMLElement | null>(null)
    // woke: the divine rate makes way for the league's plaque when the two would touch.
    watch(windowEl, (el, _old, onCleanup) => {
      const bar = el?.querySelector<HTMLElement>('[data-price-title]')
      if (bar) onCleanup(watchTitleBar(bar))
    }, { flush: 'post' })

    // woke: pinned (WOKEPOET-1092, pick A). It stops hiding when the game takes
    // focus, and stops being the exclusive window, so your other panels and pins
    // stay up beside it while you play. See-through with the mouse off it, solid
    // on hover; resting the mouse on it takes the mouse, so its buttons work.
    const pinned = pricePinned
    // `at`: where the mouse is when unpinned by a click (screen px).
    function setPinned (on: boolean, at?: { x: number, y: number }) {
      if (pinned.value === on) return
      pinned.value = on
      props.config.wmFlags = pinFlags(props.config.wmFlags, on, isBrowserShown.value)
      if (on) {
        props.config.wmZorder = null
        // On top among the panels (show brings it to the top z-order).
        wm.show(props.config.wmId)
        return
      }
      props.config.wmZorder = 'exclusive'
      if (props.config.wmWants !== 'show') return
      const id = props.config.wmId
      // Another window took the screen meanwhile (Settings): only one exclusive window shows.
      const other = wm.widgets.value.some(w => w.wmId !== id && w.wmZorder === 'exclusive' && w.wmWants === 'show')
      if (other) {
        wm.hide(id)
      } else if (!wm.active.value) {
        // Unpinned with the game in front: by a click on the window, it goes once
        // the mouse leaves it, as a fresh check does; by the key, at once.
        if (at && Host.isElectron) trackWindowArea(at)
        else wm.hide(id)
      }
    }
    function togglePin (e?: MouseEvent) { setPinned(!pinned.value, e ? { x: e.screenX, y: e.screenY } : undefined) }
    const pinTitle = computed(() => {
      const key = props.config.wokePinKey
      return pinned.value
        ? 'Pinned: stays open while you play. Click to unpin'
        : `Pin: keep this check open while you go and buy${key ? ` (${key})` : ''}`
    })
    const rested = shallowRef(false)
    const pinHovered = useHoverZone(windowEl, {
      enabled: () => pinned.value && props.config.wmWants === 'show',
      activate: () => rested.value
    })
    let restTimer: ReturnType<typeof setTimeout> | null = null
    watch(pinHovered, (on) => {
      if (restTimer) { clearTimeout(restTimer); restTimer = null }
      if (!on) { rested.value = false; return }
      restTimer = setTimeout(() => { rested.value = true }, 250)
    })
    const pinFaded = computed(() => pinned.value && !wm.active.value && !pinHovered.value)

    // woke: the last check, to show again (pick C).
    watch(item, (it) => { hasLastCheck.value = !warming.value && it?.isOk() === true }, { immediate: true })
    // The price check key with no item under the mouse: the last check comes back
    // as you left it (its listings, travel marks and ticks), not a toast.
    MainProcess.onEvent('MAIN->CLIENT::item-text-failed', (e) => {
      if (!reopensOnMiss(e.target, hasLastCheck.value) || props.config.wmWants === 'show') return
      // The small card's spot is gone with the mouse: it comes back as the window.
      instant.value = null
      wm.show(props.config.wmId)
      // It comes back to be used, as the locked key's check (Alt+D): the overlay
      // takes the mouse and the window stays until closed or the game is clicked.
      // Tracked like a quick check, any mouse move closed it (Guy, 20 Dec).
      advancedCheck.value = true
      // The last check's tracking is stopped first, or it closes this one on the next move.
      if (Host.isElectron && !pinned.value) {
        Host.sendEvent({ name: 'OVERLAY->MAIN::stop-track-area', payload: undefined })
        Host.sendEvent({ name: 'OVERLAY->MAIN::woke-open-overlay', payload: undefined })
      }
    })
    // The optional pin key: pins or unpins the window, and brings the last check back pinned.
    MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
      if (e.target !== PRICE_PIN_TARGET) return
      if (props.config.wmWants !== 'show') {
        if (!hasLastCheck.value) return
        instant.value = null
        setPinned(true)
        wm.show(props.config.wmId)
        return
      }
      if (instant.value != null) openWindow(false)
      togglePin()
    })

    function trackMouse (onMove: (ev: MouseEvent) => void, onEnd?: () => void) {
      const restoreWebviews = releaseWebviewsForDrag()
      // The window losing focus mid-drag (Alt+Tab, the game taking over) can
      // swallow the mouseup: the drag ends there too.
      function onUp () {
        restoreWebviews()
        document.removeEventListener('mousemove', onMove)
        document.removeEventListener('mouseup', onUp)
        window.removeEventListener('blur', onUp)
        onEnd?.()
      }
      document.addEventListener('mousemove', onMove)
      document.addEventListener('mouseup', onUp)
      window.addEventListener('blur', onUp)
    }

    // By the title bar: its text still opens the league picker when clicked.
    function startMove (e: MouseEvent) {
      const el = windowEl.value
      const target = e.target as Element
      if (!el || e.button !== 0 || isBrowserShown.value || !target.closest('[data-price-title]')) return
      // Popovers render inside the title bar but aren't part of it.
      if (target.closest('[data-tippy-root]')) return
      const button = target.closest('button')
      if (button && !button.hasAttribute('data-price-title-text')) return
      e.preventDefault()

      // The window and the cards beside it (Uniques on this base, related cards)
      // move together: shifting only the window left the cards behind until the
      // drop, where they jumped to it. Not the whole full-screen check: shifting
      // that kept the window from reaching the screen edges in game (Guy, 22 Dec).
      // The cards' column sits under UI size zoom, which scales its shift, so
      // its shift is divided by it. It reads the shift from a variable on the
      // check, so a card drawn again mid-drag keeps it. The circle on the
      // checked item sits outside the window and stays on the item.
      const piece = pieceEl.value
      const zoom = uiZoom()
      const rect = el.getBoundingClientRect()
      const startPos = props.config.wokeWindow
      let dragged = false
      let last: MouseEvent | null = null
      let frame = 0
      let moved = startPos
      // While dragging, the window is only shifted on screen (CSS translate, at
      // most once a frame), and its spot is saved on release: saving it on every
      // mouse move laid the whole check out again each time. The shift is to the
      // spot that will be saved, with its limits, so nothing jumps on release.
      function place () {
        frame = 0
        if (!last) return
        const c = clampDrag(rect, last.clientX - e.clientX, last.clientY - e.clientY, window.innerWidth, window.innerHeight)
        const screen = screenSize()
        moved = movedPosition(startPos, rect, c.dx, c.dy, screen)
        const tx = moved.x / 100 * screen.w - rect.left
        const ty = moved.y / 100 * screen.h - rect.top
        el!.style.translate = `${tx}px ${ty}px`
        piece?.style.setProperty('--w-drag-side', `${tx / zoom}px ${ty / zoom}px`)
      }
      trackMouse((ev) => {
        if (!dragged && Math.hypot(ev.clientX - e.clientX, ev.clientY - e.clientY) < DRAG_START_PX) return
        dragged = true
        last = ev
        if (!frame) frame = requestAnimationFrame(place)
      }, () => {
        if (!dragged) return
        if (frame) cancelAnimationFrame(frame)
        place()
        props.config.wokeWindow = moved
        // The new spot is drawn on the same frame the shift goes.
        el.style.removeProperty('translate')
        piece?.style.removeProperty('--w-drag-side')
        swallowNextClick()
      })
    }

    function startResize (e: MouseEvent, x: boolean, y: boolean) {
      const el = windowEl.value
      if (!el || e.button !== 0) return
      e.preventDefault()
      const drawn = el.getBoundingClientRect()
      // A window hugging a short check is drawn below its saved height: size from
      // the saved height, or a sideways drag would save the short one.
      const savedH = floating.value?.height
      const height = Math.max(drawn.height, savedH ?? 0)
      const rect = { left: drawn.left, top: drawn.top, width: drawn.width, height, right: drawn.right, bottom: drawn.top + height }
      const startPos = props.config.wokeWindow
      resizing.value = true
      trackMouse((ev) => {
        const dw = x ? ev.clientX - e.clientX : null
        const dh = y ? ev.clientY - e.clientY : null
        props.config.wokeWindow = resizedPosition(startPos, rect, dw, dh, screenSize())
      }, () => { resizing.value = false; swallowNextClick() })
    }

    function dock () {
      props.config.wokeWindow = undefined
    }

    const clickPosition = computed(() => {
      if (isBrowserShown.value) {
        return 'inventory'
      } else if (floating.value) {
        return floating.value.side
      } else {
        return checkPosition.value.x > (window.screenX + window.innerWidth / 2)
          ? 'inventory'
          : 'stash'
          // or {chat, vendor, center of screen}
      }
    })

    watch(isBrowserShown, (isShown) => {
      if (isShown) {
        wm.setFlag(props.config.wmId, 'hide-on-blur', false)
        wm.setFlag(props.config.wmId, 'invisible-on-blur', true)
      } else {
        wm.setFlag(props.config.wmId, 'invisible-on-blur', false)
        // woke: a pinned window keeps staying open.
        wm.setFlag(props.config.wmId, 'hide-on-blur', !pricePinned.value)
      }
    })

    watch(leagues.error, (value) => {
      if (value === null) {
        closeBrowser()
      }
    })

    // woke: PoE mode closes on Esc; in a box being typed in, Esc only leaves the box.
    function onEsc (e: KeyboardEvent) {
      if (e.key !== 'Escape' || e.defaultPrevented) return
      const el = e.target as HTMLElement
      if (el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) {
        el.blur()
        return
      }
      closePriceCheck()
    }

    function closePriceCheck () {
      // woke: closing a pinned window unpins it, and it goes.
      if (pricePinned.value) {
        setPinned(false)
        wm.hide(props.config.wmId)
        if (Host.isElectron) Host.sendEvent({ name: 'OVERLAY->MAIN::focus-game', payload: undefined })
        return
      }
      if (isBrowserShown.value || !Host.isElectron) {
        wm.hide(props.config.wmId)
      } else {
        Host.sendEvent({ name: 'OVERLAY->MAIN::focus-game', payload: undefined })
      }
    }

    function openLeagueSelection () {
      const settings = wm.widgets.value.find(w => w.wmType === 'settings')!
      wm.setFlag(settings.wmId, `settings::widget=${props.config.wmId}`, true)
      wm.show(settings.wmId)
    }

    const iframeEl = shallowRef<HTMLIFrameElement | null>(null)

    function showBrowser (url: string) {
      wm.setFlag(props.config.wmId, 'has-browser', true)
      nextTick(() => {
        iframeEl.value!.src = url
      })
    }

    function closeBrowser () {
      wm.setFlag(props.config.wmId, 'has-browser', false)
    }

    provide<(url: string) => void>('builtin-browser', showBrowser)

    const { t } = useI18n()

    // woke: the checked item in Craft (gear and jewels; not maps, gems or currency).
    const craftText = computed(() => {
      const it = item.value
      return it && it.isOk() && craftOn() && craftsCopy(it.value.rawText) ? it.value.rawText : null
    })
    const craftTitle = computed(() => {
      const key = craftKey()
      return `Craft this item: try currency on it${key ? ` (${key} on an item in game)` : ''}`
    })
    function craftIt (e: MouseEvent) {
      if (craftText.value) openCraft(craftText.value, { x: e.screenX, y: e.screenY })
    }

    return {
      pieceEl,
      settling,
      buildError,
      craftText,
      craftTitle,
      craftIt,
      poeOn,
      onEsc,
      t,
      clickPosition,
      // woke: a family row price checks its item where this check was.
      checkRelated (input: { clipboard: string, item?: ParsedItem }) {
        dispatchPriceCheck(input, checkPosition.value)
      },
      isBrowserShown,
      iframeEl,
      floating,
      windowStyle,
      windowEl,
      startMove,
      startResize,
      dock,
      closePriceCheck,
      pinned,
      pinFaded,
      pinTitle,
      togglePin,
      PINNED_OPACITY,
      title,
      titleHint,
      showCheckPos,
      checkPosition,
      item,
      advancedCheck,
      liveCheck,
      instant,
      instantKey,
      tourMay,
      isBeast,
      instantPlaced,
      openWindow,
      handleIdentification,
      overlayKey,
      isLeagueSelected,
      openLeagueSelection,
      newItem,
      questName,
      questGame,
      warming,
      warmDraw,
      warmed,
      leagues
    }
  }
})
</script>

<style module>
.movable :global([data-price-title-text]) { cursor: move; }
.edgeX, .edgeY, .corner { position: absolute; z-index: 2; }
.zoomed { zoom: var(--w-ui-size, 1); }
/* The warm-up (warmUp): laid out over the widget's display: none, never seen or clicked. */
.warmDraw { display: flex !important; opacity: 0 !important; }
.warmDraw, .warmDraw * { visibility: hidden !important; pointer-events: none !important; }
/* Mid-drag shift of the side cards (startMove). */
.dragSide { translate: var(--w-drag-side, none); }
.pin { opacity: .6; }
.pin:hover { opacity: 1; }
.pin[data-on] { opacity: 1; color: var(--w-accent, #e3b75f); }
/* Under the instant card, close to it. */
.zoomed.instantSide { margin-top: 0; display: flex; flex-direction: column; zoom: calc(var(--w-ui-size, 1) * var(--w-instant-scale, 1)); }
.zoomed.instantSide > * { flex-shrink: 0; }
.instantVerdict { display: flex; }
.instantVerdict > * { margin-left: 0; }
.edgeX { top: 8px; bottom: 8px; right: 0; width: 5px; cursor: ew-resize; }
.edgeY { left: 8px; right: 8px; bottom: 0; height: 5px; cursor: ns-resize; }
.corner { right: 0; bottom: 0; width: 12px; height: 12px; cursor: nwse-resize; }
</style>
