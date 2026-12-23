<template>
  <!-- The price check title bar's divine rate (pick 5 A): the same chip in both
       games, a divine in the player's small unit (div-rate.ts). Hover: a ladder
       of divine fractions in the app's card, floating, so nothing moves.
       Right-click: the price unit menu every price has. A click does nothing. -->
  <button v-if="view" type="button" data-testid="price-window-div-rate" class="whitespace-nowrap" :class="$style.chip"
    :data-div-rate-unit="view.unit" :aria-label="`A Divine Orb is ${view.text.split(' ')[0]} ${view.orb}s, from poe.ninja`"
    @mouseenter="show" @mouseleave="hide" @mousedown="hide" @contextmenu="onMenu"><img :src="coinSrc('div')" alt="Divine Orb" :class="$style.orb"><span :class="$style.eq">=</span><WPriceText :text="view.text" :class="$style.num" /></button>
  <i v-else-if="loading" class="fas fa-dna fa-spin px-2" />
  <div v-else class="w-8" />
  <Teleport to="body">
    <div v-if="view && at" ref="card" data-w-popup data-no-item-tip="already a tooltip: the divine rate card" data-testid="price-window-div-ladder"
      role="tooltip" :class="$style.card" :style="cardStyle">
      <div :class="$style.head">
        <img :src="coinSrc('div')" alt="" :class="$style.headOrb"><span :class="$style.name">Divine Orb</span>
        <span :class="$style.headNum"><WPriceText :text="view.text" /></span>
      </div>
      <table :class="$style.ladder">
        <tbody>
          <tr v-for="row in view.ladder" :key="row.div" :data-div="row.div">
            <td :class="$style.div">{{ row.div }}<img :src="coinSrc('div')" alt="" :class="$style.coin"></td>
            <td :class="$style.arrow" aria-hidden="true">→</td>
            <td :class="$style.amount"><WPriceText :text="row.text" /></td>
          </tr>
        </tbody>
      </table>
      <div :class="$style.foot">
        <span>From poe.ninja</span>
        <span :class="$style.key"><WKbd keys="Right-click" /> unit</span>
      </div>
    </div>
  </Teleport>
</template>

<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue'
import { coinSrc } from '../ui/coins'
import WKbd from '../ui/WKbd.vue'
import WPriceText from '../ui/WPriceText.vue'
import { useDivRateChip } from './div-rate-chip'

// The chip's box and zoom while hovered (null when the card is hidden), and no click (div-rate-chip.ts).
const { view, loading, card: at, show, hide, onMenu } = useDivRateChip()

const card = ref<HTMLElement | null>(null)
const placed = ref<{ left: number, top: number } | null>(null)

// Under the chip, left edges lined up, kept inside the screen.
watch(at, async (a) => {
  placed.value = null
  if (!a) return
  await nextTick()
  const el = card.value
  if (!el || at.value !== a) return
  const r = el.getBoundingClientRect()
  const GAP = 6
  const left = Math.max(GAP, Math.min(a.anchor.left, window.innerWidth - r.width - GAP))
  const top = Math.min(a.anchor.bottom + GAP, window.innerHeight - r.height - GAP)
  placed.value = { left: left / a.zoom, top: top / a.zoom }
})

const cardStyle = computed(() => {
  const zoom = String(at.value?.zoom ?? 1)
  return placed.value
    ? { zoom, left: `${placed.value.left}px`, top: `${placed.value.top}px` }
    : { zoom, left: '0', top: '0', visibility: 'hidden' as const }
})

// The card sits outside the window: a scroll, the overlay losing focus or the
// chip going away must not leave it behind.
watch(view, v => { if (!v) hide() })
onMounted(() => {
  window.addEventListener('blur', hide)
  window.addEventListener('scroll', hide, true)
})
onUnmounted(() => {
  hide()
  window.removeEventListener('blur', hide)
  window.removeEventListener('scroll', hide, true)
})
</script>

<style module>
.chip { display: inline-flex; align-items: center; gap: 4px; }
.orb { width: 1.1em; height: 1.1em; }
.eq { opacity: 0.7; }
/* Short of room beside the league's plaque (price-check/title-bar-fit.ts). */
:global([data-rate-fit]) .orb, :global([data-rate-fit]) .eq { display: none; }
:global([data-rate-fit="none"]) .chip { display: none; }
.num { font-family: var(--w-num); font-variant-numeric: tabular-nums; }

.card {
  position: fixed;
  z-index: 1002;
  width: max-content;
  padding: 6px 10px 7px;
  pointer-events: none;
  background: var(--w-tip-bg);
  border: 1px solid var(--w-tip-line);
  border-radius: var(--w-r-sm);
  box-shadow: var(--w-tip-shadow);
  color: var(--w-fg);
  font-size: var(--w-fs-sm);
  line-height: 1.45;
}
.head { display: flex; align-items: center; gap: 5px; padding-bottom: 4px; margin-bottom: 3px; border-bottom: 1px solid var(--w-line); white-space: nowrap; }
.headOrb { width: 1.2em; height: 1.2em; }
.name { color: var(--w-gold); font-family: var(--w-caps-face); }
.headNum { margin-left: auto; padding-left: 14px; font-family: var(--w-num); font-variant-numeric: tabular-nums; }
.ladder { border-collapse: collapse; width: 100%; font-family: var(--w-num); font-variant-numeric: tabular-nums; }
.ladder td { padding: 0; white-space: nowrap; }
.div { text-align: right; }
.coin { display: inline-block; width: max(1em, 12px); height: max(1em, 12px); margin-left: 0.08em; vertical-align: -0.15em; }
.arrow { padding: 0 8px !important; color: var(--w-faint); text-align: center; }
.amount { text-align: right; }
.foot { display: flex; align-items: center; gap: 10px; margin-top: 4px; padding-top: 4px; border-top: 1px solid var(--w-line); color: var(--w-faint); font-size: var(--w-fs-xs); white-space: nowrap; }
.key { margin-left: auto; display: inline-flex; align-items: center; gap: 4px; }
</style>
