<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <DockItem id="net-worth" title="Net worth" :show="config.dockIcon !== false" :wm-id="config.wmId" card-width="20rem">
      <template #card>
        <div class="text-xs" :class="$style.card" data-poe2-sales-card>
          <template v-if="today.count">Sold today: <b class="w-num">{{ amount(today.chaos) }}</b><Coin :chaos="!divine" :ex="!divine && !!exaltChaos" /> from {{ today.count }} {{ today.count === 1 ? 'sale' : 'sales' }}</template>
          <template v-else-if="sales.length">No sales today.</template>
          <template v-else>{{ salesReading ? 'Reading your sales…' : 'No sales read yet.' }}</template>
        </div>
      </template>
    </DockItem>

    <WPanel v-if="started" size-key="net-worth" :title="config.wmTitle || 'Net worth'" icon="divine" width="40rem" max-height="85vh"
      :hotkey="config.hotkey" :busy="salesReading" :stale="!!salesError">
      <template #actions>
        <WButton size="sm" icon="fas fa-sync-alt" :disabled="salesReading || !league" :title="readLine ? `Sales ${readLine}` : undefined" @click="refresh">Refresh</WButton>
      </template>
      <template v-if="salesError" #banner>
        <WBanner :tone="salesError.kind === 'rate-limited' ? 'warn' : 'error'">{{ errorLine }}</WBanner>
      </template>
      <div :class="$style.body">
        <WEmpty v-if="!league" icon="fas fa-coins">Pick a league under Settings › Game & league.</WEmpty>
        <WEmpty v-else-if="signedIn === false && !sales.length" icon="fas fa-coins">Sign in under Settings › Game & league, then press Refresh.</WEmpty>
        <SalesView v-else :divine="divine" :range="config.salesRange" @range="config.salesRange = $event" :sort="config.salesSort" @sort="config.salesSort = $event">
          <template #head>
            <WSegmented :model-value="unit" :options="UNITS" title="Show sales in divines or exalts" data-sales-unit @update:model-value="config.salesUnit = $event as 'd' | 'c'" />
          </template>
        </SalesView>
        <div class="w-dim text-xs" :class="$style.foot">
          <span>pathofexile.com sends your last 100 sales; older ones stay here once read</span>
          <span><template v-if="readLine">Sales {{ readLine }} · </template>poe.ninja · {{ ninjaAge }}</span>
        </div>
      </div>
    </WPanel>
  </Widget>
</template>

<script lang="ts">
import type { WidgetSpec } from '@/web/overlay/interfaces'
import { NET_WORTH_TYPE } from './widget'

export default {
  widget: {
    type: NET_WORTH_TYPE,
    instances: 'multi',
    trNameKey: 'Net worth'
  } satisfies WidgetSpec
}
</script>

<script setup lang="ts">
// Net worth in PoE 2 (pick C): only your sales. PoE 2 has no stash read with
// the site login, so the stash, runs and listings stay PoE 1's. Sales come
// from the PoE 2 trade site's history (main reads /api/trade2/history).
import { computed, inject, onUnmounted, shallowRef, watch } from 'vue'
import { Host, MainProcess } from '@/web/background/IPC'
import { usePoeninja } from '@/web/background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import DockItem from '../dock/DockItem.vue'
import { hideWhilePlaying } from '../dock/dock'
import { popupAnchor } from '../ui/window-anchor'
import { WBanner, WButton, WEmpty, WPanel } from '../ui'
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

const salesError = computed(() => {
  const e = salesReply.value?.error ?? salesFailed.value
  return e && !(e.kind === 'rate-limited' && e.retryAt != null && e.retryAt <= nowMinute.value) ? e : null
})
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
const ninjaAge = computed(() => ninja.updatedAt.value ? agoPhrase(ninja.updatedAt.value) : 'loading')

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
.card { padding: 6px var(--w-pad); }
.foot { display: flex; justify-content: space-between; gap: var(--w-s2); padding: 5px var(--w-pad); flex-wrap: wrap; }
</style>
