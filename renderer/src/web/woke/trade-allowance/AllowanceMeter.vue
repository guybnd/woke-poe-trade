<template>
  <div v-if="variant === 'meter' || showBar" ref="anchor" :class="[$style.wrap, variant === 'bar' ? $style.barWrap : $style.meterWrap]"
    :data-allowance="variant" v-bind="$attrs" @mouseleave="hideSoon">
    <template v-if="variant === 'meter'">
      <div v-for="k in KINDS" :key="k" :class="$style.mrow" tabindex="0" :data-allowance-kind="k"
        @mouseenter="show(k, $event)" @focus="onFocus(k, $event)" @blur="onBlur">
        <span :class="$style.mlabel">{{ KIND_LABEL[k] }}</span>
        <span :class="$style.track"><i :class="levelClass(k)" :style="{ width: widthOf(k) }" /></span>
        <span class="w-num" :class="[$style.mnum, textClass(k)]">{{ lineOf(k) }}</span>
      </div>
    </template>
    <div v-else :class="$style.brow" tabindex="0" :data-allowance-kind="worst" @mouseenter="show(worst!, $event)" @focus="onFocus(worst!, $event)" @blur="onBlur">
      <span :class="$style.blabel">Trade allowance</span>
      <span :class="$style.track"><i :class="levelClass(worst!)" :style="{ width: widthOf(worst!) }" /></span>
      <span class="w-num" :class="[$style.bnum, textClass(worst!)]">{{ barText }}</span>
    </div>
  </div>
  <Teleport to="body">
    <div v-if="open && card" ref="cardEl" :class="[$style.pop, 'w-surface', 'w-corners']" :style="pos" role="tooltip" data-allowance-pop
      @mouseenter="cancelHide" @mouseleave="hideSoon">
      <AllowanceCard :card="card" :game="game" :sync-on="syncOn" :paused-for="pausedFor" :league="league ?? null" />
    </div>
  </Teleport>
</template>

<script setup lang="ts">
// The trade allowance (placement B): a Searches + Item reads meter on Net
// worth, and a thin bar at the bottom of the price check that shows only past
// half (amber from 50%, red from 80%). Hover either for who used it.
import { computed, inject, nextTick, onMounted, onUnmounted, shallowRef, watch } from 'vue'
import { isPoe2Data } from '@/assets/data'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { loadPoe2Exclusions, poe2ExclusionLabels, poe2Exclusions, poe2StashOn } from '../net-worth/poe2-stash-store'
import AllowanceCard from './AllowanceCard.vue'
import { cardFor, KIND_LABEL, levelOf, meterLine, topShare, worstKind, WARN_SHARE, type AllowanceKind } from './allowance'
import { syncPausedUntil, useAllowance } from './store'

defineOptions({ inheritAttrs: false })
defineProps<{ variant: 'meter' | 'bar', league?: string | null }>()
const KINDS: AllowanceKind[] = ['search', 'fetch']

const { allowance, now } = useAllowance()
const poe2 = computed(() => isPoe2Data())
const game = computed(() => poe2.value ? 'PoE 2' : 'PoE 1')
// PoE 1 has no stash sync.
const syncOn = computed(() => poe2.value && poe2StashOn.value === true)
const pausedFor = computed(() => syncPausedUntil.value ? Math.max(0, syncPausedUntil.value - now.value) : 0)
onMounted(() => { if (poe2.value) loadPoe2Exclusions().catch(() => {}) })

const worst = computed(() => worstKind(allowance.value))
const showBar = computed(() => topShare(allowance.value) >= WARN_SHARE && worst.value != null)

const kindOf = (k: AllowanceKind) => allowance.value?.[k] ?? null
const shareOf = (k: AllowanceKind) => kindOf(k)?.blockedUntil ? 1 : kindOf(k)?.fullest?.share ?? 0
const widthOf = (k: AllowanceKind) => `${Math.min(100, Math.round(shareOf(k) * 100))}%`
const levelClass = (k: AllowanceKind) => ({ ok: '', warn: 'warn', bad: 'bad' })[levelOf(shareOf(k))]
const textClass = (k: AllowanceKind) => ({ ok: 'w-dim', warn: 'w-warn', bad: 'w-down' })[levelOf(shareOf(k))]
// No trade call yet this run: the site hasn't said anything.
const lineOf = (k: AllowanceKind) => kindOf(k)?.blockedUntil ? 'Locked' : kindOf(k) ? meterLine(kindOf(k)) : 'no trade calls yet'
const barText = computed(() => worst.value ? `${KIND_LABEL[worst.value]} ${lineOf(worst.value)}` : '')

// ---------- hover card ----------
const anchor = shallowRef<HTMLElement>()
const cardEl = shallowRef<HTMLElement>()
const open = shallowRef(false)
const shownKind = shallowRef<AllowanceKind>('search')
const pos = shallowRef<Record<string, string>>({ visibility: 'hidden' })
const card = computed(() => allowance.value ? cardFor(allowance.value, shownKind.value, poe2ExclusionLabels.value, now.value, syncOn.value, poe2Exclusions.value?.excluded ?? []) : null)
let hideTimer: ReturnType<typeof setTimeout> | undefined

async function show (k: AllowanceKind, e: Event) {
  cancelHide()
  shownKind.value = k
  open.value = true
  pos.value = { visibility: 'hidden', left: '0', top: '0' }
  await nextTick()
  const b = (e.currentTarget as HTMLElement | null)?.getBoundingClientRect() ?? anchor.value?.getBoundingClientRect()
  const el = cardEl.value
  if (!b || !el) return
  const scale = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--w-ui-scale')) || 1
  const c = el.getBoundingClientRect()
  const left = Math.max(4, Math.min(b.left, window.innerWidth - c.width - 4))
  // Above: both spots sit at the bottom of their window.
  const above = b.top - c.height - 4
  const top = above >= 4 ? above : Math.min(b.bottom + 4, window.innerHeight - c.height - 4)
  pos.value = { left: `${left / scale}px`, top: `${top / scale}px` }
}
function onFocus (k: AllowanceKind, e: FocusEvent) {
  if ((e.target as HTMLElement).matches(':focus-visible')) show(k, e).catch(() => {})
}
// Focus moving into the card (its buttons), or the mouse on it, keeps it.
function onBlur (e: FocusEvent) {
  const to = e.relatedTarget as Node | null
  if ((to && cardEl.value?.contains(to)) || cardEl.value?.matches(':hover')) return
  hideSoon()
}
function cancelHide () { clearTimeout(hideTimer); hideTimer = undefined }
// A moment's grace, so the mouse can reach the card's buttons.
function hideSoon () { cancelHide(); hideTimer = setTimeout(hide, 250) }
function hide () { cancelHide(); open.value = false }

const wm = inject<WidgetManager | undefined>('wm', undefined)
watch(() => wm?.active.value, (active) => { if (active === false) hide() })
watch(card, (c) => { if (!c) hide() })
const onScroll = (e: Event) => { if (open.value && !cardEl.value?.contains(e.target as Node)) hide() }
window.addEventListener('blur', hide)
document.addEventListener('scroll', onScroll, true)
onUnmounted(() => {
  hide()
  window.removeEventListener('blur', hide)
  document.removeEventListener('scroll', onScroll, true)
})
</script>

<style module>
.wrap { font-size: var(--w-fs-xs); }
.meterWrap { display: grid; gap: 2px; padding: 4px var(--w-pad) 0; }
.barWrap { padding: 2px var(--w-pad) 3px; border-top: 1px solid var(--w-line); }
.mrow, .brow { display: grid; align-items: center; gap: 8px; cursor: default; outline: none; }
.mrow { grid-template-columns: 5.4rem minmax(4rem, 10rem) auto; }
.brow { grid-template-columns: auto minmax(4rem, 1fr) auto; }
.mrow:focus-visible, .brow:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 1px; }
.mlabel, .blabel { color: var(--w-dim); font-family: var(--w-caps-face); text-transform: var(--w-caps-case); font-size: var(--w-fs-caps); white-space: nowrap; }
.track { height: 4px; background: var(--w-line); border-radius: 2px; overflow: hidden; }
.track > i { display: block; height: 100%; background: var(--w-dim); }
.track > i:global(.warn) { background: var(--w-warn); }
.track > i:global(.bad) { background: var(--w-down); }
.mnum, .bnum { white-space: nowrap; }
.pop { position: fixed; z-index: 9000; padding: 8px 10px; pointer-events: auto; }
</style>
