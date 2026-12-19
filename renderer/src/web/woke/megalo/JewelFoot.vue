<template>
  <div :class="$style.pin">
    <div :class="$style.foot" :data-qa="`${qa}-foot`">
      <slot />
      <span v-if="rule" :class="$style.rule" :title="tip" :data-qa="`${qa}-rule`">
        <template v-if="rule.must"><span :class="$style.lk"><i class="fas fa-lock" aria-hidden="true" />{{ rule.must }}</span><span v-if="rule.text" :class="$style.plus">+</span></template>
        <span v-html="ruleHtml" />
      </span>
      <label v-if="maxDiv !== undefined" :class="$style.max" title="Highest price, in divines. Empty: any price.">
        <img :src="coin" alt="" :class="$style.coin">
        <input :class="$style.num" type="number" min="0" step="0.5" placeholder="any" :value="maxDiv ?? ''"
          aria-label="Highest price in divines" :data-qa="`${qa}-max`" @keydown.stop @change="setMax(($event.target as HTMLInputElement).value)">
      </label>
      <span :class="$style.end" />
      <WButton v-if="clearable !== undefined" size="sm" variant="ghost" icon="fas fa-eraser" :disabled="!clearable" title="Clear the picks" aria-label="Clear" :data-qa="`${qa}-clear`" @click="emit('clear')" />
      <span v-if="getLink" :data-qa="`${qa}-save-search`"><SaveSearchButton :get-link="getLink" :suggest-name="suggestName" @saved="emit('saved', $event)" /></span>
      <slot name="extra" />
      <WButton size="sm" variant="primary" :disabled="!canSearch" :title="searchTip" :data-qa="`${qa}-search`" @click="emit('search')">{{ searchLabel ?? 'Search' }}<i v-if="external" class="fas fa-up-right-from-square" :class="$style.ext" aria-hidden="true" /></WButton>
    </div>
    <div v-if="warn" :class="$style.warn" :data-qa="`${qa}-warn`"><i class="fas fa-exclamation-circle" aria-hidden="true" /> {{ warn }}</div>
    <!-- The rule's sentence, for tests and screen readers; seen in the chip's hover. -->
    <span :class="$style.sr" :data-qa="`${qa}-summary`">{{ tip }}</span>
  </div>
</template>

<script setup lang="ts">
// One search bar for every jewel tool (Guy's pick, jewel polish 1): the tab's
// own switches, the rule as one chip ("lock 1 + 1 of 6", its sentence in the
// hover), the max price box with the coin, then Clear, Save and Search in the
// same place on every tab and in both games.
import { computed } from 'vue'
import { WButton } from '../ui'
import { coinSrc } from '../ui/coins'
import SaveSearchButton from '../trade-searches/SaveSearchButton.vue'

const props = defineProps<{
  qa: string
  // Must-haves, then the rest of the rule ("1 of 6", "weight 180+").
  rule?: { must?: number, text: string } | null
  // The rule in words (the hover).
  tip: string
  // undefined: no price box.
  maxDiv?: number | null
  // undefined: no Clear.
  clearable?: boolean
  canSearch: boolean
  searchLabel?: string
  searchTip?: string
  // The main button opens the trade site.
  external?: boolean
  warn?: string | null
  getLink?: () => string
  suggestName?: () => string
}>()
const emit = defineEmits<{
  (e: 'update:maxDiv', v: number | null): void
  (e: 'clear' | 'search'): void
  (e: 'saved', name: string): void
}>()

const coin = computed(() => coinSrc('div'))
// "1 of 6" with the first number bold.
const ruleHtml = computed(() => (props.rule?.text ?? '').replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/^(\S+)/, '<b>$1</b>'))
function setMax (raw: string) { const v = Number(raw); emit('update:maxDiv', raw.trim() === '' || !(v > 0) ? null : v) }
</script>

<style module>
.pin { position: sticky; bottom: 0; z-index: 2; display: grid; grid-template-columns: minmax(0, 1fr); gap: 4px; padding-bottom: 4px; background: var(--w-panel-solid-base, #13110f); }
.foot { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; border-top: 1px solid var(--w-line); padding-top: 6px; }
.end { margin-left: auto; }
.rule {
  display: inline-flex; align-items: center; gap: 4px; padding: 0 7px; height: var(--w-ctl-h);
  border: 1px solid var(--w-line-strong); border-radius: 2px; color: var(--w-fg); white-space: nowrap; font-variant-numeric: tabular-nums;
}
.rule b { color: var(--w-gold-hi); font-weight: 700; }
.lk { display: inline-flex; align-items: center; gap: 3px; color: var(--w-gold-hi); }
.lk i { font-size: 0.75em; }
.plus { color: var(--w-dim); }
.max { display: inline-flex; align-items: center; gap: 4px; padding: 0 4px; background: var(--w-well); border: 1px solid var(--w-well-line); height: var(--w-ctl-h); }
.coin { width: calc(16px * var(--w-text-scale, 1)); height: calc(16px * var(--w-text-scale, 1)); }
.num {
  width: 3.4em; background: transparent; border: 0; color: var(--w-fg); outline: none;
  font: inherit; font-variant-numeric: tabular-nums; padding: 0;
}
.ext { margin-left: 5px; font-size: 0.8em; }
.warn { color: var(--w-bad-fg, var(--w-down)); }
.sr { position: absolute; width: 1px; height: 1px; overflow: hidden; clip: rect(0 0 0 0); white-space: nowrap; }
</style>
