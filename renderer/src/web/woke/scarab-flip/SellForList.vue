<template>
  <!-- Round-2 polish (fl-poe2): no intro paragraph. The Sell for head shows the
       two orbs, each row the orb that pays more, and a thin bar the gap; the
       paragraph is the head's hover. -->
  <div data-sell-for>
    <WEmpty v-if="!league" :art="{ src: coinSrc('div') }" icon="fas fa-exchange-alt" data-sell-no-league>
      No league picked
      <template #actions><WButton size="sm" icon="fas fa-cog" @click="emit('pick-league')">Pick a league</WButton></template>
    </WEmpty>
    <WSkeleton v-else-if="!rows.length && loading" :rows="8" />
    <WEmpty v-else-if="!rows.length && failed" :art="{ src: coinSrc('div') }" icon="fas fa-exchange-alt" data-sell-failed>
      <span :title="`poe.ninja didn't answer. It is asked again at ${retryClock}.`">No answer from poe.ninja. Again at {{ retryClock }}</span>
    </WEmpty>
    <WEmpty v-else-if="!rows.length" :art="{ src: coinSrc('div') }" icon="fas fa-exchange-alt" data-sell-none>
      <span title="No currency trades in both pairs (divines and the small unit) yet.">No trades in both pairs yet</span>
    </WEmpty>
    <template v-else>
      <div class="w-row w-row--head" :class="$style.grid">
        <span><WSortHead label="Item" :active="sort.key === 'item'" :desc="sort.dir !== 'asc'" @sort="pick('item')" /></span>
        <span :class="$style.head" :title="intro" data-sell-for-head>
          Sell for <img :src="coinSrc('div')" alt="" :class="$style.coin" draggable="false"><span class="w-faint">/</span><img :src="smallCoin" alt="" :class="$style.coin" draggable="false">
        </span>
        <span class="text-right"><WSortHead label="Gap" :active="sort.key === 'gap'" :desc="sort.dir !== 'asc'" align="right" :title="`How much more the better way pays, with the divines counted in ${unitWord(small)} at the divine's price. Hover a gap for both ways.`" @sort="pick('gap')" /></span>
      </div>
      <div v-for="g in shown" :key="g.name" class="w-row" :class="[$style.grid, isUnsure(g) && $style.thin]" :data-unsure="isUnsure(g) || undefined" data-sell-row @contextmenu="emit('menu', $event, g.name)">
        <span class="flex items-center gap-1 min-w-0">
          <img v-if="icon(g.name)" :src="icon(g.name)!" alt="" :class="$style.icon" loading="lazy" decoding="async" draggable="false">
          <span v-item-tip="{ name: g.name }" class="w-trunc" :class="$style.name">{{ g.name }}</span>
        </span>
        <span :class="$style.way" :title="g.sellFor === 'either' ? 'Either: both ways pay about the same' : `Sell for ${sellForText(g)}`" :data-sell-for="g.sellFor" data-sell-for-cell>
          <template v-if="g.sellFor === 'either'">
            <img :src="coinSrc('div')" alt="" :class="[$style.coin, $style.dimCoin]" draggable="false"><img :src="smallCoin" alt="" :class="[$style.coin, $style.dimCoin]" draggable="false">
          </template>
          <img v-else :src="g.sellFor === 'divine' ? coinSrc('div') : smallCoin" alt="" :class="$style.coinRow" draggable="false">
          <span class="sr-only">{{ sellForText(g) }}</span>
        </span>
        <span class="text-right w-num" :class="[$style.gapCell, g.sellFor === 'either' || isWild(g) ? 'w-dim' : $style.hi]">
          <span v-if="g.sellFor !== 'either' && !isWild(g)" :class="$style.gapBar" aria-hidden="true" data-sell-gap-bar><i :style="{ width: `${gapWidth(g)}%` }" /></span>
          <span data-sell-gap :title="gapTitle(g)">{{ gapText(g) }}</span>
        </span>
      </div>
      <WSkeleton v-if="loading" :rows="2" />
      <div v-else-if="stopped" :class="$style.note" data-sell-stopped :title="`poe.ninja is busy, so the rest wasn't read. It is asked again at ${retryClock}.`">
        <i class="fas fa-hourglass-half" aria-hidden="true" /> poe.ninja busy: the rest at {{ retryClock }}
      </div>
      <div v-else-if="missed" :class="$style.note" :title="`${missed} ${missed === 1 ? `currency's page` : `currencies' pages`} didn't answer, so ${missed === 1 ? `it isn't` : `they aren't`} listed.`">
        <i class="fas fa-exclamation-triangle" aria-hidden="true" /> {{ missed }} not read
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, onUnmounted, watch } from 'vue'
import { WButton, WEmpty, WSkeleton, vItemTip, gameIcon } from '../ui'
import WSortHead from '../ui/WSortHead.vue'
import type { Game } from '../game-profile'
import { DEFAULT_GAP_SORT, WILD, gapText, gapTitle, isUnsure, isWild, sellForText, sortGaps, unitWord } from './sell-for'
import { coinSrc } from '../ui/coins'
import type { GapSort, GapSortKey, SmallId } from './sell-for'
import { loadSellGaps, sellGapKey, sellGapState } from './sell-for-read'

const props = defineProps<{
  game: Game
  league: string | undefined
  small: SmallId
  sort?: GapSort
  // On screen (the window shown, not minimized): poe.ninja is only asked then.
  active: boolean
  // The league's start (ms), so its first days leave the average.
  leagueStart?: number | null
}>()
const emit = defineEmits<{
  (e: 'update:sort', v: GapSort): void
  (e: 'menu', ev: MouseEvent, name: string): void
  (e: 'pick-league'): void
}>()

// Flips stays mounted while hidden, so poe.ninja is asked only while the tab
// is on screen: when it shows, when the league or unit changes, and once a
// minute while it stays open (the reader answers from its 15-minute keep, or
// waits out a refusal). Hidden, the clock stops.
let timer: ReturnType<typeof setInterval> | undefined
function tick () {
  if (props.active && props.league) loadSellGaps(props.game, props.league, props.small, { leagueStart: props.leagueStart }).catch(() => {})
}
watch(() => [props.active, props.game, props.league, props.small] as const, () => {
  clearInterval(timer)
  timer = undefined
  if (!props.active) return
  tick()
  timer = setInterval(tick, 60_000)
}, { immediate: true })
onUnmounted(() => { clearInterval(timer) })

const mine = computed(() => {
  const s = sellGapState.value
  return props.league && s?.key === sellGapKey(props.game, props.league, props.small) ? s : null
})
const rows = computed(() => mine.value?.rows ?? [])
const loading = computed(() => !mine.value || mine.value.loading)
const failed = computed(() => mine.value?.failed === true)
const missed = computed(() => mine.value?.missed ?? 0)
// A refusal stopped the read with some rows shown.
const stopped = computed(() => !!mine.value && mine.value.strikes > 0 && !mine.value.loading)
const retryClock = computed(() => mine.value ? new Date(mine.value.retryAt).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' }) : '')

const sort = computed<GapSort>(() => {
  const s = props.sort
  return s && (s.key === 'item' || s.key === 'gap') && (s.dir === 'asc' || s.dir === 'desc') ? s : DEFAULT_GAP_SORT
})
function pick (key: GapSortKey) {
  const { key: current, dir } = sort.value
  emit('update:sort', { key, dir: current !== key ? (key === 'item' ? 'asc' : 'desc') : dir === 'asc' ? 'desc' : 'asc' })
}
const shown = computed(() => sortGaps(rows.value, sort.value))
const icon = (name: string) => gameIcon(name)
const smallCoin = computed(() => coinSrc(props.small === 'exalted' ? 'ex' : 'chaos'))
// The paragraph that used to open the tab, now the Sell for head's hover.
const intro = computed(() => `Per currency: sell it for divines, or for ${unitWord(props.small)}? The gap is how much more the better way pays, with the divines counted in ${unitWord(props.small)} at the divine's price. Hover a gap for both ways.`)
// The bar fills at WILD: past it the cell says "check in game" instead.
const gapWidth = (g: { gap: number }) => Math.max(6, Math.min(1, g.gap / WILD) * 100)
</script>

<style module>
.grid { grid-template-columns: minmax(0, 1fr) calc(84px * var(--w-text-scale, 1)) calc(100px * var(--w-text-scale, 1)); }
.note { display: flex; align-items: center; gap: 6px; padding: 6px var(--w-pad); color: var(--w-warn); font-size: var(--w-fs-sm); }
.head { display: inline-flex; align-items: center; gap: 3px; white-space: nowrap; }
.coin { width: 14px; height: 14px; object-fit: contain; flex: none; }
.coinRow { width: 18px; height: 18px; object-fit: contain; flex: none; }
.dimCoin { opacity: 0.5; }
.way { display: inline-flex; align-items: center; gap: 2px; }
.gapCell { display: inline-flex; align-items: center; justify-content: flex-end; gap: 6px; }
.gapBar { flex: none; width: 34px; height: 4px; border-radius: 2px; background: var(--w-line-soft); overflow: hidden; }
.gapBar i { display: block; height: 100%; background: var(--w-gold); }
.icon { width: 20px; height: 20px; object-fit: contain; flex: none; }
.name { color: var(--w-r-currency); }
.hi { color: var(--w-higher); }
.thin { opacity: 0.55; }
</style>
