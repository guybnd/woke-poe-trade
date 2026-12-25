<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <!-- While you play: an icon with a badge for open offers that peeks when
         one arrives (A1); resting on it opens the offers with buttons (B1). -->
    <DockItem :menu="dockMenu" :wake="sellCount" ref="dockRef" id="trade" title="Trades" :show="shown.length > 0 || lingering"
      :badge="unseenMark ? '!' : (sellCount || null)" :tone="unseenMark ? 'warn' : anyInArea ? 'up' : 'accent'" :led="book.afk ? 'warn' : null" :wm-id="config.wmId"
      card-width="23rem" @open-change="onCard">
      <template #card>
        <div v-if="book.afk" class="text-xs" style="padding: 2px var(--w-pad); color: var(--w-warn);">You're AFK: buyers get your autoreply.</div>
        <OfferRow v-for="o in shown" :key="o.id" :offer="o" :expanded="o.id === expandedId" :now="now" :row-style="rowStyle"
          :step-key="o.id === frontId ? config.stepHotkey : null" :key-room="!!config.stepHotkey" :value="valueText(o)" :delta="deltaOf(o)" :art="artFor(o)" :unsent="unsent.get(o.id)?.text"
          @expand="expand(o)" @reply="reply(o, $event)" @traded="traded(o)" @dismiss="dismissOffer(o)" @reopen="reopenOffer(o)" @remove="removeOffer(o)" />
        <OfferHistory :offers="older" :open="historyOpen" :now="now" :row-style="rowStyle" :art-for="artFor"
          @toggle="toggleHistory" @reopen="reopenOffer" @remove="removeOffer" />
        <!-- tr-hints: with a key set, the top offer's lit button carries it; with
             none, a keyboard chip opens Settings (its sentence is the hover). -->
        <div v-if="!config.stepHotkey && !tipClosed('trade-step-key')" :class="$style.hint" data-tip="trade-step-key">
          <button type="button" class="w-chip" data-open-settings :title="SET_KEY_TIP" @click="openSettingsPage(wm, 'Trades')"><i class="far fa-keyboard" /> set key</button>
          <button type="button" :class="$style.hintClose" title="Don't show this again" aria-label="Don't show this again" @click="closeTip('trade-step-key')"><i class="fas fa-times" /></button>
        </div>
      </template>
    </DockItem>

    <WPanel ref="panel" :title="config.wmTitle || 'Trades'" :icon="panelIcon" width="26rem" max-height="70vh" :hotkey="config.stepHotkey">
      <template v-if="log.error.value" #banner>
        <WBanner>Couldn't read the sales log: {{ log.error.value }}
          <template #actions><WButton size="sm" @click="log.load(true)">Retry</WButton></template>
        </WBanner>
      </template>
      <template #tabs>
        <WTabs v-model="config.tab" :options="tabOptions" />
      </template>

      <template v-if="config.tab === 'offers'">
        <WEmpty v-if="!shown.length" :art="{ currency: 'divine' }" data-empty="offers" title="Trade whispers you get (and send) show up here and in the trade icon while you play.">
          No open offers
          <template v-if="!config.stepHotkey" #actions>
            <WButton size="sm" data-open-settings @click="openSettingsPage(wm, 'Trades')"><i class="far fa-keyboard" /> Set next-step key</WButton>
          </template>
        </WEmpty>
        <OfferRow v-for="o in shown" :key="o.id" :offer="o" :expanded="o.id === expandedId" :now="now" :row-style="rowStyle"
          :step-key="o.id === frontId ? config.stepHotkey : null" :key-room="!!config.stepHotkey" :value="valueText(o)" :delta="deltaOf(o)" :art="artFor(o)" :unsent="unsent.get(o.id)?.text"
          @expand="expand(o)" @reply="reply(o, $event)" @traded="traded(o)" @dismiss="dismissOffer(o)" @reopen="reopenOffer(o)" @remove="removeOffer(o)" />
        <OfferHistory :offers="older" :open="historyOpen" :now="now" :row-style="rowStyle" :art-for="artFor"
          @toggle="toggleHistory" @reopen="reopenOffer" @remove="removeOffer" />
      </template>

      <template v-else>
        <!-- tr-log: the totals as labelled cells, a head per day with its net, art on rows. -->
        <div :class="$style.totals">
          <WStatStrip :cells="statCells">
            <template #sold><span class="w-num">{{ money(league.sold) }}</span><span class="w-faint w-num" :class="$style.count">{{ league.sales }}</span></template>
            <template #spent><span class="w-num">{{ money(league.spent) }}</span><span class="w-faint w-num" :class="$style.count">{{ league.buys }}</span></template>
          </WStatStrip>
        </div>
        <WSkeleton v-if="!log.loaded.value && !log.error.value" :rows="4" />
        <WEmpty v-else-if="!leagueTrades.length" :art="{ currency: 'chaos' }" data-empty="log" title="A trade is logged when the trade window completes with a buyer from your offers.">
          Nothing traded this league yet
        </WEmpty>
        <div v-else :class="$style.log">
          <template v-for="d in logDays" :key="d.key">
            <div :class="$style.dayHead" data-day-head>
              <span>{{ d.label }}</span>
              <span class="w-num" :class="d.net >= 0 ? 'w-up' : 'w-down'" :title="d.partial ? 'Net of the trades shown; older trades this day are not listed' : undefined">{{ signed(d.net) }}</span>
            </div>
            <div v-for="t in d.trades" :key="t.id" class="w-row" :class="$style.logRow" data-log-row @contextmenu="logMenu($event, t)">
              <span class="w-faint w-num">{{ timeOf(t.at) }}</span>
              <span v-item-tip="tradeTip(t.item, t.qty !== 1)" :class="$style.logItem">
                <WIcon :src="tradeArt(t.item, t.qty !== 1) ?? undefined" title="" />
                <span class="w-trunc">{{ offerLabel({ item: t.item, qty: t.qty, bulk: t.qty !== 1 }) }}</span>
              </span>
              <span class="w-dim w-trunc text-xs" data-no-item-tip="a player's name">{{ t.dir === 'sell' ? t.who : `from ${t.who}` }}</span>
              <span class="w-num text-right whitespace-nowrap" :class="t.dir === 'sell' ? 'w-up' : 'w-down'">{{ t.dir === 'sell' ? '+' : '−' }}{{ priceLabel(t.price) }}</span>
            </div>
          </template>
        </div>
      </template>

      <!-- tr-hints: key and mouse cues; each sentence is its hover. -->
      <template #footer>
        <span :class="$style.cues" data-foot-cues>
          <template v-if="config.tab === 'offers'">
            <GlyphCue v-if="config.stepHotkey" :keys="config.stepHotkey" title="Next step for the top offer">next step</GlyphCue>
            <GlyphCue act="click" title="Replies send one chat line per click">reply</GlyphCue>
          </template>
          <GlyphCue v-else act="right" title="Right-click a trade to remove it">remove</GlyphCue>
        </span>
        <button v-if="config.tab === 'offers' && !config.stepHotkey" type="button" class="w-chip" data-open-settings :title="SET_KEY_TIP" @click="openSettingsPage(wm, 'Trades')"><i class="far fa-keyboard" /> set key</button>
        <WAgeDot :at="pricesAt" source="poe.ninja" />
      </template>
    </WPanel>
  </Widget>
</template>

<script lang="ts">
import { widgetTradeSpec } from '../widget-specs'
import type { TradeWidget } from './widget'

export default { widget: widgetTradeSpec }
</script>

<script setup lang="ts">
import { computed, inject, nextTick, onUnmounted, reactive, shallowRef, watch, watchEffect } from 'vue'
import { useFold } from '../ui/fold'
import { MainProcess } from '@/web/background/IPC'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { WPanel, WTabs, WEmpty, WButton, WBanner, WSkeleton, WIcon, openMenu, toast, vItemTip, itemRefFromText } from '../ui'
import WStatStrip from '../ui/WStatStrip.vue'
import type { StatCell } from '../ui/WStatStrip.vue'
import WAgeDot from '../ui/WAgeDot.vue'
import GlyphCue from './GlyphCue.vue'
import { tradeArt } from './art'
import { usePoeninja } from '@/web/background/Prices'
import type { ItemTipRef } from '../ui'
import { moduleIcon } from '../ui/game-icons'
import DockItem from '../dock/DockItem.vue'
import type { DockMenuAction } from '../dock/dock'
import { closeTip, dockIconEl, hideWhilePlaying, openSettingsPage, saveDock, tipClosed } from '../dock/dock'
import { usePriceIndex } from '../market/price-index'
import { priceResolver } from '../boss-runs/calc'
import { useLeagues } from '@/web/background/Leagues'
import type { LogTail } from '../campaign/log-tail'
import { playAlert } from '../shared/alert-sound'
import { followGameLog, onGameLog } from '../shared/game-log'
import { announcing, heard, isNews, wasAnnounced } from '../shared/heard'
import OfferRow from './OfferRow.vue'
import OfferHistory from './OfferHistory.vue'
import { LOG_REPLAY_MS, OPEN_FOR_MS, alreadyClosed, alreadyLogged, applyEvent, belongsInHistory, dismiss, front, markTraded, newBook, nextStep, prune, queue, recordFor, reopen, sentLine, skip, stepState, stepsOf, takeBack } from './book'
import type { Offer, SentLine, TradeBook, TradeRecord } from './book'
import { DEFAULT_BUBBLE_SECONDS, DEFAULT_REPLIES, REPLY_LABELS, STEP_LABELS, parseHotkeyTarget, replyText } from './widget'
import type { ReplyId } from './widget'
import { offerLabel, parseTradeLine, priceLabel } from './whispers'
import { bulkDelta, priceChaos } from './value'
import type { PriceLookup } from './value'
import { isPoe2Data } from '@/assets/data'
import { formatChaos, formatSigned, formatTimeOfDay, nowMinute } from '../ui/format'
import { usePriceText } from '../shared/price'
import { tradeTotals, tradesInRange, useOfferHistory, useTradeLog } from './log-store'
// The header shows the module's own art, the same as the dock and tab bar.
const panelIcon = moduleIcon('trade').art ?? 'divine'

// The trade log's item tooltips, read once per item text (the log runs to 200 rows).
const tradeTips = new Map<string, ItemTipRef>()
function tradeTip (item: string, bulk: boolean): ItemTipRef | null {
  if (bulk) return { name: item }
  let ref = tradeTips.get(item) ?? null
  // Only a found one is kept: the item data may still be loading.
  if (!ref && (ref = itemRefFromText(item))) tradeTips.set(item, ref)
  return ref
}

const props = defineProps<{
  config: TradeWidget
}>()

const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  props.config.wmFlags = ['invisible-on-blur']
  props.config.wmTitle = 'Trades'
  props.config.anchor = { pos: 'tr', x: 98, y: 15 }
  props.config.stepHotkey ??= null
  props.config.busyHotkey ??= null
  props.config.skipHotkey ??= null
  props.config.replies ??= { ...DEFAULT_REPLIES }
  props.config.ping ??= true
  props.config.trackBuying ??= true
  props.config.tab ??= 'offers'
  wm.show(props.config.wmId)
}
props.config.replies ??= { ...DEFAULT_REPLIES }
props.config.tab ??= 'offers'
hideWhilePlaying(props.config)

const book = reactive<TradeBook>(newBook())
const log = useTradeLog()
log.load()
const history = useOfferHistory()

// --- Prices ---
const prices = usePriceIndex()
const { divine } = usePriceText(prices.snapshot)
// PoE 2 keeps no market snapshots: its offers are valued from poe.ninja's
// PoE 2 prices instead (poe2/prices.ts).
const poe2Prices = shallowRef<(() => PriceLookup) | null>(null)
let stopPoe2Prices: (() => void) | null = null
if (isPoe2Data()) {
  import('./poe2/prices').then(m => {
    poe2Prices.value = m.poe2PriceLookup
    if (unmounted) return
    stopPoe2Prices = m.keepPoe2Prices()
  }).catch(() => {})
}
const px = computed<PriceLookup>(() => {
  if (poe2Prices.value) return poe2Prices.value()
  const r = priceResolver(prices.snapshot.value?.items ?? [])
  return { price: (name: string) => name === 'Chaos Orb' ? 1 : r.price(name) }
})
function valueText (o: Offer): string | null {
  const c = priceChaos(o.price, px.value)
  if (c == null) return null
  const text = formatChaos(c, divine.value)
  // "120 div" next to a price of "120 div" says nothing.
  return text === priceLabel(o.price) ? null : text
}
function deltaOf (o: Offer): number | null {
  return bulkDelta(o, px.value)
}
// Item art: bulk currency by name; uniques by their name without the base.
function artFor (o: Offer): string | null {
  return tradeArt(o.item, o.bulk)
}
// When the prices behind the values were read: PoE 2's poe.ninja, or PoE 1's market snapshot.
const ninja = usePoeninja()
const pricesAt = computed(() => isPoe2Data() ? ninja.updatedAt.value : prices.snapshot.value?.ts ?? null)
const SET_KEY_TIP = 'A "next step" key answers without the mouse. Set it in Settings › Trades.'

// --- Offers ---
const shown = computed(() => {
  const open = queue(book).filter(o => props.config.trackBuying !== false || o.dir === 'sell')
  const closed = book.offers.filter(o => o.closed && o.closed !== 'expired').sort((a, b) => (b.closedAt ?? 0) - (a.closedAt ?? 0))
  return [...open, ...closed]
})
const frontOffer = computed(() => shown.value.find(o => !o.closed) ?? null)
const frontId = computed(() => frontOffer.value?.id ?? null)
const sellCount = computed(() => shown.value.filter(o => !o.closed && o.dir === 'sell').length)
const anyInArea = computed(() => shown.value.some(o => !o.closed && o.inArea))

// The history, minus what's still on show above it.
const older = computed(() => {
  const onShow = new Set(shown.value.map(o => o.id))
  return history.offers.value.filter(o => belongsInHistory(o) && o.removedAt == null && !onShow.has(o.id) && (props.config.trackBuying !== false || o.dir === 'sell'))
})
const historyOpen = useFold('trade.history')
function toggleHistory () {
  historyOpen.value = !historyOpen.value
  // The clock only runs while there are offers.
  now.value = Date.now()
}
const rowStyle = computed(() => props.config.rowStyle ?? 'hover')

// The front offer is open; clicking an offer opens it, clicking it again closes
// it. Once you've closed one they all stay closed until you open one.
const ALL_CLOSED = 'all-closed'
const picked = shallowRef<string | null>(null)
const expandedId = computed(() => {
  if (picked.value === ALL_CLOSED) return null
  const p = picked.value && shown.value.find(o => o.id === picked.value && !o.closed)
  return p ? p.id : frontId.value
})
function expand (o: Offer) {
  if (o.closed) return
  markSeen(o.id)
  picked.value = expandedId.value === o.id ? ALL_CLOSED : o.id
}
// The next offer after an empty queue opens by itself again.
watch(frontId, (id) => { if (id == null) picked.value = null })

const now = shallowRef(Date.now())
// Ticks only while there are offers to age or History's ages are on screen (the
// perf checks count wakeups while you play).
const cardOpen = shallowRef(false)
const agesOnScreen = computed(() => historyOpen.value && older.value.length > 0 &&
  (cardOpen.value || (wm.active.value && props.config.wmWants === 'show')))
let clock: ReturnType<typeof setInterval> | undefined
watch(() => book.offers.length > 0 || agesOnScreen.value, (any) => {
  clearInterval(clock)
  clock = undefined
  if (any) {
    now.value = Date.now()
    clock = setInterval(() => {
      now.value = Date.now()
      prune(book, now.value)
    }, 1000)
  }
}, { immediate: true })

// --- Client.txt ---
const dockRef = shallowRef<InstanceType<typeof DockItem> | null>(null)
const panel = shallowRef<InstanceType<typeof WPanel> | null>(null)
const seenAtStart = new Set<string>()

function handle (line: string, live: boolean) {
  const ev = parseTradeLine(line, Date.now())
  if (!ev) return
  // Live lines use this computer's clock, so offers age the same way
  // whatever the log's clock says. Trades keep the log's time: it names
  // them, so reading the same lines again after a restart finds the same trade.
  const lineAt = ev.at
  if (live) ev.at = Date.now()
  if (ev.kind === 'whisper-out' && ev.offer && props.config.trackBuying === false) return
  const res = applyEvent(book, ev)
  if (!live && res.added && alreadyClosed(history.offers.value, res.added)) {
    const id = res.added.id
    book.offers = book.offers.filter(o => o.id !== id)
    return
  }
  if (!live && res.finished && alreadyLogged(log.trades.value, res.finished, lineAt)) {
    const id = res.finished.id
    book.offers = book.offers.filter(o => o.id !== id)
    return
  }
  if (res.finished) logTrade(res.finished, lineAt, false)
  now.value = Date.now()
  if (!res.added) return
  if (live && !wasAnnounced(line)) announce(res.added, line)
  return { offer: res.added, at: lineAt }
}

function announce (o: Offer, line: string) {
  announcing(line)
  if (o.dir !== 'sell') return
  // Arriving in the open card or Trades panel, you see it come in.
  if (!cardOpen.value && !panelOnOffers.value) unseen.value = [...unseen.value, o.id]
  if (props.config.ping !== false) ping(() => { heard([line]) })
  else heard([line])
  touched()
  showBubble(o)
}

// --- The bubble: a line in the dock's message shelf for each open offer. It
// stays 30 seconds (the setting) after the last whisper or reply, counting down,
// and the icon stays that long too, for what you just closed. Set to 0, it stays
// until no offers are open. ---
const bubbleSeconds = computed(() => props.config.bubbleSeconds ?? DEFAULT_BUBBLE_SECONDS)

// Offers that came in live and you haven't looked at yet: once the bubble has
// gone, the icon's badge turns to a "!" until you open the card or the Trades
// panel, or answer the offer.
const unseen = shallowRef<string[]>([])
const unseenMark = computed(() => !bubbleId.value &&
  shown.value.some(o => !o.closed && o.dir === 'sell' && unseen.value.includes(o.id)))
function markSeen (id?: string) {
  if (!unseen.value.length) return
  unseen.value = id == null ? [] : unseen.value.filter(u => u !== id)
}
const lingering = shallowRef(false)
const bubbleId = shallowRef<string | null>(null)
let lingerTimer: ReturnType<typeof setTimeout> | undefined
// When the bubble's time runs out (null: not counting yet, or set to 0).
let lingerUntil: number | null = null
// The offers with a line up now.
let lineIds = new Set<string>()

function showBubble (o: Offer) {
  bubbleId.value = o.id
  nextTick(syncLines)
}
// One line per open offer: the shelf puts the newest on top. Ended by
// endBubble, or by the bubble's time.
function syncLines () {
  const dock = dockRef.value
  if (!dock || !bubbleId.value) return
  const open = shown.value.filter(o => !o.closed && o.dir === 'sell')
  const ms = lingerUntil != null ? Math.max(1, lingerUntil - Date.now()) : Infinity
  const ids = new Set(open.map(o => o.id))
  for (const id of lineIds) if (!ids.has(id)) dock.unpeek(id)
  for (const o of open) dock.peek(`${o.who}: ${offerLabel(o)} · ${priceLabel(o.price)}`, ms, o.id)
  lineIds = ids
}
// Every offer line closed with its x (or run out): the bubble is over, so an
// offer you didn't look at gets its "!" now.
watch(() => dockRef.value?.messageKeys ?? [], (keys, old) => {
  if (!bubbleId.value || !lineIds.size) return
  const had = (old ?? []).some(k => lineIds.has(k))
  if (had && !keys.some(k => lineIds.has(k))) endBubble()
})
function endBubble () {
  bubbleId.value = null
  lingerUntil = null
  for (const id of lineIds) dockRef.value?.unpeek(id)
  lineIds = new Set()
}
function touched () {
  clearTimeout(lingerTimer)
  const seconds = bubbleSeconds.value
  lingering.value = seconds > 0
  lingerUntil = seconds > 0 ? Date.now() + seconds * 1000 : null
  syncLines()
  if (seconds <= 0) return
  lingerTimer = setTimeout(() => {
    lingering.value = false
    endBubble()
  }, seconds * 1000)
}
// The offer it names is closed: the next one takes over, or it ends.
watch(() => shown.value.filter(o => !o.closed && o.dir === 'sell').map(o => o.id).join(), () => {
  // Closed offers are dealt with: a reopened one doesn't bring its "!" back.
  if (unseen.value.length) {
    const openIds = new Set(shown.value.filter(o => !o.closed).map(o => o.id))
    if (unseen.value.some(u => !openIds.has(u))) unseen.value = unseen.value.filter(u => openIds.has(u))
  }
  const id = bubbleId.value
  if (!id) return
  const open = shown.value.filter(o => !o.closed && o.dir === 'sell')
  if (open.some(o => o.id === id)) { syncLines(); return }
  if (open.length) showBubble(open[0])
  else endBubble()
})

// Lines handled live before a Client.txt read came back: that read can hold
// them too.
let replayed = false
const seenLive = new Set<string>()

onGameLog((lines) => {
  for (const { line } of lines) {
    if (seenAtStart.has(line)) continue
    if (!replayed) seenLive.add(line)
    handle(line, true)
  }
})

// After a restart, pick up offers from the last half hour of Client.txt. The
// history comes first, so offers you already closed stay closed. If Client.txt
// isn't found yet, this runs again when it is.
function restoreFromTail (tail: LogTail) {
  const since = Date.now() - LOG_REPLAY_MS
  const until = Date.now() + 60_000
  const news: Array<{ offer: Offer, line: string }> = []
  for (const line of tail.lines) {
    if (seenLive.has(line)) continue
    const ev = parseTradeLine(line, 0)
    if (!ev || ev.at < since || ev.at > until) continue
    // The same line may also arrive live if it was written as the app
    // started: count it once.
    seenAtStart.add(line)
    const added = handle(line, false)
    // Written while no page was there, or the last one ended before you heard
    // it: news to you, as a live one.
    if (added && isNews(line, added.at)) news.push({ offer: added.offer, line })
  }
  prune(book, Date.now())
  for (const { offer, line } of news) if (shown.value.some(x => x.id === offer.id && !x.closed)) announce(offer, line)
  // Offers open since before a restart: no ping, but the bubble shows for them
  // too (until none are open, or for the bubble time). A later read (Client.txt
  // found later, another install) doesn't bring back a bubble that timed out.
  if (!bubbleId.value && (!replayed || bubbleSeconds.value <= 0)) {
    const open = shown.value.find(o => !o.closed && o.dir === 'sell')
    if (open) {
      showBubble(open)
      // With a bubble time, it ends that long after the restart.
      if (bubbleSeconds.value > 0) touched()
    }
  }
  // One that came in live before this read has its line up already: all of them
  // again, so the newest is on top.
  if (lineIds.size) {
    for (const id of lineIds) dockRef.value?.unpeek(id)
    lineIds = new Set()
    syncLines()
  }
  if (tail.path) {
    replayed = true
    seenLive.clear()
  }
}

let stopFollowing: (() => void) | null = null
let unmounted = false
// The sales log too: trades finished before the restart stay finished.
Promise.all([loadHistory(), log.load()]).then(() => {
  if (unmounted) return
  stopFollowing = followGameLog({ since: () => null, onLines: () => {}, onTail: restoreFromTail })
}).catch(() => {
  replayed = true
  seenLive.clear()
})

// Offers you reopened and hadn't closed again come back; old ones rest in the history.
function restoreReopened () {
  for (const rec of history.offers.value) {
    if (rec.reopenedAt == null) continue
    if (Date.now() - rec.reopenedAt < OPEN_FOR_MS) reopen(book, rec, rec.reopenedAt)
    else history.forgetReopened(rec.id)
  }
}

async function loadHistory () {
  for (let tries = 0; tries < 3; tries++) {
    try {
      await history.load()
      restoreReopened()
      return
    } catch (err) {
      // A locked file throws rather than reading as empty.
      if (tries === 2) toast(`Couldn't read the offer history: ${(err as Error).message}`)
      else await new Promise(resolve => setTimeout(resolve, 2000))
    }
  }
}

function ping (onHeard?: () => void) {
  playAlert('whisper', [{ freq: 660, gain: 0.12, fade: 0.4 }], onHeard)
}

// --- Replies ---
function send (text: string, id: string) {
  MainProcess.sendEvent({
    name: 'CLIENT->MAIN::user-action',
    payload: { action: 'paste-in-chat', text, immediate: true, id }
  })
}

// A double press of the key, or a double click as the rows move up, would send
// the next step or write to the next buyer: presses closer than this are ignored.
const MIN_GAP_MS = 500
let lastSentAt = 0
// A dropped line comes back within a second or so (it waits for the game to
// come to the front), so more than one can still be on its way.
const DROP_WAIT_MS = 5000
interface WaitingLine extends SentLine { id: string, saved: ReturnType<typeof history.get>, picked: string | null }
let waiting: WaitingLine[] = []

function reply (o: Offer, id: ReplyId) {
  const at = Date.now()
  if (at - lastSentAt < MIN_GAP_MS) return
  const text = replyText(props.config.replies ?? DEFAULT_REPLIES, o, id)
  if (!text) {
    toast('That reply has no text. Set it in Settings → Trades.', { anchor: panel.value?.$el })
    return
  }
  lastSentAt = at
  markSeen(o.id)
  touched()
  clearUnsent(o.id)
  const lineId = `${o.id}:${at}`
  send(text, lineId)
  waiting = waiting.filter(w => at - w.at < DROP_WAIT_MS)
  waiting.push({ id: lineId, saved: history.get(o.id), picked: picked.value, ...sentLine(book, o, id, at) })
  if (picked.value === o.id && o.closed) picked.value = null
}

// Offers whose last line the game didn't take: the step is lit again and the
// row says so, until the offer moves on by itself.
const unsent = reactive(new Map<string, { state: string, line: string, text: string }>())
const stateOf = (o: Offer) => [o.step, o.traded, o.inArea, o.closed, o.skippedAt].join()
function clearUnsent (offerId: string) {
  const was = unsent.get(offerId)
  if (!was) return
  unsent.delete(offerId)
  dockRef.value?.unpeek(was.line)
}
watchEffect(() => {
  for (const [id, { state }] of unsent) {
    const o = book.offers.find(x => x.id === id)
    if (!o || stateOf(o) !== state) clearUnsent(id)
  }
})
const chatDropped = MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
  if (topic !== 'chat-dropped') return
  const i = waiting.findIndex(w => w.id === (data as { id?: string }).id)
  if (i < 0) return
  const line = waiting[i]
  const { o, saved } = line
  const since = waiting.slice(i).filter(w => w.o.id === o.id)
  waiting.splice(i, 1)
  // It can be clicked again at once, unless a later line has just gone out.
  lastSentAt = waiting.at(-1)?.at ?? 0
  // Removed from the list meanwhile.
  if (!book.offers.some(x => x.id === o.id)) return
  const wasClosed = o.closed != null
  takeBack(book, since)
  // A name of its own: one closed with its x doesn't silence the next.
  const note = `unsent:${line.id}`
  const why = (data as { busy?: boolean }).busy ? 'too many lines at once' : "the game wasn't in front"
  const tell = (what: string) => { dockRef.value?.peek(`${what} to ${o.who} wasn't sent: ${why}`, undefined, note) }
  const step = stepsOf(o).find(s => s === line.step)
  const missed = step != null && stepState(o, step) === 'missed' ? step : null
  if (o.closed) {
    // Closed by a later line that did go out. By hand, or by the buyer: no news.
    if (since.length > 1 && o.closedAt === since.at(-1)!.after.closedAt) {
      tell('A message')
      // Its record was saved with the step as done.
      if (missed && belongsInHistory(o)) history.add(o).catch(() => {})
    }
    return
  }
  if (wasClosed) {
    picked.value ??= line.picked
    touched()
    if (!bubbleId.value && o.dir === 'sell') showBubble(o)
    // It went into the history as it closed.
    if (saved?.reopenedAt != null) history.markReopened(o.id, saved.reopenedAt).catch(() => {})
    else history.remove(o.id).catch(() => {})
  }
  clearUnsent(o.id)
  unsent.set(o.id, { state: stateOf(o), line: note, text: missed ? `${STEP_LABELS[missed]} wasn't sent: ${why}` : `Not sent: ${why}. Try again` })
  tell('Your message')
})

function traded (o: Offer) {
  touched()
  const t = markTraded(o, Date.now())
  if (t) {
    logTrade(t, Date.now(), true)
    // No "Trade accepted" line to find, so remember it: otherwise a restart
    // brings the whisper back open, and it could be sold twice. History hides it.
    history.add(o).catch(() => {})
  }
}

function dismissOffer (o: Offer) {
  touched()
  dismiss(o, Date.now())
  // In the dock card the row's Reopen does this: a toast out on the screen isn't
  // clickable while the game has the mouse.
  const el: Element | undefined = panel.value?.$el
  if (!el?.getBoundingClientRect().width) return
  toast(`Removed ${o.who}'s offer`, { anchor: el, undo: () => reopenOffer(o) })
}

function reopenOffer (o: Offer) {
  touched()
  const open = reopen(book, o, Date.now())
  // They whispered again meanwhile, so the new offer stands in for this one.
  if (open.id !== o.id) history.remove(o.id).catch(() => {})
  else history.markReopened(o.id, Date.now()).catch(() => {})
  picked.value = open.id
  now.value = Date.now()
  // An offer is open again, so the bubble that ended is back (for the bubble time).
  if (!bubbleId.value && open.dir === 'sell') showBubble(open)
}

// Takes a closed offer off the list for good. It leaves the book too: one that
// ran out stays there a moment, and would be saved straight back.
// Removing several in a row: a new note replaces the last, so its Undo takes them all.
const UNDO_MS = 5000
let removed: Offer[] = []
let removedUntil = 0
function removeOffer (o: Offer) {
  touched()
  const at = Date.now()
  const rec = history.get(o.id) ?? o
  book.offers = book.offers.filter(x => x.id !== o.id)
  history.discard(rec, at).catch((err: Error) => toast(`Couldn't remove the offer: ${err.message}`))
  if (at > removedUntil) removed = []
  removed.push(rec)
  removedUntil = at + UNDO_MS
  const batch = removed
  const undo = () => {
    removed = []
    removedUntil = 0
    for (const r of batch) {
      // Reopened meanwhile: the open offer stands, and saves itself when it closes.
      if (book.offers.some(x => x.id === r.id)) continue
      history.add(r).catch((err: Error) => toast(`Couldn't save the offer history: ${err.message}`))
    }
  }
  const el: Element | undefined = panel.value?.$el
  const text = batch.length > 1 ? `Removed ${batch.length} offers from History` : `Removed ${offerLabel(rec)} from History`
  // Out in the game, only a dock note can be clicked.
  if (el?.getBoundingClientRect().width) toast(text, { anchor: el, undo })
  else toast(text, { anchor: dockIconEl('trade'), dock: true, undo })
}

// Closed offers go into the history as they close, so a restart can't lose them.
watch(() => book.offers.filter(belongsInHistory).map(o => o.id).join(), () => {
  for (const o of book.offers) {
    if (!belongsInHistory(o)) continue
    const saved = history.get(o.id)
    if (!saved || saved.reopenedAt != null) {
      history.add(o).catch((err: Error) => toast(`Couldn't save the offer history: ${err.message}`))
    }
  }
})

function logTrade (o: Offer, at: number, manual: boolean) {
  const chaos = priceChaos(o.price, px.value)
  const rec = recordFor(o, at, chaos, divine.value, manual)
  // Filed under the league the toolkit follows, like farming sessions.
  if (leagueId.value) rec.league = leagueId.value
  log.add(rec).catch((err: Error) => toast(`Couldn't save the trade: ${err.message}`))
}

// --- Hotkeys (C1): one key walks the front offer through its steps ---
const hotkeys = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  const parsed = parseHotkeyTarget(e.target)
  if (!parsed || parsed.wmId !== props.config.wmId) return
  const o = front(book)
  if (!o || (o.dir === 'buy' && props.config.trackBuying === false)) return
  if (parsed.what === 'skip') {
    skip(o, Date.now())
    const next = front(book)
    // The bubble moves on to the next offer; a short peek would end it for good.
    if (next && next !== o) {
      if (bubbleId.value && next.dir === 'sell') showBubble(next)
      else dockRef.value?.peek(`Next: ${next.who}, ${offerLabel(next)}`, 2500)
    }
    touched()
    return
  }
  if (parsed.what === 'busy') {
    if (o.dir === 'sell') reply(o, 'busy')
    return
  }
  const steps = o.dir === 'sell' ? ['invite', 'trade', 'thanks', 'kick'] as const : ['hideout', 'thanks'] as const
  const step = steps[o.step]
  if (step) reply(o, step)
})

function onCard (open: boolean) {
  cardOpen.value = open
  if (open) {
    now.value = Date.now()
    markSeen()
  }
}
// The Trades panel open on its offers shows them too.
const panelOnOffers = computed(() => wm.active.value && props.config.wmWants === 'show' && props.config.tab === 'offers')
watch(() => panelOnOffers.value && unseen.value.length > 0, (on) => { if (on) markSeen() })

onUnmounted(() => {
  unmounted = true
  stopFollowing?.()
  stopPoe2Prices?.()
  hotkeys.abort()
  clearInterval(clock)
  chatDropped.abort()
  clearTimeout(lingerTimer)
})

function clearOffers () {
  const open = shown.value.filter(o => !o.closed)
  if (!open.length) return
  const at = Date.now()
  touched()
  for (const o of open) dismiss(o, at)
  toast(open.length > 1 ? `Cleared ${open.length} offers` : 'Cleared the offer', {
    anchor: dockIconEl('trade'),
    dock: true,
    undo: () => { for (const o of open) reopenOffer(o) }
  })
}

// --- Log tab ---
const leagues = useLeagues()
const leagueId = computed(() => leagues.selectedId.value ?? '')
const leagueTrades = computed(() => {
  const all = log.trades.value
  // Before the league is known, everything.
  return leagueId.value ? tradesInRange(all, 'league', leagueId.value, now.value) : all
})
const today = computed(() => tradeTotals(tradesInRange(leagueTrades.value, 'today', leagueId.value, now.value)))
const league = computed(() => tradeTotals(leagueTrades.value))
const net = (t: { sold: number, spent: number }) => t.sold - t.spent
function money (chaos: number): string {
  return formatChaos(chaos, divine.value)
}
function signed (chaos: number): string {
  return formatSigned(chaos, money)
}
// The day heads carry the date, so rows show the time.
function timeOf (ts: number): string {
  return formatTimeOfDay(new Date(ts))
}
const UNPRICED_TIP = 'No poe.ninja price when they happened, so they are left out of the sums'
const statCells = computed<StatCell[]>(() => {
  const cells: StatCell[] = [
    { label: 'Today', value: signed(net(today.value)), big: true, tone: net(today.value) >= 0 ? 'up' : 'down' },
    { label: 'League net', value: signed(net(league.value)), tone: net(league.value) >= 0 ? 'up' : 'down' },
    { label: 'Sold', slot: 'sold', title: `Sold ${money(league.value.sold)} in ${league.value.sales} trades this league` },
    { label: 'Spent', slot: 'spent', title: `Spent ${money(league.value.spent)} in ${league.value.buys} trades this league` }
  ]
  if (league.value.unpriced) cells.push({ label: 'Unpriced', value: String(league.value.unpriced), tone: 'dim', title: UNPRICED_TIP })
  return cells
})
// The log's first 200 trades, by day (newest first), each day with its net.
// Changes once a day (the 30 s app clock), so the Log isn't regrouped every tick.
const todayKey = computed(() => new Date(nowMinute.value).toDateString())
const logDays = computed(() => {
  const days: Array<{ key: string, label: string, net: number, trades: TradeRecord[], partial?: boolean }> = []
  const today = new Date(todayKey.value)
  const yesterdayKey = new Date(today.getFullYear(), today.getMonth(), today.getDate() - 1).toDateString()
  const listed = leagueTrades.value.slice(0, 200)
  for (const t of listed) {
    const d = new Date(t.at)
    const key = d.toDateString()
    let day = days[days.length - 1]
    if (!day || day.key !== key) {
      const label = key === todayKey.value ? 'Today' : key === yesterdayKey ? 'Yesterday' : d.toLocaleDateString([], { weekday: 'short', day: 'numeric', month: 'short' })
      day = { key, label, net: 0, trades: [] }
      days.push(day)
    }
    day.trades.push(t)
    day.net += (t.dir === 'sell' ? 1 : -1) * (t.chaos ?? 0)
  }
  const last = days[days.length - 1]
  if (last && leagueTrades.value.length > listed.length && leagueTrades.value[listed.length].at && new Date(leagueTrades.value[listed.length].at).toDateString() === last.key) last.partial = true
  return days
})

const tabOptions = computed(() => [
  { value: 'offers', label: 'Offers', count: shown.value.filter(o => !o.closed).length },
  { value: 'log', label: 'Log' }
])

function logMenu (e: MouseEvent, t: TradeRecord) {
  openMenu(e, [{
    label: 'Remove from the log',
    icon: 'fas fa-trash',
    danger: true,
    action: () => {
      log.remove(t).catch(() => {})
      toast('Removed from the log', { anchor: panel.value?.$el, undo: () => { log.add(t).catch(() => {}) } })
    }
  }])
}

// The icon's right-click menu.
const dockMenu = computed<DockMenuAction[]>(() => {
  const o = frontOffer.value
  const step = o && nextStep(o)
  const openCount = shown.value.filter(x => !x.closed).length
  const rows: DockMenuAction[] = []
  // Sends one chat line, from this click.
  if (o && step) rows.push({ label: `${REPLY_LABELS[step]} ${o.who}`, icon: 'fas fa-reply', action: () => { reply(o, step) } })
  rows.push(
    { label: openCount > 1 ? `Clear all ${openCount} offers` : 'Clear the offer', icon: 'fas fa-broom', disabled: openCount === 0, action: clearOffers },
    {
      label: 'Sound on new offers',
      icon: 'fas fa-volume-up',
      checked: props.config.ping !== false,
      action: () => { props.config.ping = props.config.ping === false; saveDock() }
    }
  )
  return rows
})
</script>

<style module>
.hint { display: flex; align-items: center; justify-content: space-between; gap: 8px; padding: 4px var(--w-pad) 6px; font-size: var(--w-fs-xs); }
.hintClose { flex: none; background: none; border: 0; padding: 0 2px; color: var(--w-faint); font: inherit; cursor: pointer; }
.hintClose:focus-visible { outline: 2px solid var(--w-accent); outline-offset: 1px; }
.hintClose:hover { color: var(--w-fg); }
.totals { padding: 6px var(--w-pad); border-bottom: 1px solid var(--w-line); }
.count { margin-left: 4px; font-size: var(--w-fs-xs); }
.log { display: flex; flex-direction: column; }
.dayHead { display: flex; justify-content: space-between; gap: 8px; padding: 4px var(--w-pad) 2px; font-family: var(--w-label); font-size: var(--w-fs-xs); color: var(--w-dim); border-bottom: 1px solid var(--w-line-soft, var(--w-line)); }
.logRow { display: grid; grid-template-columns: 3.2rem minmax(0, 1fr) minmax(0, 7rem) auto; gap: 6px; align-items: center; padding: 0 var(--w-pad); }
.logItem { display: flex; align-items: center; gap: 6px; min-width: 0; }
.cues { display: inline-flex; align-items: center; gap: 10px; margin-right: auto; }
</style>
