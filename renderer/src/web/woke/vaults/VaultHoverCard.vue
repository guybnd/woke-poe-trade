<template>
  <!-- A vault's rewards on hover: a row each with its game art, the whole name
       on one line and the price (Guy's pick A, 2026-11-21). Outside the panel,
       so no edge cuts it off. The card ends at its last reward: how "typical"
       is worked out sits in the (i) beside it, and the card stays while the
       mouse moves onto it to reach that (i). -->
  <Teleport to="body">
    <div v-if="shown && placedFor" ref="el" data-w-popup data-no-item-tip="already a tooltip: the vault hover card" :class="$style.card" :style="pos" role="tooltip" data-vault-hover
      @mouseenter="onCard = true" @mouseleave="leaveCard">
      <div :class="$style.head">
        <span :class="$style.name">{{ shown.name }}</span>
        <span class="w-dim">{{ shown.quadrant }}</span>
        <span :class="$style.typical">~<WPriceText :text="chaos(shown.typical)" /> typical <WInfo :text="TYPICAL_HELP" data-vault-typical-info /></span>
      </div>
      <VaultRewardRows :rewards="shown.rewards" />
    </div>
  </Teleport>
</template>

<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, shallowRef, watch } from 'vue'
import VaultRewardRows from './VaultRewardRows.vue'
import WInfo from '../ui/WInfo.vue'
import WPriceText from '../ui/WPriceText.vue'
import { formatPriceSmall } from '../ui/format'
import type { RewardRow } from './VaultRewardRows.vue'
import { placeHelp } from '../ui/help-tip'

export interface VaultHover {
  name: string
  quadrant: string
  typical: number | null
  rewards: RewardRow[]
}

const props = defineProps<{ vault: VaultHover | null, anchor: DOMRect | null }>()

const TYPICAL_HELP = `~ typical is the best of four offers.
- No reward weights are published
- Unpriced rewards count as nothing
- Gems at level 1`

// What the card shows: the hovered vault, kept a moment after the mouse leaves
// its cell so it can move onto the card (and its (i)); gone once it leaves the card.
const shown = shallowRef<VaultHover | null>(null)
const placedFor = shallowRef<DOMRect | null>(null)
const onCard = ref(false)
const GRACE_MS = 250
let leaving: ReturnType<typeof setTimeout> | undefined
function clearLeave () { if (leaving) { clearTimeout(leaving); leaving = undefined } }
function drop () { clearLeave(); onCard.value = false; shown.value = null; placedFor.value = null }
function leaveCard () { onCard.value = false; if (!props.vault) drop() }
watch(() => [props.vault, props.anchor] as const, ([v, a]) => {
  clearLeave()
  if (v && a) { shown.value = v; placedFor.value = a; return }
  if (!shown.value) return
  leaving = setTimeout(() => { leaving = undefined; if (!onCard.value) drop() }, GRACE_MS)
})
onBeforeUnmount(clearLeave)

const el = ref<HTMLElement | null>(null)
const placed = ref<{ left: number, top: number } | null>(null)

watch(() => [shown.value, placedFor.value] as const, async ([v, a]) => {
  placed.value = null
  if (!v || !a) return
  await nextTick()
  const card = el.value
  if (!card || placedFor.value !== a) return
  // With CSS zoom, left and top are in zoomed units.
  const scale = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--w-ui-scale')) || 1
  const at = placeHelp(a, card.getBoundingClientRect(), { width: window.innerWidth, height: window.innerHeight })
  placed.value = { left: at.left / scale, top: at.top / scale }
})

const pos = computed(() => placed.value
  ? { left: `${placed.value.left}px`, top: `${placed.value.top}px` }
  : { left: '0', top: '0', visibility: 'hidden' as const })

function chaos (n: number | null | undefined) {
  return n == null ? '—' : formatPriceSmall(n)
}
</script>

<style module>
.card {
  position: fixed;
  /* Under the help card (1002), which its (i) opens. */
  z-index: 1001;
  zoom: var(--w-ui-scale, 1);
  width: max-content;
  max-width: min(520px, calc((100vw - 16px) / var(--w-ui-scale, 1)));
  padding: 7px 10px 8px;
  background: var(--w-tip-bg);
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
  box-shadow: var(--w-shadow);
  color: var(--w-fg);
  font-family: var(--w-body);
  font-size: var(--w-fs-sm);
}
.head { display: flex; align-items: baseline; gap: 8px; padding-bottom: 4px; margin-bottom: 2px; border-bottom: 1px solid var(--w-line); white-space: nowrap; }
.name { color: var(--w-gold); font-family: var(--w-caps-face); font-size: var(--w-fs-md, 1.05em); }
.typical { margin-left: auto; padding-left: 16px; font-style: italic; font-variant-numeric: tabular-nums; }
</style>
