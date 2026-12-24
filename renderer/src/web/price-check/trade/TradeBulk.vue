<template>
  <div v-if="!error" class="layout-column min-h-0" style="height: auto;">
    <!-- woke: only for what Faustus's Currency Exchange trades, as in TradeListing (maps aren't). -->
    <div v-if="item.info.exchangeable" :class="$style.legacyMessage">
      {{ t(':legacy_bulk_xchg_msg') }}
    </div>
    <div class="w-pc-toolbar mb-1 flex pl-2 justify-between items-baseline" style="min-height: 1.375rem;">
      <div class="w-pc-matched flex items-center flex-wrap text-gray-500">
        <span v-if="!result" class="text-gray-600">...</span>
        <!-- woke: which currency's offers show, each with how many there are. -->
        <div v-else :class="$style.seg" role="group" aria-label="Offers in">
          <!-- PoE 2 adds Exalted, first and the default. -->
          <button v-for="c in sides" :key="c" type="button" :class="{ [$style.segOn]: selectedCurr === c }" :aria-pressed="selectedCurr === c" :data-bulk-side="c"
            :title="`Offers asking ${CURR_WHAT[c]}: ${result[c].listed.value?.total ?? 'not searched yet, click to search'}`"
            :disabled="!result.asked.includes(c) && !result[c].listed.value" @click="pickCurr(c)">
            <img :src="coinSrc(CURR_COIN[c])" :class="$style.segIcon" alt="">{{ CURR_LABEL[c] }} <b>{{ result[c].listed.value?.total ?? '?' }}</b>
          </button>
        </div>
        <span v-if="result" class="ml-1"><online-filter :filters="filters" api="bulk" /></span>
        <!-- woke: the price check's own chips (a map's Exchange), there while it loads too. -->
        <span class="ml-1"><slot name="chips" /></span>
      </div>
      <trade-links v-if="result"
        :get-link="makeTradeLink" :suggest-name="() => item.info.name" />
    </div>
    <no-answer v-if="noAnswer" @again="execSearch">
      <button type="button" class="w-pc-bulk" @click="openTradeLink">{{ t('Browser') }}</button>
    </no-answer>
    <slow-answer v-else :asked="unanswered" :again="again" />
    <!-- woke: PoE 2's trade site has almost no online bulk sellers. -->
    <div v-if="thinNote" class="px-2 mb-1 text-gray-400" data-bulk-thin>{{ thinNote }}</div>
    <div class="w-pc-scroll layout-column overflow-y-auto overflow-x-hidden">
      <table class="w-pc-table w-full" :class="$style.offers">
        <thead>
          <tr class="text-left">
            <th :class="$style.tableHeading"><div class="px-2">Each</div></th>
            <th :class="$style.tableHeading" class="text-right"><div class="px-2">Stock</div></th>
            <!-- What a Whisper did shows here for a moment: a line of its own would move the rows under the mouse. -->
            <th :class="[$style.tableHeading, $style.sellerCell]" class="w-full" colspan="2"><div v-if="whisperNote" class="px-2 truncate" :title="whisperNote" data-bulk-whispered>{{ whisperNote }}</div><div v-else class="px-2">Seller</div></th>
            <th :class="$style.tableHeading" class="text-right"><div class="px-2" title="When the offer was listed. Green: under an hour. Yellow: over a day. Red: over a week.">Listed</div></th>
          </tr>
        </thead>
        <tbody>
          <template v-if="tableLoading">
            <tr v-for="i in SKELETON_ROWS" :key="i">
              <td colspan="100" class="px-2"><span class="w-pc-skel" :style="{ width: 30 + ((i * 17) % 45) + '%' }" /></td>
            </tr>
          </template>
          <tr v-else-if="selectedFailed">
            <td colspan="100" class="px-2 py-1" data-testid="bulk-side-failed">{{ selectedUnanswered ? NO_ANSWER : "These offers didn't load" }}. <button class="btn" @click="retrySide">Try again</button></td>
          </tr>
          <template v-else>
            <template v-for="r in rows" :key="r.id">
              <tr v-if="'marketRatio' in r" :class="$style.marketRatioRow">
                <td class="px-2 whitespace-nowrap">{{ each(r) }}<img :src="unitIcon" :alt="unitName" :class="$style.unitIcon"></td>
                <td colspan="4" class="px-2 text-gray-400">{{ t(':market_ratio') }}</td>
              </tr>
              <tr v-else data-bulk-offer>
                <td class="px-2 whitespace-nowrap" :title="r.itemAmount !== 1 ? `Sold by ${amount(r.itemAmount)}, for ${amount(r.exchangeAmount)} ${unitName}` : undefined"><span data-testid="bulk-each">{{ each(r) }}<img :src="unitIcon" :alt="unitName" :title="unitName" :class="$style.unitIcon"></span></td>
                <td class="px-2 text-right">{{ r.stock }}</td>
                <td class="px-2" :class="$style.sellerCell">
                  <div :class="$style.seller">
                    <span v-if="r.isMine" class="w-pc-you">{{ t('You') }}</span>
                    <span v-else :class="$style.name" :title="sellerName(r)">{{ sellerName(r) }}</span>
                    <span v-if="r.accountStatus !== 'online'" :class="[$style.status, $style[r.accountStatus]]">{{ r.accountStatus === 'afk' ? 'AFK' : 'offline' }}</span>
                  </div>
                </td>
                <td class="px-2 text-right whitespace-nowrap">
                  <!-- Pick how many from this seller and whisper them, right on the row. -->
                  <template v-if="canWhisper(r)">
                    <input type="number" :class="$style.amountBox" :min="r.itemAmount" :step="r.itemAmount" :max="maxItems(r)"
                      :value="amountFor(r)" data-bulk-amount :aria-label="`How many from ${sellerName(r)}`"
                      :title="`How many from ${sellerName(r)}: up to ${maxItems(r)}`"
                      @change="setAmount(r, $event.target as HTMLInputElement)">
                    <button type="button" :class="$style.whisperBtn" data-bulk-whisper
                      :title="`Whisper: ${whisperText(r)}`" @click="whisper(r)">Whisper</button>
                  </template>
                </td>
                <td class="px-2 w-pc-age" :class="ageClass(ageOf(r))" :title="r.relativeDate">{{ ageOf(r) == null ? r.relativeDate : shortAge(ageOf(r)!) }}</td>
              </tr>
            </template>
          </template>
        </tbody>
      </table>
    </div>
  </div>
  <ui-error-box class="mb-2" v-else>
    <template #name>{{ t(':error') }}</template>
    <p v-if="rateLimited">The trade site is limiting requests. Searching again too soon makes the wait longer.</p>
    <p v-else-if="error.includes('JSON')">{{ t('app.leagues_failed_help') }}</p>
    <p v-else>Error: {{ error }}</p>
    <template #actions>
      <button class="btn" :disabled="retryIn > 0" @click="execSearch">{{ t('Retry') }}<template v-if="retryIn > 0"> ({{ retryIn }}s)</template></button>
      <button class="btn" @click="openTradeLink">{{ t('Browser') }}</button>
      <slot name="error-actions" />
    </template>
  </ui-error-box>
</template>

<script lang="ts">
import { defineComponent, PropType, computed, watch, ComputedRef, Ref, shallowRef, shallowReactive, reactive, inject, readonly, onUnmounted } from 'vue'
import { coinSrc } from '@/web/woke/ui/coins'
import { useI18nNs } from '@/web/i18n'
import UiErrorBox from '@/web/ui/UiErrorBox.vue'
import { BulkSearch, execBulkSearch, createTradeRequest, PricingResult, bulkWhisper } from './pathofexile-bulk'
import { MainProcess } from '@/web/background/IPC'
import { getTradeEndpoint } from './common'
import { tradeSitePath } from './poe2-trade'
import { AppConfig } from '@/web/Config'
import { usePoeninja } from '@/web/background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import { getDetailsId, exactDetailsId } from '../trends/getDetailsId'
import { ItemFilters } from '../filters/interfaces'
import { ParsedItem } from '@/parser'
import { PriceCheckWidget } from '@/web/overlay/interfaces'
import { artificialSlowdown } from './artificial-slowdown'
import { useRetryCountdown } from './retry-countdown'
import { AskAgain } from './ask-again'
import { NO_ANSWER, isNoAnswer } from './ask-site'
import NoAnswer from './NoAnswer.vue'
import OnlineFilter from './OnlineFilter.vue'
import SlowAnswer from './SlowAnswer.vue'
import { thinExchangeNote } from './thin-exchange'
import TradeLinks from './TradeLinks.vue'
import { CURR_LABEL, CURR_TAG, CURR_WHAT, bulkAmount, bulkHave, bulkSides, buyable, cheapestFirst, cheapestSide, defaultBulkCurr, dropJunkAsks, ninjaRatio, type BulkCurr } from '@/web/woke/price-insight/bulk-sides'
import { isPoe2Data } from '@/assets/data'
import type { CoinUnit } from '@/web/woke/ui/coins'

const CURR_COIN: Record<BulkCurr, CoinUnit> = { xchgChaos: 'chaos', xchgStable: 'div', xchgExalt: 'ex' }
import { chaosOrbRow } from '@/web/woke/price-insight/ninja-first'
import { ageTone, shortAge } from '@/web/woke/price-insight/listing-rows'
import '@/web/woke/price-insight/price-table.css'

const slowdown = artificialSlowdown(900)
const SKELETON_ROWS = 8

function useBulkApi () {
  type BulkSide = {
    listed: Ref<BulkSearch | null>
    listedLazy: ComputedRef<readonly PricingResult[]>
    /** Loads this side if it isn't yet: only from a click, never by itself. */
    load: () => void
    failed: Ref<boolean>
    /** It failed because the trade site never answered. */
    unanswered: Ref<boolean>
    /** This side's own search is running. */
    loading: Ref<boolean>
    again: AskAgain
  }
  type BulkSearchExtended = Record<BulkCurr, BulkSide> & {
    /** The first search asked for more than one currency (not a Chaos or Divine Orb). */
    both: boolean
    /** The sides a search can ask for: not the item's own currency. */
    asked: BulkCurr[]
  }

  let searchId = 0
  const error = shallowRef<string | null>(null)
  // The trade site never answered: the player says when to ask again.
  const noAnswer = shallowRef(false)
  // Each search has its own: a press never asks again for an item moved on from.
  const again = shallowRef(new AskAgain())
  const result = shallowRef<BulkSearchExtended | null>(null)

  async function search (item: ParsedItem, filters: ItemFilters) {
    searchId += 1
    const _searchId = searchId
    try {
      error.value = null
      noAnswer.value = false
      again.value = new AskAgain()
      result.value = null

      // override, because at league start many players set wrong price, and this breaks optimistic search
      // woke: PoE 2 asks exalts too (bulk-sides.ts).
      const have = bulkHave(item.info.refName, isPoe2Data())

      // woke: a search still waiting its turn when another item is checked isn't sent.
      const optimisticSearch = await execBulkSearch(
        item, filters, have, { accountName: AppConfig().accountName, again: again.value, isCurrent: () => _searchId === searchId })
      if (_searchId === searchId) {
        result.value = {
          xchgStable: getResultsByHave(item, filters, optimisticSearch, 'divine'),
          xchgChaos: getResultsByHave(item, filters, optimisticSearch, 'chaos'),
          xchgExalt: getResultsByHave(item, filters, optimisticSearch, 'exalted'),
          both: have.length > 1,
          asked: (Object.keys(CURR_TAG) as BulkCurr[]).filter(c => have.includes(CURR_TAG[c]))
        }
      }
    } catch (err) {
      // woke: a search that's been replaced has nothing to say.
      if (_searchId !== searchId) return
      if (isNoAnswer(err)) noAnswer.value = true
      else error.value = (err as Error).message
    }
  }

  function getResultsByHave (
    item: ParsedItem,
    filters: ItemFilters,
    preloaded: Array<BulkSearch | null>,
    have: 'divine' | 'chaos' | 'exalted'
  ) {
    const _result = shallowRef(
      preloaded.some(res => res?.haveTag === have)
        ? shallowReactive(preloaded.find(res => res?.haveTag === have)!)
        : null)
    const items = shallowRef<PricingResult[]>(_result.value?.listed ?? [])
    const failed = shallowRef(false)
    const unanswered = shallowRef(false)
    const sideAgain = new AskAgain()
    const loading = shallowRef(false)

    // woke: a side the first search held back loads only when the player picks it:
    // the price check never spends a trade search of its own accord.
    function load () {
      if (loading.value || _result.value != null) return
      loading.value = true
      failed.value = false
      // A newer search replaces this one's results, so this has nothing to add.
      const _searchId = searchId
      ;(async function () {
        try {
          const found = (await execBulkSearch(
            item, filters, [have], { accountName: AppConfig().accountName, again: sideAgain, isCurrent: () => _searchId === searchId }))[0]!
          if (_searchId !== searchId) return
          _result.value = shallowReactive(found)
          items.value = _result.value.listed
          // The first search's count for the other side was a guess: it's
          // everything that search found less this side. (With three sides, as
          // in PoE 2, how the rest splits isn't known, so the guesses stay.)
          const others = result.value!.asked.filter(c => CURR_TAG[c] !== have)
          const otherHave = others.length === 1 ? result.value![others[0]].listed.value : null
          if (otherHave && result.value!.both) otherHave.total = Math.max(0, otherHave.queryTotal - found.total)
        } catch (err) {
          if (_searchId !== searchId) return
          // The side shows it failed and a click retries.
          failed.value = true
          unanswered.value = isNoAnswer(err)
          // The offers of the other sides stay.
          if (!unanswered.value) error.value = (err as Error).message
        } finally {
          loading.value = false
        }
      })()
    }

    const listedLazy = computed(() => items.value)

    return { listed: _result, listedLazy, load, failed, unanswered, loading, again: sideAgain }
  }

  // woke: an exchange view closed while its search waits its turn sends nothing.
  function cancel () { searchId += 1 }

  return { error, noAnswer, again, result, search, cancel }
}

interface MarketRatio extends Pick<PricingResult, 'exchangeAmount' | 'itemAmount'> {
  id: 'market-ratio'
  marketRatio: true
}

function useMarketRatioFinder () {
  type MarketRatioMap = Partial<Record<BulkCurr, MarketRatio>>

  const { selected: defaultLeague } = useLeagues()
  const { findPriceByQuery, xchgRate, exaltRateRaw: exaltRate } = usePoeninja()
  const marketRatio = shallowRef<MarketRatioMap>({})

  function find (item: ParsedItem, filters: ItemFilters): void {
    marketRatio.value = {}

    if (filters.trade.league !== defaultLeague.value?.id) return

    const detailsId = getDetailsId(item)
    const priceEntry = detailsId && findPriceByQuery(detailsId)
    if (!priceEntry) return

    const out: MarketRatioMap = {}
    const ratio = (each: number, curr: BulkCurr): MarketRatio => ({ id: 'market-ratio', marketRatio: true, ...ninjaRatio(each, curr) })
    // Chaos (and PoE 2's exalts) only for what's under about a divine.
    if (priceEntry.chaos < ((xchgRate.value || 9999) * 1.06)) {
      out.xchgChaos = ratio(priceEntry.chaos, 'xchgChaos')
      if (isPoe2Data() && exaltRate.value) out.xchgExalt = ratio(priceEntry.chaos / exaltRate.value, 'xchgExalt')
    }
    if (xchgRate.value !== undefined) out.xchgStable = ratio(priceEntry.chaos / xchgRate.value, 'xchgStable')

    marketRatio.value = out
  }

  return { marketRatio: readonly(marketRatio), find }
}

export default defineComponent({
  components: { NoAnswer, OnlineFilter, SlowAnswer, TradeLinks, UiErrorBox },
  emits: ['reset'],
  props: {
    filters: {
      type: Object as PropType<ItemFilters>,
      required: true
    },
    item: {
      type: Object as PropType<ParsedItem>,
      required: true
    }
  },
  setup (props, ctx) {
    const widget = computed(() => AppConfig<PriceCheckWidget>('price-check')!)
    const { error, noAnswer, again: searchAgain, result, search, cancel } = useBulkApi()
    onUnmounted(cancel)
    const { retryIn, rateLimited } = useRetryCountdown(error)
    const { marketRatio, find: findMarketRatio } = useMarketRatioFinder()

    const showBrowser = inject<(url: string) => void>('builtin-browser')!

    const poe2 = isPoe2Data()
    const sides = bulkSides(poe2)
    const selectedCurr = shallowRef<BulkCurr>(defaultBulkCurr(poe2))
    // woke: poe.ninja's price in a side's currency, to drop junk asks (768).
    const poeninja = usePoeninja()
    const { selected: selectedLeague } = useLeagues()
    // One of a side's currency in chaos (unknown: undefined).
    function currInChaos (curr: BulkCurr): number | undefined {
      return curr === 'xchgChaos' ? 1 : curr === 'xchgStable' ? poeninja.xchgRate.value : poeninja.exaltRateRaw.value
    }
    function ninjaIn (curr: BulkCurr): number | null {
      if (props.filters.trade.league !== selectedLeague.value?.id) return null
      const q = exactDetailsId(props.item)
      const chaos = (chaosOrbRow(props.item, poeninja.xchgRate.value) ?? (q ? poeninja.findPriceByQuery(q) : null))?.chaos
      if (!chaos) return null
      const rate = currInChaos(curr)
      return rate ? chaos / rate : null
    }
    // A side's offers without the stray notes far over poe.ninja.
    const sideOffers = (curr: BulkCurr, listed: readonly PricingResult[]) => dropJunkAsks(listed, ninjaIn(curr))
    // woke: once you pick a currency, the price comparison leaves it alone.
    let userPicked = false
    function pickCurr (curr: BulkCurr) {
      userPicked = true
      selectedCurr.value = curr
      result.value?.[curr].load()
    }

    watch(() => props.item, (item) => {
      slowdown.reset(item)
    }, { immediate: true })

    const listedNow = computed<readonly PricingResult[]>(() => {
      if (!slowdown.isReady.value || !result.value) return []
      return cheapestFirst(sideOffers(selectedCurr.value, result.value[selectedCurr.value].listedLazy.value))
    })

    // One row per offer, cheapest first, poe.ninja's price slotted in where it falls.
    const rows = computed<Array<PricingResult | MarketRatio>>(() => {
      const out: Array<PricingResult | MarketRatio> = [...listedNow.value]
      const ratio = marketRatio.value[selectedCurr.value]
      if (ratio) {
        const unit = ratio.exchangeAmount / ratio.itemAmount
        const at = out.findIndex(r => r.exchangeAmount / r.itemAmount >= unit)
        out.splice(at === -1 ? out.length : at, 0, ratio)
      }
      return out
    })

    // Each seller's amount: one lot; typed amounts stay until the next search.
    const typed = reactive(new Map<string, number>())
    watch(result, () => { typed.clear() })
    const maxItems = (r: PricingResult) => Math.floor(r.stock / r.itemAmount) * r.itemAmount
    const amountFor = (r: PricingResult) => typed.get(r.id) ?? r.itemAmount
    // Snapped to the seller's lot size and their stock, and shown as snapped: the box says what Whisper asks for.
    function setAmount (r: PricingResult, input: HTMLInputElement) {
      const n = input.valueAsNumber
      if (Number.isFinite(n) && n >= 1) {
        typed.set(r.id, Math.min(maxItems(r), Math.ceil(n / r.itemAmount) * r.itemAmount))
      }
      input.value = String(amountFor(r))
    }
    // Lots: the seller's own lot size, enough for the amount, never more than their stock.
    const lotsFor = (r: PricingResult) =>
      Math.max(1, Math.min(Math.ceil(amountFor(r) / r.itemAmount), Math.floor(r.stock / r.itemAmount)))
    const whisperText = (r: PricingResult) => bulkWhisper(r, lotsFor(r)) ?? ''
    // Not yours, and a seller with at least one lot in stock.
    const canWhisper = (r: PricingResult) => buyable(r) && !!r.whisper
    const sellerName = (r: PricingResult) => widget.value.showSeller === 'account' ? r.accountName : r.ign
    const whisperNote = shallowRef('')
    const showNote = (note: string) => {
      whisperNote.value = note
      setTimeout(() => { if (whisperNote.value === note) whisperNote.value = '' }, 3000)
    }
    let lastWhisper = ''
    function send (r: PricingResult, text: string) {
      lastWhisper = text
      MainProcess.sendEvent({ name: 'CLIENT->MAIN::user-action', payload: { action: 'paste-in-chat', text, immediate: true } })
      showNote(`Whispered ${r.ign}`)
    }
    function whisper (r: PricingResult) {
      const text = whisperText(r)
      if (text) send(r, text)
    }
    // The game didn't have focus, so the whisper never went out.
    const chatDropped = MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
      if (topic !== 'chat-dropped' || !lastWhisper || (data as { text?: string }).text !== lastWhisper) return
      lastWhisper = ''
      showNote("Not sent: the game wasn't in front. Click again")
    })
    onUnmounted(() => { chatDropped.abort() })

    // woke: real rows only once loaded, with placeholder rows until then.
    // Placeholder rows only while the shown side's own search runs, never for a side nobody asked to load.
    const tableLoading = computed(() => {
      if (!slowdown.isReady.value) return true
      if (!result.value) return !noAnswer.value
      const side = result.value[selectedCurr.value]
      return side.listed.value == null && !side.failed.value && side.loading.value
    })

    // What the trade site is taking its time over: the search, or the shown side's own.
    const sideLoading = computed(() => {
      const side = result.value?.[selectedCurr.value]
      return side?.loading.value ? side : null
    })
    const unanswered = computed(() => result.value ? sideLoading.value : props.item)

    watch(result, () => {
      userPicked = false
    })
    // The first search is all there is to compare: a side it held back loads only on a click.
    watch(() => result.value
      ? cheapestSide(sides.filter(c => result.value!.asked.includes(c)).map(c => {
          const listed = result.value![c].listed.value
          return { curr: c, offers: listed ? sideOffers(c, listed.listed) : null, total: listed?.total ?? null, inChaos: currInChaos(c) }
        }), props.item.stackSize?.value)
      : null,
    (cheapest) => {
      if (cheapest && !userPicked) selectedCurr.value = cheapest
    }, { immediate: true })

    function makeTradeLink (_have?: string[]) {
      const have = _have ?? [CURR_TAG[selectedCurr.value]]
      const httpPostBody = createTradeRequest(props.filters, props.item, have)
      const httpGetQuery = { exchange: httpPostBody.query }
      return `https://${getTradeEndpoint()}${tradeSitePath('exchange', props.filters.trade.league)}?q=${JSON.stringify(httpGetQuery)}`
    }

    const { t } = useI18nNs('trade_result')

    return {
      coinSrc,
      t,
      // woke: a listing's age, for its colour and the short time beside it.
      ageOf: (r: PricingResult) => {
        const at = r.indexedAt ? Date.parse(r.indexedAt) : NaN
        return Number.isNaN(at) ? null : Math.max(0, Date.now() - at)
      },
      shortAge,
      whisperNote,
      whisperText,
      canWhisper,
      whisper,
      thinNote: computed(() => tableLoading.value || !result.value || result.value[selectedCurr.value].failed.value ? null : thinExchangeNote(listedNow.value, { poe2: isPoe2Data(), offline: !!props.filters.trade.offline })),
      rows,
      maxItems,
      amountFor,
      setAmount,
      sellerName,
      amount: bulkAmount,
      each: (r: { exchangeAmount: number, itemAmount: number }) => bulkAmount(r.exchangeAmount / r.itemAmount),
      ageClass: (ms: number | null) => { const tone = ageTone(ms); return tone ? `w-pc-age-${tone}` : undefined },
      // woke: every price says its currency.
      unitIcon: computed(() => coinSrc(CURR_COIN[selectedCurr.value])),
      unitName: computed(() => CURR_TAG[selectedCurr.value]),
      sides,
      CURR_LABEL,
      CURR_WHAT,
      CURR_COIN,
      pickCurr,
      selectedFailed: computed(() => result.value?.[selectedCurr.value].failed.value === true && !result.value[selectedCurr.value].listed.value),
      retrySide: () => result.value?.[selectedCurr.value].load(),
      selectedUnanswered: computed(() => result.value?.[selectedCurr.value].unanswered.value === true),
      NO_ANSWER,
      noAnswer,
      unanswered,
      again: computed(() => sideLoading.value?.again ?? searchAgain.value),
      error,
      retryIn,
      rateLimited,
      result,
      tableLoading,
      SKELETON_ROWS,
      selectedCurr,
      execSearch: () => {
        search(props.item, props.filters)
        findMarketRatio(props.item, props.filters)
      },
      showSeller: computed(() => widget.value.showSeller),
      makeTradeLink,
      openTradeLink () {
        showBrowser(makeTradeLink(['mirror']))
        ctx.emit('reset')
      }
    }
  }
})
</script>

<style lang="postcss" module>
.tableHeading {
  @apply sticky top-0;
  @apply bg-gray-800;
  @apply p-0 m-0;
  white-space: nowrap;

  & > div {
    @apply border-b border-gray-700;
  }
}

/* Chaos | Divine: which currency's offers show. */
.seg {
  display: inline-flex;
  border: 1px solid var(--w-line, theme('colors.gray.700'));
  border-radius: var(--w-r-sm, 3px);
  overflow: hidden;

  & button {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    padding: 0 7px;
    color: var(--w-dim, theme('colors.gray.500'));
    background: transparent;
    font-size: var(--w-fs-sm, 12px);
  }
  & button:hover:not(:disabled) { color: var(--w-fg, theme('colors.gray.200')); }
  & button:disabled { opacity: .5; }
  & button b { font-weight: 600; font-variant-numeric: tabular-nums; }
}
.segOn {
  background: var(--w-chip-ground, rgba(255, 255, 255, .06)) !important;
  color: var(--w-gold-hi, var(--w-fg, theme('colors.gray.100'))) !important;
}
.segIcon { width: 1.125rem; height: 1.125rem; margin: -2px 0; }

.offers { font-variant-numeric: tabular-nums; }
/* Takes what's left of the row: a long name ends in "…", never widens the table. */
.sellerCell { max-width: 0; }
.seller { display: flex; align-items: baseline; white-space: nowrap; }
.name { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
.status {
  margin-left: 4px;
  font-size: var(--w-fs-xs, 11px);
  &.afk { color: var(--w-warn); }
  &.offline { color: var(--w-down); }
}
.amountBox {
  width: 3.5em; padding: 0 3px; text-align: right; font-variant-numeric: tabular-nums;
  margin-right: 4px;
  border: 1px solid var(--w-line-strong); border-radius: 3px; background: transparent; color: inherit;
}
.whisperBtn {
  padding: 0 6px;
  border: 1px solid var(--w-line-strong);
  border-radius: 3px;
  color: var(--w-gold-hi, var(--w-accent, theme('colors.yellow.300')));
  background: transparent;
  font-size: var(--w-fs-xs, 11px);
}
.whisperBtn:hover { border-color: var(--w-gold, theme('colors.yellow.500')); }

.unitIcon {
  display: inline-block;
  width: 1.125em;
  height: 1.125em;
  margin-left: 0.125em;
  vertical-align: -0.2em;
}

.legacyMessage {
  @apply mb-2;
  font-family: var(--w-body);
  font-size: calc(12px * var(--w-text-scale, 1));
  color: var(--w-dim);
}

.marketRatioRow {
  background: var(--w-pc-raise, theme('colors.gray.700')) !important;
  outline: 1px solid theme('colors.gray.600');
  outline-offset: -1px;
}
</style>
