<template>
  <div data-sell-for>
    <div :class="$style.note">
      Per currency: sell it for divines, or for {{ unitWord(small) }}? The gap is how much more the better way pays, with the divines counted in {{ unitWord(small) }} at the divine's price. Hover a gap for both ways.
    </div>
    <WSkeleton v-if="!rows.length && loading" :rows="8" />
    <WEmpty v-else-if="!rows.length" icon="fas fa-right-left">{{ failed ? "poe.ninja didn't answer. It is asked again in a minute." : 'No currency trades in both pairs yet.' }}</WEmpty>
    <template v-else>
      <div class="w-row w-row--head" :class="$style.grid">
        <span><WSortHead label="Item" :active="sort.key === 'item'" :desc="sort.dir !== 'asc'" @sort="pick('item')" /></span>
        <span :title="`The way that pays more: divines, or ${unitWord(small)}`">Sell for</span>
        <span class="text-right"><WSortHead label="Gap" :active="sort.key === 'gap'" :desc="sort.dir !== 'asc'" align="right" title="How much more the better way pays" @sort="pick('gap')" /></span>
      </div>
      <div v-for="g in shown" :key="g.name" class="w-row" :class="[$style.grid, g.thin && $style.thin]" data-sell-row @contextmenu="emit('menu', $event, g.name)">
        <span class="flex items-center gap-1 min-w-0">
          <img v-if="icon(g.name)" :src="icon(g.name)!" alt="" :class="$style.icon" loading="lazy" decoding="async" draggable="false">
          <span v-item-tip="{ name: g.name }" class="w-trunc" :class="$style.name">{{ g.name }}</span>
        </span>
        <span class="w-num" data-sell-for-cell>{{ sellForText(g) }}</span>
        <span class="text-right w-num" :class="g.sellFor === 'either' ? 'w-dim' : $style.hi" :title="gapTitle(g)" data-sell-gap>{{ gapText(g) }}</span>
      </div>
      <div v-if="loading" :class="$style.note">Reading more from poe.ninja…</div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, onUnmounted, watch } from 'vue'
import { WEmpty, WSkeleton, vItemTip, gameIcon } from '../ui'
import WSortHead from '../ui/WSortHead.vue'
import type { Game } from '../game-profile'
import { DEFAULT_GAP_SORT, gapText, gapTitle, sellForText, sortGaps, unitWord } from './sell-for'
import type { GapSort, GapSortKey, SmallId } from './sell-for'
import { loadSellGaps, sellGapKey, sellGapState } from './sell-for-read'

const props = defineProps<{
  game: Game
  league: string | undefined
  small: SmallId
  sort?: GapSort
}>()
const emit = defineEmits<{
  (e: 'update:sort', v: GapSort): void
  (e: 'menu', ev: MouseEvent, name: string): void
}>()

// Asked for again whenever the tab shows, the league or unit changes, and every
// 15 minutes while it stays open (the reader keeps fresh rows).
watch(() => [props.game, props.league, props.small] as const, ([game, league, small]) => {
  if (league) loadSellGaps(game, league, small)
}, { immediate: true })
const timer = setInterval(() => { if (props.league) loadSellGaps(props.game, props.league, props.small) }, 60_000)
onUnmounted(() => { clearInterval(timer) })

const mine = computed(() => {
  const s = sellGapState.value
  return props.league && s?.key === sellGapKey(props.game, props.league, props.small) ? s : null
})
const rows = computed(() => mine.value?.rows ?? [])
const loading = computed(() => !mine.value || mine.value.loading)
const failed = computed(() => mine.value?.failed === true)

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
</script>

<style module>
.grid { grid-template-columns: minmax(0, 1fr) calc(64px * var(--w-text-scale, 1)) calc(52px * var(--w-text-scale, 1)); }
.note { padding: 8px var(--w-pad); color: var(--w-dim); font-size: var(--w-fs-sm); white-space: normal; overflow-wrap: anywhere; }
.icon { width: 20px; height: 20px; object-fit: contain; flex: none; }
.name { color: var(--w-r-currency); }
.hi { color: var(--w-higher); }
.thin { opacity: 0.55; }
</style>
