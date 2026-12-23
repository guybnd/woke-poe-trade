<template>
  <div :class="$style.right" class="w-scroll">
    <section :class="$style.pane">
      <span class="w-group-label" style="padding: 0;">A {{ noun }} must have</span>
      <div class="flex items-center gap-2 text-xs flex-wrap">
        <span class="w-dim">At least</span>
        <WSelect :model-value="String(state.need)" :options="countOptions(6)" title="How many of the ticked mods" @update:model-value="emit('set', { need: Number($event) })" />
        <span class="w-dim">of the {{ ticked }} ticked mods</span>
      </div>
      <div class="flex items-center gap-2 text-xs flex-wrap">
        <span class="w-dim">of them prefixes ≥</span>
        <WSelect :model-value="String(state.pre)" :options="countOptions(3)" :title="`Ticked prefixes a ${noun} needs`" @update:model-value="emit('set', { pre: Number($event) })" />
        <span class="w-dim">suffixes ≥</span>
        <WSelect :model-value="String(state.suf)" :options="countOptions(3)" :title="`Ticked suffixes a ${noun} needs`" @update:model-value="emit('set', { suf: Number($event) })" />
      </div>
      <slot name="totals" />
    </section>
    <!-- Guy's pick (veteran review, 2026-11-24): the trade search first, since it can count; stash text after, only when it fits. -->
    <section :class="$style.pane" :data-testid="`${testid}-trade`">
      <span class="w-group-label" style="padding: 0;">Trade search</span>
      <div class="w-dim text-xs">{{ tradeWords }}. The trade site counts the mods itself, so any number works.</div>
      <div v-if="problem" class="w-warn text-xs">{{ problem }}</div>
      <slot v-else name="trade-note" />
      <WButton size="sm" variant="primary" icon="fas fa-external-link-alt" :disabled="!ticked || !!problem" @click="emit('trade')">Search trade</WButton>
    </section>
    <section :class="$style.pane" :data-testid="`${testid}-search`">
      <div class="flex items-center gap-2">
        <span class="w-group-label flex-1" style="padding: 0;">Stash search</span>
        <WInfo v-if="info && usable" :text="info" />
      </div>
      <div v-if="search.tooLong" class="w-dim text-xs" :data-testid="`${testid}-stash-too-long`">
        Too many mods to fit the stash box: it can't count, so "{{ state.need }} of {{ ticked }}" needs a term for every group of mods. Use the trade search above, or tick fewer mods.
      </div>
      <template v-else>
        <code :class="[$style.regex, { 'w-dim': !search.text }]" :title="search.text">{{ search.text || search.problem || 'Tick mods to build a search' }}</code>
        <div v-if="search.text" :class="$style.meter">
          <span :class="$style.bar"><span :style="{ width: `${Math.min(100, search.length / MAX_SEARCH_LENGTH * 100)}%` }" /></span>
          <span class="w-num w-dim">{{ search.length }} / {{ MAX_SEARCH_LENGTH }}</span>
        </div>
        <div class="flex items-center gap-2 flex-wrap">
          <WButton size="sm" :icon="copied ? 'fas fa-check' : 'far fa-copy'" :disabled="!usable" @click="copy">Copy</WButton>
          <WButton size="sm" icon="fas fa-search" :disabled="!usable" title="Type it into the open stash's search box" @click="paste">Paste in stash</WButton>
        </div>
      </template>
    </section>
  </div>
</template>

<script setup lang="ts">
// The right side of both games' Planner tabs: how many of the ticked mods a
// map or waystone must have, then the trade search and the stash search.
import { computed } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { WButton, WInfo, WSelect } from '../ui'
import { useCopy } from '../ui/copy'
import type { PlanCounts, PlanSearch } from './plan-core'
import { MAX_SEARCH_LENGTH } from './regex'

const props = defineProps<{
  noun: string
  testid: string
  state: PlanCounts
  // How many mods are ticked.
  ticked: number
  // Why the ticked mods can't meet the counts.
  problem: string | null
  tradeWords: string
  search: PlanSearch
  // About the stash text, on its info mark.
  info?: string
}>()
const emit = defineEmits<{ (e: 'set', patch: Partial<Pick<PlanCounts, 'need' | 'pre' | 'suf'>>): void, (e: 'trade'): void }>()

const countOptions = (max: number) => Array.from({ length: max + 1 }, (_, i) => ({ value: String(i), label: String(i) }))

const usable = computed(() => !!props.search.text && !props.search.tooLong)
const { copied, copy: copyText } = useCopy(1200)
async function copy () {
  if (usable.value) await copyText(props.search.text)
}
function paste () {
  if (!usable.value) return
  MainProcess.sendEvent({ name: 'CLIENT->MAIN::user-action', payload: { action: 'stash-search', text: props.search.text } })
}
</script>

<style module>
.right {
  display: flex;
  flex-direction: column;
  min-height: 0;
  min-width: 0;
  background: var(--w-panel-2);
}
.pane {
  display: flex;
  flex-direction: column;
  gap: 7px;
  padding: 10px var(--w-pad);
}
.pane + .pane { border-top: 1px solid var(--w-line); }
.regex {
  font-family: var(--w-mono);
  font-size: var(--w-fs-sm);
  padding: 6px 8px;
  border-radius: var(--w-r-sm);
  background: var(--w-panel);
  border: 1px solid var(--w-line);
  overflow-wrap: anywhere;
  max-height: 8em;
  overflow: auto;
  user-select: text;
}
.meter { display: flex; align-items: center; gap: 8px; font-size: var(--w-fs-xs); }
.bar { flex: 1; height: 4px; border-radius: 2px; background: var(--w-panel-3); overflow: hidden; }
.bar > span { display: block; height: 100%; background: var(--w-up); }
</style>
