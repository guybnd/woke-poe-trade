<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <!-- Only the icon while playing, and only while a session runs (A1). -->
    <DockItem id="stacked-decks" title="Stacked decks" :show="!!session" :badge="session ? session.draws.length : null"
      :glow="opening" :wm-id="config.wmId" :menu="dockMenu" card-width="22rem">
      <template #card>
        <div v-if="session" :class="$style.card">
          <DeckSummary :draws="session.draws" :price="price" :held="held" :deck-chaos="sessionDeck" :divine="sessionDivine" :filter="filter" :limit="8" :chart-width="320" :edits="session.edits" editable @price="setPrice" @out="leaveOut" />
          <!-- The dock adds "Open Stacked decks" (the window) under this. -->
          <div :class="$style.actions">
            <button type="button" :class="$style.action" @click="newSession(true)"><i class="fas fa-redo text-xs" /> New session</button>
          </div>
        </div>
      </template>
    </DockItem>

    <WPanel ref="panel" :title="config.wmTitle || 'Stacked decks'" :icon="deckIcon" :keys="tab === 'past' ? PAST_KEYS : undefined" :updated="pricesUpdated" :fresh-min="40" :stale-min="180" width="26rem">
      <template #tabs>
        <WTabs v-model="tab" :options="tabOptions" />
      </template>
      <div class="flex flex-col gap-3 py-2" style="padding-left: var(--w-pad); padding-right: var(--w-pad);">
        <template v-if="tab === 'past'">
          <DeckHistory range="all" unit="chaos" :league="leagues.selectedId.value ?? ''" :now="now" />
        </template>
        <template v-else-if="session">
          <div class="flex items-baseline gap-2">
            <span class="w-accent font-medium">This session</span>
            <span class="w-dim text-xs grow">since {{ clock(session.startedAt) }}</span>
            <WButton size="sm" variant="ghost" icon="fas fa-redo" @click="newSession(false)">New session</WButton>
          </div>
          <DeckSummary :draws="session.draws" :price="price" :held="held" :deck-chaos="sessionDeck" :divine="sessionDivine" :filter="filter" switchable :luck="luck" :edits="session.edits" editable @count="setCountCheap" @price="setPrice" @out="leaveOut" />
        </template>
        <!-- x-states: the deck's art, a short line, the how-to as glyphs (the
             sentence in the hover), and Past sessions when there are some. -->
        <WEmpty v-else :art="{ item: STACKED_DECK }" data-deck="no-session">
          <div>No session running</div>
          <div class="text-xs w-faint" :class="$style.how" title="Open a Stacked Deck in game to start a session. It ends after 15 minutes without a card.">
            <i class="fas fa-layer-group" /> open a deck in game <i class="fas fa-long-arrow-alt-right" /> <i class="far fa-clock" /> <span class="w-num">15</span> min quiet ends it
          </div>
          <template v-if="store.records.value.length" #actions>
            <WButton size="sm" icon="fas fa-history" data-deck="to-past" @click="tab = 'past'">Past sessions</WButton>
          </template>
        </WEmpty>
      </div>
    </WPanel>

    <!-- A3 + C2: one popup for a big hit, gone by itself. -->
    <Teleport to="body">
      <div v-if="hit" :key="hit.key" :class="$style.hitLayer">
        <!-- With the overlay open it can be dragged (its spot is kept); while you play it never takes the mouse. -->
        <!-- The spot goes on this box: the popup's own fade sets transform. -->
        <div :style="spotStyle(config.hitPos)">
        <div :class="[$style.hit, { [$style.hitMove]: wm.active.value, [$style.hitStill]: placing }]" data-deck="big-hit"
          :title="wm.active.value ? 'Big-hit popup' : undefined" :data-tip-acts="wm.active.value ? 'drag:Move' : undefined" @pointerdown="moveHit">
          <WIcon :src="art(hit.name)" fallback="fas fa-clone" size="lg" />
          <div class="min-w-0">
            <div v-item-tip="{ name: hit.name, type: 'DivinationCard' }" class="w-head-font w-accent w-trunc" :class="$style.hitName">{{ hit.name }}</div>
            <div class="text-xs w-dim">Deck {{ hit.deck }} · session {{ hit.result != null ? signed(hit.result) : '—' }}</div>
          </div>
          <span class="w-num font-semibold" :class="$style.hitValue">{{ money(hit.chaos) }}</span>
        </div>
        </div>
      </div>
    </Teleport>
  </Widget>
</template>

<script lang="ts">
import { widgetStackedDecksSpec } from '../widget-specs'

export default { widget: widgetStackedDecksSpec }
</script>

<script setup lang="ts">
import { computed, inject, onUnmounted, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { beforeQuitSave, saveConfig } from '@/web/Config'
import { Host } from '@/web/background/IPC'
import { useLeagues } from '@/web/background/Leagues'
import { WButton, WEmpty, WIcon, WPanel, WTabs, lineToast, toast, vItemTip } from '../ui'
import { formatChaos, formatSigned, formatTimeOfDay } from '../ui/format'
import { itemArt, ninjaIcon } from '../ui/game-icons'
import { popupAnchor } from '../ui/window-anchor'
import DockItem from '../dock/DockItem.vue'
import { drawnNatively } from '../shared/native'
import { dockIconEl, openOverlay, showWithOverlay, tickWhile } from '../dock/dock'
import { dragSpot, spotStyle } from '../ui/drag-spot'
import type { DockMenuAction } from '../dock/dock'
import { followGameLog } from '../shared/game-log'
import { announcing, heard, isNews, keepCards, keptCards, wasAnnounced } from '../shared/heard'
import type { UnheardCard } from '../shared/heard'
import { fillTool } from '../shared/fill-defaults'
import { lineTime } from '../campaign/log-tail'
import DeckSummary from './DeckSummary.vue'
import DeckHistory from './DeckHistory.vue'
import { windowKeyHelp } from '../ui/window-keys'
import { ACTIVE_MS, IDLE_END_MS, STACKED_DECK, cardFilterOf, initStackedDecks, isBigHit, isOver, markSeen, parseCardLine, replaySince, setCardEdit, startSession, toRecord, totals } from './deck'
import type { CardEdit, StackedDecksWidget } from './deck'
import { useDeckPrices, useLuck } from './prices'
import { useDeckStore } from './store'
import { playHitSound } from './sound'

const props = defineProps<{
  config: StackedDecksWidget
}>()

const wm = inject<WidgetManager>('wm')!

if (fillTool(props.config, w => {
  w.wmFlags = ['invisible-on-blur']
  w.wmTitle = 'Stacked decks'
  w.anchor = popupAnchor()
  initStackedDecks(w)
})) wm.show(props.config.wmId)

const store = useDeckStore()
store.load()
const leagues = useLeagues()
const { price, held, deckChaos, divine, ready: pricesReady, updated: pricesUpdated, fetch: fetchPrices } = useDeckPrices()
fetchPrices()

const panel = shallowRef<InstanceType<typeof WPanel> | null>(null)
const session = computed(() => props.config.session)
// The session's own deck price and divine rate, once known.
const sessionDeck = computed(() => session.value?.deckChaos ?? deckChaos.value)
const sessionDivine = computed(() => session.value?.divine ?? divine.value)
// Session | Past sessions: past sessions are the list from Sessions'
// Stacked decks tab.
const tab = shallowRef<'session' | 'past'>('session')
const tabOptions = computed(() => [
  { value: 'session', label: 'Session' },
  { value: 'past', label: 'Past sessions', count: store.records.value.length }
])
// A new session brings the window back to it.
watch(() => props.config.session?.id, (id) => { if (id) tab.value = 'session' })
// Cards under the cut-off fold into one line, and may leave the totals.
const filter = computed(() => cardFilterOf(props.config))

// --- Saving: cards can come several a second, so the config is saved a
// moment after the last one (and on quit), not on every card. ---
let saveTimer: ReturnType<typeof setTimeout> | undefined
function flushSave () {
  if (saveTimer === undefined) return
  clearTimeout(saveTimer)
  saveTimer = undefined
  saveConfig()
}
function saveSoon () {
  clearTimeout(saveTimer)
  saveTimer = setTimeout(flushSave, 2_000)
}
beforeQuitSave.add(flushSave)
onUnmounted(() => { beforeQuitSave.delete(flushSave); flushSave() })

// Prices that arrive after the session started are its prices.
watch([deckChaos, divine, session], () => {
  const s = props.config.session
  if (!s) return
  let changed = false
  if (s.deckChaos == null && deckChaos.value != null) { s.deckChaos = deckChaos.value; changed = true }
  if (s.divine == null && divine.value != null) { s.divine = divine.value; changed = true }
  if (changed) saveSoon()
})

// The window's switch (C): the same setting as in Settings.
function setCountCheap (v: boolean) {
  props.config.countCheap = v
  saveConfig()
}

const money = (chaos: number) => formatChaos(chaos, sessionDivine.value)
const signed = (chaos: number) => formatSigned(chaos, money)
const art = (name: string) => ninjaIcon('DivinationCard', name) ?? undefined
// Past sessions (DeckHistory) go back from an open one with the mouse's back button: the "?" lists it.
const PAST_KEYS = windowKeyHelp({ back: () => {} })
// The panel's icon: the Stacked Deck's own art.
const deckIcon = itemArt({ name: STACKED_DECK }) ?? undefined
const clock = formatTimeOfDay

// Luck (C3): only while the window is on screen, since it simulates sessions.
const windowShown = computed(() => props.config.wmWants === 'show' && wm.active.value)
const luckInput = computed(() => {
  const s = session.value
  if (!s || !windowShown.value) return null
  return { draws: s.draws, got: totals(s.draws, price.value, null, null, undefined, s.edits).got, id: s.id }
})
const luck = useLuck(luckInput, price, store.records)

// --- The clock: glow while opening, end the session after 15 quiet minutes ---
const now = shallowRef(Date.now())
const opening = computed(() => !!session.value && now.value - session.value.lastAt < ACTIVE_MS)
// Not before the start-up log read: cards drawn while the app was closed may
// still belong to this session.
let caughtUp = false
const mountedAt = Date.now()
// Or 20 s after start-up, if no log was read (no timer: the tick checks).
const isCaughtUp = () => caughtUp || Date.now() - mountedAt >= 20_000
// Ticks only while there's a session or an ended one still to save, so
// nothing wakes up while you play without opening decks.
const stopTick = tickWhile(() => !!props.config.session || !!props.config.ended?.length, () => {
  now.value = Date.now()
  const s = props.config.session
  if (isCaughtUp() && s && isOver(s, now.value)) finish()
  saveEnded()
}, 5_000)
onUnmounted(stopTick)

// Ends the session. It goes into the history now, or once prices and the
// league are known (a session can end during the start-up log read).
function finish () {
  const s = props.config.session
  props.config.session = null
  if (s?.draws.length) props.config.ended = [...(props.config.ended ?? []), s]
  saveSoon()
  saveEnded()
}

// Your price for a card, or a card left out (the shared line item), on this session.
function editCard (name: string, patch: CardEdit) {
  const s = props.config.session
  if (!s) return
  s.edits = setCardEdit(s.edits, name, patch)
  saveSoon()
}
function setPrice (name: string, chaos: number | null) { editCard(name, { each: chaos ?? undefined }) }
function leaveOut (name: string, on: boolean) {
  const id = props.config.session?.id
  editCard(name, { out: on })
  lineToast(on ? 'out' : 'in', name, () => { if (props.config.session?.id === id) editCard(name, { out: !on }) })
}

// Without poe.ninja for a few minutes, saved anyway: its cards show no price.
const PRICE_WAIT_MS = 3 * 60_000
// Sessions that couldn't be saved: one note each, tried again each minute.
const saveFailed = new Set<string>()
let retryAt = 0
function saveEnded () {
  const ended = props.config.ended
  if (!ended?.length || Date.now() < retryAt) return
  const league = leagues.selectedId.value
  if ((!pricesReady.value || !league) && Date.now() - mountedAt < PRICE_WAIT_MS) return
  props.config.ended = []
  saveSoon()
  for (const s of ended) {
    // Listed since the failed save, and maybe edited or deleted there.
    const listed = store.records.value.find(r => r.id === s.id)
    if (saveFailed.has(s.id) && !listed) continue
    const record = listed ?? toRecord({ ...s, league: s.league || league || '' }, s.lastAt, price.value, deckChaos.value, divine.value)
    store.save(record).catch((err: Error) => {
      retryAt = Date.now() + 60_000
      props.config.ended = [...(props.config.ended ?? []), s]
      saveSoon()
      if (saveFailed.has(s.id)) return
      saveFailed.add(s.id)
      toast(`Couldn't save the deck session: ${err.message}`)
    })
  }
}
watch([pricesReady, () => leagues.selectedId.value], saveEnded)

function newSession (fromDock: boolean) {
  const had = props.config.session?.draws.length ?? 0
  finish()
  flushSave()
  if (had) toast('Saved. The next card starts a new session.', { anchor: fromDock ? dockIconEl('stacked-decks') : panel.value?.el, dock: fromDock })
}

function openWindow () {
  showWithOverlay(wm, props.config.wmId)
}

const dockMenu = computed<DockMenuAction[]>(() => [
  { label: 'New session', icon: 'fas fa-redo', action: () => { newSession(true) } },
  { label: 'Open in window', icon: 'fas fa-up-right-from-square', action: openWindow },
  ...(props.config.hitPopup ? [{ label: 'Place the big-hit popup', icon: 'fas fa-grip-vertical', action: () => { openOverlay(); placeHit() } }] : [])
])

// --- Cards from Client.txt ---
interface Hit { key: number, name: string, chaos: number, deck: number, result: number | null }
const hit = shallowRef<Hit | null>(null)
let hitTimer: ReturnType<typeof setTimeout> | undefined
let hitKey = 0
onUnmounted(() => { clearTimeout(hitTimer) })

// The big-hit popup's spot: dragged with the overlay open, saved on drop.
function moveHit (e: PointerEvent) {
  if (!wm.active.value) return
  const handle = e.currentTarget as HTMLElement
  dragSpot(e, handle, (spot, done) => {
    props.config.hitPos = spot
    if (done) saveConfig()
  }, handle.parentElement!)
}
// "Place the big-hit popup": a sample stays up while the overlay is open.
const placing = shallowRef(false)
function placeHit () {
  clearTimeout(hitTimer)
  placing.value = true
  putHit({ name: 'The Doctor', chaos: 900, deck: 1, result: null }, true)
}
// The native app draws the popup itself: it gets the hit, and none is drawn here.
function putHit (h: Omit<Hit, 'key'> | null, sample = false) {
  if (!drawnNatively('big-hit')) {
    hit.value = h && { ...h, key: ++hitKey }
    return
  }
  Host.sendEvent({
    name: 'OVERLAY->MAIN::woke-dock',
    payload: {
      kind: 'deck-hit',
      hit: h && { ...h, art: art(h.name) ?? null, chaosText: money(h.chaos), resultText: h.result != null ? signed(h.result) : '—', sample }
    }
  })
}
watch(() => wm.active.value, (on) => {
  if (!on && placing.value) { placing.value = false; putHit(null) }
})
function showHit (h: Omit<Hit, 'key'>, lines: string[]) {
  // A real hit ends the sample, shown or not.
  if (placing.value) { placing.value = false; putHit(null) }
  if (props.config.hitPopup) {
    putHit(h)
    clearTimeout(hitTimer)
    hitTimer = setTimeout(() => { hit.value = null }, 6_000)
  }
  if (props.config.hitSound) playHitSound(() => { heard(lines) })
  else heard(lines)
}

// New cards wait for a check until prices are here (the page just started), and
// stay kept until you heard the sound: the next page checks them if this one
// ends first. None is checked twice, or once it's no news any more.
watch(pricesReady, (ready) => { if (ready) checkCards(keptCards()) }, { immediate: true })
function checkCards (all: UnheardCard[]) {
  const s = props.config.session
  // A page that ended before it saved its new session leaves cards of one nobody
  // knows: the log brings their lines again, under this page's session.
  const cards = all.filter(c => c.session === s?.id)
  if (!s || !cards.length) return
  let best: Omit<Hit, 'key'> | null = null
  for (const { line, name, deck } of cards) {
    if (!wasAnnounced(line)) best = bigger(best, name, deck, s.divine ?? divine.value)
  }
  const lines = cards.map(c => c.line)
  lines.forEach(announcing)
  if (best) announceHit(best, lines)
  else heard(lines)
}
function bigger (best: Omit<Hit, 'key'> | null, name: string, deck: number, div: number | null) {
  const chaos = price.value(name)
  return isBigHit(chaos, div, props.config.hitDiv) && (!best || chaos! > best.chaos) ? { name, chaos: chaos!, deck, result: null } : best
}
function announceHit (best: Omit<Hit, 'key'>, lines: string[]) {
  const s = props.config.session
  if (!s) return
  best.result = totals(s.draws, price.value, sessionDeck.value, filter.value, undefined, s.edits).result
  showHit(best, lines)
}

followGameLog({
  since: () => replaySince(props.config.seenUntil, Date.now()),
  // Only a real read: with no Client.txt yet (the game not started), cards
  // from before may still come for this session.
  onTail: (tail) => { if (tail.path) setTimeout(() => { caughtUp = true }, 0) },
  onLines (lines, live) {
    let changed = false
    const news: UnheardCard[] = []
    for (const { line, at } of lines) {
      const name = parseCardLine(line)
      if (!name) continue
      if (!markSeen(props.config, line, lineTime(line) ?? at)) continue
      let s = props.config.session
      if (s && at - s.lastAt >= IDLE_END_MS) {
        finish()
        s = null
      }
      if (!s) {
        props.config.session = startSession(at, leagues.selectedId.value ?? '', deckChaos.value, divine.value)
        s = props.config.session
      }
      s.draws.push(name)
      s.lastAt = Math.max(s.lastAt, at)
      changed = true
      if (live ? !wasAnnounced(line) : isNews(line, at)) news.push({ line, name, deck: s.draws.length, session: s.id, at: Date.now() })
    }
    if (!changed) return
    now.value = Date.now()
    fetchPrices()
    saveSoon()
    if (!news.length) return
    keepCards(news)
    if (pricesReady.value) checkCards(news)
  }
})
</script>

<style module>
.card { display: flex; flex-direction: column; gap: 6px; padding: 6px var(--w-pad) 0; }
.actions { display: flex; border-top: 1px solid var(--w-line); margin: 0 calc(-1 * var(--w-pad)); }
.action {
  flex: 1;
  height: 30px;
  background: none;
  border: 0;
  color: var(--w-dim);
  font: inherit;
  cursor: pointer;
}
.action:hover { color: var(--w-fg); background: var(--w-line-soft); }
.how { display: inline-flex; align-items: center; gap: 4px; }
.hitLayer { position: fixed; inset: 0; pointer-events: none; z-index: 1000; display: flex; justify-content: center; align-items: flex-start; padding-top: 24vh; }
.hitMove { pointer-events: auto; cursor: move; user-select: none; }
.hit {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) auto;
  align-items: center;
  gap: 10px;
  min-width: 18rem;
  max-width: 28rem;
  padding: 10px 14px;
  background: var(--w-panel);
  border: 1px solid var(--w-accent);
  border-radius: var(--w-radius);
  box-shadow: var(--w-shadow), 0 0 18px color-mix(in srgb, var(--w-accent) 40%, transparent);
  color: var(--w-fg);
  animation: hit-in-out 6s ease forwards;
}
.hitName { font-size: var(--w-fs-lg); }
.hitValue { font-size: var(--w-fs-lg); color: var(--w-up); }
.hit.hitStill { animation: none; }
@keyframes hit-in-out {
  0% { opacity: 0; transform: translateY(-8px) scale(0.97); }
  6% { opacity: 1; transform: none; }
  80% { opacity: 1; }
  100% { opacity: 0; }
}
@media (prefers-reduced-motion: reduce) {
  .hit { animation: none; }
}
</style>
