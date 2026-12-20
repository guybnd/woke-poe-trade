<template>
  <div :class="$style.card" data-allowance-card>
    <div :class="$style.head">
      <i class="fas fa-exchange-alt" :class="$style.hi" />
      <span :class="$style.title">{{ card.label }}</span>
      <b class="w-num" :class="lvl">{{ card.window.hits }}/{{ card.window.max }}</b>
      <span class="w-dim">in {{ period }}</span>
      <span class="grow" />
      <span class="w-dim" :class="$style.game">{{ game }}</span>
    </div>

    <div v-for="t in card.tools" :key="t.tool" :class="$style.row" :data-allowance-tool="t.tool">
      <i :class="[TOOL_ICON[t.tool], $style.ti]" />
      <span>{{ t.label }}<span v-if="t.tool === 'stash-sync' && pausedFor" class="w-dim"> · paused</span></span>
      <span :class="$style.bar"><i :class="t.tool === 'stash-sync' ? $style.sync : $style.pc" :style="{ width: pct(t.n, toolMax) }" /></span>
      <span class="w-num" :class="$style.n">{{ t.n }}</span>
    </div>

    <template v-if="card.types.length">
      <div :class="$style.sub">{{ card.label }} by item type</div>
      <div v-for="t in card.types" :key="`${t.tool}:${t.key}`" :class="$style.trow" :data-allowance-type="t.key">
        <span v-if="t.item" v-item-tip="{ name: t.item }" class="w-trunc w-rarity-unique" :class="$style.nm">{{ t.label }}</span>
        <span v-else class="w-trunc" :class="[$style.nm, colourOf(t)]" data-no-item-tip="an item type, not an item">{{ t.label }}</span>
        <span :class="$style.bar"><i :class="t.tool === 'stash-sync' ? $style.sync : $style.pc" :style="{ width: pct(t.n, typeMax) }" /></span>
        <span class="w-num" :class="$style.n">{{ t.n }}</span>
        <button v-if="t.canExclude && syncOn" type="button" class="w-btn" :class="$style.ex" :title="`Leave ${t.label.toLowerCase()} out of the stash sync from its next read. Undo in Settings.`" data-allowance-exclude @click="exclude(t.key).catch(() => {})">Exclude</button>
        <span v-else class="w-dim" :class="$style.why">{{ t.tool === 'price-check' ? 'price check' : t.excluded ? 'left out' : '' }}</span>
      </div>
    </template>

    <div v-if="card.blockedFor" :class="$style.warn" data-allowance-locked>
      <i class="fas fa-lock" /> <span>Locked by the trade site for {{ wait(card.blockedFor) }}.</span>
    </div>
    <template v-if="card.advice.length">
      <div v-for="(a, i) in card.advice" :key="i" :class="$style.warn" data-allowance-advice>
        <i class="fas fa-exclamation-triangle" /> <span>{{ a }}</span>
      </div>
    </template>
    <div v-if="syncOn && (card.syncShare > 0 || pausedFor)" :class="$style.acts">
      <button v-if="!pausedFor" type="button" class="w-btn" data-allowance-pause @click="pause(60).catch(() => {})">Pause sync 1 h</button>
      <template v-else>
        <span class="w-dim">Stash sync paused for {{ wait(pausedFor) }}</span>
        <button type="button" class="w-btn" data-allowance-resume @click="pause(0).catch(() => {})">Resume</button>
      </template>
    </div>
    <AllowanceRules />
    <div v-if="!card.advice.length && !card.blockedFor && card.clearsIn" class="w-dim" :class="$style.foot">
      <i class="far fa-clock" /> The {{ period }} window clears within {{ wait(card.clearsIn) }}.
    </div>
  </div>
</template>

<script setup lang="ts">
// The trade allowance's hover card: who used the fullest window, by tool and
// by item type, with Exclude on the stash sync's types and Pause sync.
import { computed, defineAsyncComponent } from 'vue'
import { vItemTip } from '../ui'
import { toast } from '../ui/layer'
import { hostRequest } from '../shared/host'
import { loadPoe2Exclusions, loadPoe2Stash } from '../net-worth/poe2-stash-store'
import { periodLabel, waitLabel, type Card, type Tool, type TypeRow } from './allowance'
import { pauseSync } from './store'

// The trade site's own limits (the old Rate limiting tab), loaded with the card.
const AllowanceRules = defineAsyncComponent(() => import('./AllowanceRules.vue'))

const props = defineProps<{ card: Card, game: string, syncOn: boolean, pausedFor: number, league: string | null }>()

const TOOL_ICON: Record<Tool, string> = { 'price-check': 'fas fa-search-dollar', 'stash-sync': 'fas fa-sync-alt', 'other': 'fas fa-th-large' }

const lvl = computed(() => props.card.level === 'bad' ? 'w-down' : props.card.level === 'warn' ? 'w-warn' : '')
const period = computed(() => periodLabel(props.card.window.period))
const toolMax = computed(() => Math.max(1, ...props.card.tools.map(t => t.n)))
const typeMax = computed(() => Math.max(1, ...props.card.types.map(t => t.n)))
const pct = (n: number, max: number) => `${Math.round(n / max * 100)}%`
const wait = waitLabel

// Game colours for the kinds that have one.
function colourOf (t: TypeRow): string {
  const k = t.key.toLowerCase()
  if (t.tool === 'stash-sync') return k === 'gem' ? 'w-rarity-gem' : k === 'card' ? 'w-rarity-divination' : k === 'currency' ? 'w-rarity-currency' : ''
  if (k.startsWith('rare ')) return 'w-rarity-rare'
  if (k.startsWith('magic ')) return 'w-rarity-magic'
  if (k === 'skill gems') return 'w-rarity-gem'
  if (k === 'divination cards') return 'w-rarity-divination'
  if (k === 'currency') return 'w-rarity-currency'
  return ''
}

async function exclude (key: string) {
  await hostRequest('poe2-sync-exclusions', { category: key, excluded: true }, 15_000)
  await loadPoe2Exclusions()
  if (props.league) loadPoe2Stash(props.league).catch(() => {})
  toast('Left out of the stash sync', { undo: () => { include(key).catch(() => {}) } })
}
async function include (key: string) {
  await hostRequest('poe2-sync-exclusions', { category: key, excluded: false }, 15_000)
  await loadPoe2Exclusions()
  if (props.league) loadPoe2Stash(props.league).catch(() => {})
}

async function pause (minutes: number) {
  await pauseSync(minutes)
}
</script>

<style module>
.card { display: grid; gap: 4px; min-width: 19rem; max-width: 24rem; font-size: var(--w-fs-sm); }
.head { display: flex; align-items: baseline; gap: 6px; padding-bottom: 4px; border-bottom: 1px solid var(--w-line); margin-bottom: 2px; }
.hi { color: var(--w-dim); font-size: var(--w-fs-xs); }
.title { font-family: var(--w-label); }
.game { font-size: var(--w-fs-xs); }
.row { display: grid; grid-template-columns: 1rem 7rem minmax(3rem, 1fr) 2rem; gap: 6px; align-items: center; }
.ti { color: var(--w-dim); font-size: var(--w-fs-xs); text-align: center; }
.trow { display: grid; grid-template-columns: minmax(6rem, 9rem) minmax(3rem, 1fr) 2rem minmax(4.6rem, auto); gap: 6px; align-items: center; }
.nm { min-width: 0; }
.bar { height: 5px; background: var(--w-line); border-radius: 2px; overflow: hidden; }
.bar > i { display: block; height: 100%; }
.pc { background: var(--w-accent); }
.sync { background: var(--w-r-gem, #1ba29b); }
.n { text-align: right; }
.sub { margin-top: 4px; color: var(--w-dim); font-family: var(--w-caps-face); text-transform: var(--w-caps-case); font-size: var(--w-fs-caps); }
.ex { justify-self: end; padding: 0 6px; font-size: var(--w-fs-xs); line-height: 1.6; }
.why { justify-self: end; font-size: var(--w-fs-xs); }
.warn { display: flex; gap: 6px; align-items: baseline; color: var(--w-warn); margin-top: 2px; }
.acts { display: flex; gap: 6px; align-items: center; margin-top: 2px; }
.acts :global(.w-btn) { padding: 0 8px; font-size: var(--w-fs-xs); line-height: 1.8; }
.foot { font-size: var(--w-fs-xs); margin-top: 2px; }
</style>
