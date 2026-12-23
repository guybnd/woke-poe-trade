<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <DockItem id="net-worth" title="Net worth" :show="config.dockIcon !== false" :wm-id="config.wmId" card-width="20rem">
      <template #card>
        <div class="text-xs" :class="$style.card" data-poe2-sales-card>
          <!-- The stat strip, as PoE 1's card (Guy's pick A, 2026-12-19): labelled cells. -->
          <div v-if="today.count || cardStash" :class="$style.strip" data-card-strip>
            <div v-if="cardStash" :class="$style.cell" data-card-total><span :class="$style.caps">Public tabs</span><b class="w-num" :class="$style.big">{{ amount(cardStash) }}<Coin :chaos="!divine" :ex="!divine && !!exaltChaos" /></b></div>
            <div v-if="today.count" :class="$style.cell" :title="`From ${today.count} ${today.count === 1 ? 'sale' : 'sales'}`" data-card-sold><span :class="$style.caps">Sold today</span><b class="w-num">{{ amount(today.chaos) }}<Coin :chaos="!divine" :ex="!divine && !!exaltChaos" /></b></div>
            <div v-if="today.count" :class="$style.cell"><span :class="$style.caps">Sales</span><b class="w-num">{{ today.count }}</b></div>
          </div>
          <template v-if="!today.count">
            <template v-if="sales.length">No sales today.</template>
            <template v-else>{{ salesReading ? 'Reading your sales…' : 'No sales read yet.' }}</template>
          </template>
        </div>
      </template>
    </DockItem>

    <WPanel v-if="started" size-key="net-worth" :title="config.wmTitle || 'Net worth'" icon="divine" width="40rem" max-height="85vh"
      :hotkey="config.hotkey" :busy="salesReading || stashRunning" :stale="!!shownError">
      <template #actions>
        <WButton v-if="view !== 'sales'" size="sm" icon="fas fa-sync-alt" :disabled="stashRunning || coolingDown || !league || asking" :title="coolingDown ? 'Sync now waits 15 minutes after the last sync, to go easy on the trade site' : 'Read your public tabs from the trade site now'" data-poe2-stash-sync @click="syncNow">{{ syncLabel }}</WButton>
        <WButton v-else size="sm" icon="fas fa-sync-alt" :disabled="salesReading || !league || asking" :title="readLine ? `Sales ${readLine}` : undefined" @click="refresh">Refresh</WButton>
      </template>
      <!-- PoE 1's window tabs, its names and order (polish pick A): Holdings is
           the public tabs' view. -->
      <template v-if="stashOn" #tabs>
        <WTabs :model-value="view" :options="VIEWS" data-poe2-view @update:model-value="config.poe2View = $event as 'stash' | 'listed' | 'sales'" />
      </template>
      <template v-if="shownError && !asking" #banner>
        <WBanner :tone="shownError.kind === 'rate-limited' || shownError.kind === 'busy' ? 'warn' : 'error'">{{ view !== 'sales' ? stashErrorLine : errorLine }}</WBanner>
      </template>
      <div :class="$style.body">
        <WEmpty v-if="!league" icon="fas fa-coins">Pick a league under Settings › Game & league.</WEmpty>
        <SignInPrompt v-else-if="asking" text="Sign in to pathofexile.com to see your sales." />
        <Poe2StashView v-else-if="view === 'stash'" :divine="divine" :config="config" :nw="nw" :can-sync="!stashRunning && !coolingDown && !!league" @view="config.poe2View = $event" @sync="syncNow">
          <template #head>
            <WSegmented :model-value="unit" :options="UNITS" title="Show values in divines or exalts" @update:model-value="config.salesUnit = $event as 'd' | 'c'" />
          </template>
        </Poe2StashView>
        <ListedView v-else-if="view === 'listed'" poe2 :can-sync="!stashRunning && !coolingDown && !!league" :wm-id="config.wmId" :league="league ?? ''" :divine="divine" :stale-days="config.staleDays" :auto="false"
          @stale-days="config.staleDays = $event" @refresh="syncNow" />
        <SalesView v-else :divine="divine" @refresh="refresh" :range="config.salesRange" @range="config.salesRange = $event" :sort="config.salesSort" @sort="config.salesSort = $event">
          <template #head>
            <WSegmented :model-value="unit" :options="UNITS" title="Show sales in divines or exalts" data-sales-unit @update:model-value="config.salesUnit = $event as 'd' | 'c'" />
          </template>
        </SalesView>
        <div v-if="league && signedIn !== false && poe2StashOn === false && isElectron" :class="$style.hint" data-poe2-sync-hint>
          <span>Count your public stash tabs too, read from the trade site.</span>
          <WButton size="sm" icon="fas fa-cog" data-poe2-sync-hint-open @click="openSettingsPage(wm, 'Net worth')">Turn on stash sync</WButton>
        </div>
        <AllowanceMeter v-if="league" variant="meter" :league="league" data-goto-spot="trade-allowance" />
        <!-- PoE 1's footer: a cue, then how fresh it is (polish pick A). -->
        <div :class="$style.foot">
          <template v-if="view !== 'sales'">
            <FootCue icon="fas fa-globe" text="Public tabs" tip="Read from the trade site: only public tabs, synced hourly" />
            <ReadAge what="Public tabs" :at="poe2Stash?.readAt" :reading="stashRunning" :ninja-at="ninja.updatedAt.value" data-poe2-stash-read />
          </template>
          <template v-else>
            <FootCue icon="fas fa-info-circle" text="Last 100 sales" tip="pathofexile.com sends your last 100 sales; older ones stay here once read" />
            <ReadAge what="Sales" :at="salesReply?.readAt" :reading="salesReading" :ninja-at="ninja.updatedAt.value" />
          </template>
        </div>
      </div>
    </WPanel>
  </Widget>
</template>

<script lang="ts">
import { NET_WORTH_SPEC } from './widget'

export default { widget: NET_WORTH_SPEC }
</script>

<script setup lang="ts">
// Net worth in PoE 2 (pick C): only your sales. With stash sync on, your
// public tabs (Stash) and the items you priced there (Listed, as PoE 1's
// Faustus listings). PoE 2 has no full stash read with the site login, so
// runs and the stash chart stay PoE 1's. Sales come
// from the PoE 2 trade site's history (main reads /api/trade2/history).
import { computed, inject, onUnmounted, shallowRef, watch } from 'vue'
import { Host, MainProcess } from '@/web/background/IPC'
import { usePoeninja } from '@/web/background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import DockItem from '../dock/DockItem.vue'
import { hideWhilePlaying, openSettingsPage } from '../dock/dock'
import { popupAnchor } from '../ui/window-anchor'
import { WBanner, WButton, WEmpty, WPanel, WTabs } from '../ui'
import WSegmented from '../ui/WSegmented.vue'
import { agoPhrase, formatAmount, nowMinute } from '../ui/format'
import { hostRequest } from '../shared/host'
import { exaltChaos, toSmall } from '../ui/small-unit'
import Coin from './Coin.vue'
import SalesView from './SalesView.vue'
import { inRange, totals } from './sales'
import { loadSales, rates, sales, salesFailed, salesReading, salesReply } from './sales-store'
import { parseHotkeyTarget } from './widget'
import { useSaleLines } from './sale-lines'
import { useGoto } from '../tab-bar/goto'
import { GOTO_TARGETS } from '../tab-bar/goto-targets'
import { askPoe2StashOn, loadPoe2Stash, poe2Stash, poe2StashOn } from './poe2-stash-store'
import Poe2StashView from './Poe2StashView.vue'
import SignInPrompt from './SignInPrompt.vue'
import FootCue from './FootCue.vue'
import ReadAge from './ReadAge.vue'
import { usePoe2Ledger } from './poe2-ledger-store'
import ListedView from './ListedView.vue'
import AllowanceMeter from '../trade-allowance/AllowanceMeter.vue'
import { syncNowLabel } from './poe2-stash'
import type { NetWorthWidget } from './widget'

const props = defineProps<{ config: NetWorthWidget }>()
const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  props.config.wmFlags = ['invisible-on-blur']
  props.config.wmTitle = 'Net worth'
  props.config.anchor = popupAnchor()
  props.config.hotkey = null
  props.config.dockIcon = true
  wm.show(props.config.wmId)
}
hideWhilePlaying(props.config)

// 'c' is the small unit, as saved before exalts: in PoE 2 it reads in exalts.
// Chaos until poe.ninja's exalt rate is in (the amounts are chaos till then).
const UNITS = computed(() => [{ value: 'd', label: 'div' }, { value: 'c', label: exaltChaos.value ? 'ex' : 'chaos' }])
const unit = computed(() => props.config.salesUnit ?? 'd')

const onScreen = computed(() => props.config.wmWants === 'show' && wm.active.value)
const started = shallowRef(false)
watch(onScreen, (yes) => { if (yes) started.value = true }, { immediate: true })

const leagues = useLeagues()
const league = computed(() => leagues.selectedId.value ?? null)
// The file main keeps (no site call). Read at start too: main's quiet read on
// entering your hideout reads the league asked for here (PoE 2 has no stash
// reader league).
watch(league, (id) => { if (Host.isElectron) loadSales(id).catch(() => {}) }, { immediate: true })

// Signed in or not, asked once the window opens (no call before that).
const signedIn = shallowRef<boolean | null>(null)
watch(started, (yes) => {
  if (!yes || !Host.isElectron) return
  hostRequest('stash-auth-status', {})
    .then((s) => { signedIn.value = (s as { signedIn?: boolean } | null)?.signedIn === true })
    .catch(() => {})
}, { immediate: true })
const asking = computed(() => !!league.value && signedIn.value === false && !sales.value.length)
// Signed in or out since, from here or from Settings.
const signIns = MainProcess.onEvent('MAIN->CLIENT::woke-event', ({ topic, data }) => {
  if (topic !== 'stash-reader' || signedIn.value == null) return
  const now = !!(data as { account?: string | null }).account
  const read = now && asking.value
  signedIn.value = now
  if (read) refresh()
})
onUnmounted(() => { signIns.abort() })

const ninja = usePoeninja()
// The divine rate from poe.ninja's PoE 2 prices; the ex switch shows exalts.
const divine = computed(() => unit.value === 'd' ? (ninja.xchgRate.value || null) : null)
const amount = (chaos: number) => {
  const d = divine.value ? chaos / divine.value : toSmall(chaos)
  return d >= 100 ? formatAmount(d) : d >= 1 ? d.toFixed(1) : d.toFixed(2)
}
// Sales you left out stay out of the card, as in the window's totals.
const { isOut } = useSaleLines()
const today = computed(() => totals(inRange(sales.value, 'today', Math.max(nowMinute.value, Date.now())).filter(s => !isOut(s)), rates.value))

// Stash sync (experimental, Settings › Modules › Economy): Stash and Sales views.
const stashOn = computed(() => poe2StashOn.value === true)
// PoE 1's labels and order (GOTO_TARGETS); PoE 2 has no Runs.
const VIEWS = (['holdings', 'sales', 'listed'] as const).map(id => ({ value: id === 'holdings' ? 'stash' : id, label: GOTO_TARGETS['woke-net-worth'][id] }))
const view = computed(() => stashOn.value ? (props.config.poe2View ?? 'stash') : 'sales')
const stashRunning = computed(() => poe2Stash.value?.running === true)
// Asked again when the switch turns on (Settings), so the view fills.
// The hint below asks once whether the sync is on (null until then).
const isElectron = Host.isElectron
if (isElectron && poe2StashOn.value == null) askPoe2StashOn().catch(() => {})
watch([started, league, stashOn], ([yes, id]) => { if (yes && Host.isElectron) loadPoe2Stash(id).catch(() => {}) }, { immediate: true })
// The Stash view as PoE 1's window (pick A): values, the per-sync history
// (a point for each sync seen once prices are in) and Per hour.
const nw = usePoe2Ledger(props.config, league, computed(() => started.value && stashOn.value))
// The card's stash cell: once the window has loaded the public tabs.
const cardStash = computed(() => stashOn.value && nw.ledger.value.chaos > 0 ? nw.ledger.value.chaos : 0)
onUnmounted(() => { nw.stop() })
// Main enforces the 15-minute cooldown too; this only shows it.
const coolingDown = computed(() => { const at = poe2Stash.value?.nextSyncAt; return at != null && at > Math.max(nowMinute.value, Date.now()) })
const syncLabel = computed(() => syncNowLabel(poe2Stash.value?.nextSyncAt, Math.max(nowMinute.value, Date.now())))
function syncNow () { loadPoe2Stash(league.value, 'manual').catch(() => {}) }
const stashError = computed(() => {
  const e = poe2Stash.value?.error
  return e && !(e.kind === 'rate-limited' && e.retryAt != null && e.retryAt <= nowMinute.value) ? e : null
})
const stashErrorLine = computed(() => {
  const e = stashError.value
  if (!e) return ''
  if (e.kind === 'rate-limited' && e.retryAt) return `The trade site asked to slow down. The next sync can start in ${Math.max(1, Math.ceil((e.retryAt - nowMinute.value) / 60_000))} min.`
  return e.message
})
// Listed needs stash sync: without it, Show me opens the Settings page that
// turns it on.
async function showListed () {
  const on = poe2StashOn.value ?? await askPoe2StashOn()
  if (on) props.config.poe2View = 'listed'
  else openSettingsPage(wm, 'Net worth')
}
// What's new's Show me (tab-bar/goto.ts).
useGoto(props.config, 'woke-net-worth', {
  holdings: () => { props.config.poe2View = 'stash' },
  sales: () => { props.config.poe2View = 'sales' },
  listed: () => { showListed().catch(() => {}) },
  runs: () => {},
  spots: { 'per-hour': () => {}, 'inflation': () => {}, 'faustus-box': () => {}, 'worth-selling': () => {}, 'still-cheapest': () => {}, 'stale': () => {}, 'past-runs': () => {}, 'table-keys': () => {}, 'trade-allowance': () => {} }
})

const salesError = computed(() => {
  const e = salesReply.value?.error ?? salesFailed.value
  return e && !(e.kind === 'rate-limited' && e.retryAt != null && e.retryAt <= nowMinute.value) ? e : null
})
const shownError = computed(() => view.value !== 'sales' ? stashError.value : salesError.value)
const errorLine = computed(() => {
  const e = salesError.value
  if (!e) return ''
  if (e.kind === 'rate-limited' && e.retryAt) {
    const min = Math.max(1, Math.ceil((e.retryAt - nowMinute.value) / 60_000))
    return `pathofexile.com allows few trade history reads. Try again in ${min} min.`
  }
  return e.message
})
const readLine = computed(() => {
  if (salesReading.value) return 'reading…'
  const at = salesReply.value?.readAt
  return at ? `read ${agoPhrase(at)}` : ''
})

function refresh () {
  loadSales(league.value, 'manual').catch(() => {})
}

const hotkeys = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  if (parseHotkeyTarget(e.target) !== props.config.wmId) return
  if (onScreen.value) {
    wm.hide(props.config.wmId)
    Host.sendEvent({ name: 'OVERLAY->MAIN::focus-game', payload: undefined })
    return
  }
  wm.show(props.config.wmId)
  wm.bringToTop(props.config.wmId)
})
onUnmounted(() => { hotkeys.abort() })
</script>

<style module>
.body { display: flex; flex-direction: column; }
.card { display: flex; flex-direction: column; gap: 6px; padding: 6px var(--w-pad); }
.strip { display: grid; grid-auto-flow: column; grid-auto-columns: minmax(0, 1fr); border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); }
.cell { display: flex; flex-direction: column; gap: 1px; min-width: 0; padding: 4px 6px; white-space: nowrap; }
.cell + .cell { border-left: 1px solid var(--w-line); }
.cell b { font-weight: 500; overflow: hidden; text-overflow: ellipsis; }
.big { font-size: calc(16px * var(--w-text-scale, 1)); line-height: 1.1; color: var(--w-fg); }
.caps { font-family: var(--w-caps-face); text-transform: var(--w-caps-case); font-size: var(--w-fs-caps); color: var(--w-dim); }
.hint { display: flex; align-items: center; justify-content: space-between; gap: var(--w-s2); margin: 4px var(--w-pad); padding: 6px 10px; font-size: var(--w-fs-sm); color: var(--w-dim); border: 1px dashed var(--w-line); border-radius: var(--w-r-md); }
.foot { display: flex; justify-content: space-between; align-items: center; gap: var(--w-s2); padding: 5px var(--w-pad); flex-wrap: wrap; }
</style>
