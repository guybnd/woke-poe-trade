<template>
  <span v-if="best" ref="chip" :class="[$style.chip, best.profit == null ? $style.unsure : best.profit >= 0 ? $style.good : $style.bad]" tabindex="0" data-imbue-chip
    @mouseenter="show" @mouseleave="hide" @focus="onFocus" @blur="hide">
    Imbue <b class="w-num">{{ coreShort(best.core) }} {{ best.profit == null ? '?' : signed(best.profit) }}</b>
    <span v-if="best.profitChance != null" class="w-faint">· {{ pct(best.profitChance) }}</span>
  </span>
  <Teleport to="body">
    <div v-if="best && open" ref="card" :class="[$style.card, 'w-pc-side', 'w-surface', 'w-corners']" :style="pos" role="tooltip" data-imbue-card
      data-no-item-tip="the support names sit inside this hover card, which can't take a second tooltip">
      <div :class="$style.top">
        <span :class="$style.title">Imbue it?</span>
        <span class="w-dim">a clean level 20 {{ skill }}, <w-price v-if="cleanGem != null" :chaos="cleanGem" :divine="divine" /><template v-else>no poe.ninja price</template></span>
      </div>
      <table :class="$style.outs">
        <thead><tr><th>Soul Core</th><th>Core</th><th>Bad roll</th><th>Profit chance</th><th>Average</th><th>vs cost</th></tr></thead>
        <tbody>
          <tr v-for="r of results" :key="r.core" :class="{ [$style.sel]: r === best }" :data-imbue-core="r.core">
            <td>{{ coreShort(r.core) }}</td>
            <td><w-price :chaos="r.cost" :divine="divine" /></td>
            <td>{{ pct(r.badChance) }}</td>
            <td>{{ r.profitChance == null ? '' : pct(r.profitChance) }}</td>
            <td><w-price :chaos="r.average" :divine="divine" /></td>
            <td :class="tone(r.profit)">{{ r.profit == null ? 'no price' : signed(r.profit) }}</td>
          </tr>
        </tbody>
      </table>
      <div :class="$style.sub">Best rolls with {{ coreShort(best.core) }}</div>
      <table :class="$style.outs">
        <tbody>
          <tr v-for="o of topRolls" :key="o.support" :data-imbue-roll="o.support">
            <td :class="$style[`c_${o.colour}`]">{{ o.support }}</td>
            <td>{{ chance(o.chance) }}</td>
            <td><w-price :chaos="o.chaos" :divine="divine" /></td>
          </tr>
        </tbody>
      </table>
      <div :class="$style.more"><template v-if="best.good > topRolls.length">{{ best.good - topRolls.length }} more supports, then </template>{{ best.bad }} bad rolls: {{ badNames }}</div>
      <div v-if="best.unpriced > 0" :class="$style.foot">{{ pct(best.unpriced) }} of {{ coreShort(best.core) }}'s rolls have under {{ MIN_LISTINGS }} poe.ninja listings and count as 0.</div>
      <div :class="$style.foot">{{ best.good }} supports and {{ best.bad }} bad ones fit {{ skill }} with {{ coreShort(best.core) }} (the game's own link rules). Odds are a community estimate: every outcome equally likely, bad ones included. GGG hasn't published them.</div>
    </div>
  </Teleport>
</template>

<script setup lang="ts">
// Imbue it? on a skill gem's name row (PoE 1): which Soul Core pays on this
// gem, its average result and chance to profit; the cores and best rolls show
// on hover, like the Vaal chip beside it.
import { computed, inject, nextTick, onUnmounted, shallowRef, watch } from 'vue'
import type { ParsedItem } from '@/parser'
import { ItemCategory } from '@/parser'
import type { WidgetManager } from '@/web/overlay/interfaces'
import WPrice from '@/web/woke/ui/WPrice.vue'
import { formatChaos, formatSigned } from '../ui/format'
import { useGemVersions } from '../gem-versions/useVersions'
import { imbueResults, MIN_LISTINGS, type CoreId } from './imbue'
import { loadImbuedPrices, loadSoulCoreData, pricesFor, soulCoreData, useCorePrices } from './useImbue'
import { cleanLevel20 } from './clean-price'
import { useLeagues } from '@/web/background/Leagues'

const props = defineProps<{ item: ParsedItem }>()

const skill = computed(() => props.item.info.refName)
// Soul Cores imbue a level 20 gem. Prices are poe.ninja's for the league
// picked in settings, as the core and clean gem prices are, never the trade
// filter's league.
const leagues = useLeagues()
const league = computed(() => leagues.selectedId.value ?? '')
const eligible = computed(() => {
  const it = props.item
  return it.category === ItemCategory.Gem && !it.isCorrupted && !it.imbuedGem && !it.info.gem?.vaal && (it.gemLevel ?? 0) >= 20
})
// Each check asks again (an hour's prices are kept, so it's free), and only
// for a skill the data knows: a support gem asks for nothing.
function ask () {
  if (!eligible.value) return
  const name = skill.value
  loadSoulCoreData().then(() => { if (soulCoreData.value?.skills[name]) return loadImbuedPrices(league.value) }).catch(() => {})
}
watch([eligible, league, () => props.item], ask, { immediate: true })

const { versions, divine } = useGemVersions(() => props.item, () => league.value)
const corePrices = useCorePrices()
const cleanGem = computed(() => cleanLevel20(versions.value, props.item.quality ?? 0))

const results = computed(() => {
  const data = soulCoreData.value
  const prices = pricesFor(league.value)
  if (!eligible.value || !data || !prices || !data.skills[skill.value]) return []
  const clean = cleanGem.value
  const out = imbueResults({ skill: skill.value, data, prices, corePrices: corePrices.value, cleanGem: clean ?? 0 })
  // No clean gem price (yet): no profit, rather than one that leaves the gem out.
  if (clean == null) for (const r of out) { r.profit = null; r.profitChance = null }
  return out
})
const best = computed(() => results.value[0] ?? null)
const topRolls = computed(() => (best.value?.outcomes ?? []).filter(o => !o.bad).slice(0, 5))
const badNames = computed(() => (best.value?.outcomes ?? []).filter(o => o.bad).map(o => o.support).join(', '))

const SHORT: Record<CoreId, string> = { instability: 'Instability', might: 'Might', finesse: 'Finesse', intellect: 'Intellect' }
const coreShort = (c: CoreId) => SHORT[c]
function signed (n: number): string {
  return formatSigned(n, x => formatChaos(x, divine.value))
}
const pct = (x: number) => `${Math.round(x * 100)}%`
const chance = (x: number) => `${+(x * 100).toFixed(1)}%`
const tone = (d: number | null) => d == null ? 'w-faint' : d > 0 ? 'w-up' : d < 0 ? 'w-down' : ''

const chip = shallowRef<HTMLElement>()
const card = shallowRef<HTMLElement>()
const open = shallowRef(false)
const pos = shallowRef<Record<string, string>>({ visibility: 'hidden' })

async function show () {
  open.value = true
  pos.value = { visibility: 'hidden', left: '0', top: '0' }
  await nextTick()
  const b = chip.value?.getBoundingClientRect()
  const el = card.value
  if (!b || !el) return
  const scale = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--w-ui-scale')) || 1
  const c = el.getBoundingClientRect()
  const left = Math.max(4, Math.min(b.left, window.innerWidth - c.width - 4))
  const below = b.bottom + 4
  const top = below + c.height > window.innerHeight - 4 ? Math.max(4, b.top - c.height - 4) : below
  pos.value = { left: `${left / scale}px`, top: `${top / scale}px` }
}
function hide () {
  open.value = false
}
// Keyboard focus only: a click also focuses the chip, and the window getting
// focus back would reopen the card with the mouse elsewhere.
function onFocus (e: FocusEvent) {
  if ((e.target as HTMLElement).matches(':focus-visible')) show()
}

// Never leave the card over the game.
const wm = inject<WidgetManager | undefined>('wm', undefined)
watch(() => wm?.active.value, (active) => { if (!active) hide() })
watch(() => props.item, hide)
watch(best, (v) => { if (!v) hide() })
const onScroll = () => { if (open.value) hide() }
window.addEventListener('blur', hide)
document.addEventListener('scroll', onScroll, true)
document.addEventListener('dragstart', onScroll, true)
onUnmounted(() => {
  window.removeEventListener('blur', hide)
  document.removeEventListener('scroll', onScroll, true)
  document.removeEventListener('dragstart', onScroll, true)
})
</script>

<style module>
.chip {
  display: inline-flex; align-items: center; gap: 4px; margin-left: 0.5rem; padding: 0 8px;
  border-radius: var(--w-r-pill); line-height: calc(18px * var(--w-text-scale, 1));
  font-size: var(--w-fs-sm); white-space: nowrap; border: 1px solid var(--w-line-strong); cursor: default;
}
.chip:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 1px; }
.good { color: var(--w-fg); background: color-mix(in srgb, var(--w-up) 12%, transparent); border-color: color-mix(in srgb, var(--w-up) 55%, transparent); }
.good b { color: var(--w-up); }
.bad b { color: var(--w-down); }
.unsure b { color: var(--w-dim); }
.card {
  position: fixed; z-index: 1001; width: 27rem; padding: var(--w-s2) var(--w-s3);
  background: var(--w-pc-window); border: 1px solid var(--w-line-strong); border-radius: var(--w-r-md); box-shadow: var(--w-shadow);
  font-family: var(--w-body); font-size: var(--w-fs-sm); color: var(--w-fg);
  zoom: var(--w-ui-scale, 1); pointer-events: none;
  display: grid; gap: 6px;
}
.top { display: flex; align-items: baseline; gap: 6px; flex-wrap: wrap; }
.title { font-family: var(--w-caps-face); font-size: var(--w-fs-md); }
.sub { font-family: var(--w-caps-face); color: var(--w-dim); }
.outs { width: 100%; border-collapse: collapse; font-variant-numeric: tabular-nums; }
.outs th { font-weight: 400; color: var(--w-faint); font-size: var(--w-fs-xs); text-align: right; padding: 1px 4px; border-bottom: 1px solid var(--w-line); white-space: nowrap; }
.outs th:first-child, .outs td:first-child { text-align: left; }
.outs td { padding: 2px 4px; border-bottom: 1px solid var(--w-line-soft); text-align: right; color: var(--w-dim); white-space: nowrap; }
.outs td:first-child { color: var(--w-fg); }
.outs td > * { justify-content: flex-end; }
.sel td { background: color-mix(in srgb, var(--w-accent) 10%, transparent); }
.outs td.c_r { color: var(--w-gem-r); }
.outs td.c_g { color: var(--w-gem-g); }
.outs td.c_b { color: var(--w-gem-b); }
.outs td.c_w { color: var(--w-gem-w); }
.foot { font-size: var(--w-fs-xs); color: var(--w-faint); }
.more { font-size: var(--w-fs-xs); color: var(--w-dim); }
</style>
