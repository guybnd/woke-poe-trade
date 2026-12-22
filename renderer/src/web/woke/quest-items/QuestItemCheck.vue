<template>
  <!-- The price check on a quest item: its card (quest-items.ts) in place of
       "Unknown item". Quest items can't be traded, so there's no price. -->
  <div :class="$style.wrap" data-quest-item-check :data-quest-view="view" data-no-item-tip="quest item card: its own tooltip is in the card">
    <LookupDetail v-if="card" :card="card" :divine="null" />
    <!-- Read failed: say so, with Try again (never "no notes"). -->
    <WBanner v-else-if="view === 'failed'" tone="error" :class="$style.banner" data-quest-failed>
      Couldn't read the quest item notes
      <template #actions><WButton size="sm" icon="fas fa-redo" data-quest-retry @click="load">Try again</WButton></template>
    </WBanner>
    <template v-else>
      <!-- The card's head: art when the app has it, the quest-green name, "Quest item". -->
      <div :class="$style.head">
        <WIcon v-if="art" :src="art" size="lg" />
        <span v-else-if="view === 'loading'" :class="[$style.bar, $style.artBox]" />
        <div :class="$style.headText">
          <span :class="$style.name">{{ name }}</span>
          <span :class="$style.tag">Quest item<span v-if="view === 'no-notes'" class="w-chip" :class="$style.noNotes" data-quest-no-notes>No notes yet</span></span>
        </div>
      </div>
      <!-- Loading: grey lines where the card's rows land. -->
      <div v-if="view === 'loading'" aria-busy="true" aria-label="Loading" data-quest-loading>
        <div v-for="w in [78, 64, 70]" :key="w" :class="$style.line"><span :class="$style.bar" :style="{ width: `${w}%` }" /></div>
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, shallowRef, watch } from 'vue'
import LookupDetail from '../search/LookupDetail.vue'
import { WBanner, WButton, WIcon } from '../ui'
import { itemArt } from '../ui/game-icons'
import { findQuestItem, loadQuestItems, questCard, questView } from './quest-items'
import type { QuestTable } from './quest-items'

const props = defineProps<{ name: string, game: 'poe1' | 'poe2' }>()
const table = shallowRef<QuestTable | null>(null)
const failed = shallowRef(false)
// A failed read drops its job (loadQuestItems), so this reads the file again.
function load () {
  const game = props.game
  failed.value = false
  loadQuestItems(game)
    .then(t => { if (props.game === game) table.value = t })
    .catch(() => { if (props.game === game) failed.value = true })
}
// Again on each new item while the table isn't in: a failed read gets retried.
watch(() => [props.game, props.name] as const, ([game], old) => {
  if (table.value && old?.[0] === game) return
  if (old?.[0] !== game) table.value = null
  load()
}, { immediate: true })
const view = computed(() => questView(table.value, failed.value, props.name))
const item = computed(() => findQuestItem(table.value, props.name))
// No Copy name button here: the price check has its own item buttons.
const card = computed(() => item.value ? { ...questCard(item.value), actions: [] } : null)
// The head's art before (or without) the notes: whatever art the app has for the name.
const art = computed(() => itemArt({ name: props.name }))
</script>

<style module>
.wrap {
  padding: var(--w-s3) var(--w-s4);
}
.banner { margin: 0 calc(-1 * var(--w-s4)); }
/* Same head as LookupDetail's title, so the card lands without a jump. */
.head { display: flex; align-items: center; gap: var(--w-s2); margin-bottom: var(--w-s2); }
.headText { display: grid; min-width: 0; }
.name { font-size: var(--w-fs-lg); color: var(--w-r-quest); }
.tag { display: inline-flex; align-items: center; gap: var(--w-s2); font-size: var(--w-fs-sm); color: var(--w-dim); }
/* Faint: a fact about the notes, not an error. */
.noNotes { opacity: .75; }
.line { display: flex; align-items: center; min-height: var(--w-row-h); border-bottom: 1px solid var(--w-line-soft); }
.bar {
  display: block; height: 10px; border-radius: var(--w-r-sm);
  position: relative; overflow: hidden; background: var(--w-panel-2);
}
/* The sweep moves on its own layer (transform), so the bar isn't repainted
   every frame: a 4x-wide strip of 2x-wide gradient tiles slides one tile. */
.bar::after {
  content: ''; position: absolute; top: 0; bottom: 0; left: 0; width: 400%;
  background: linear-gradient(90deg, var(--w-panel-2), var(--w-panel-3), var(--w-panel-2)) 0 0 / 50% 100% repeat-x;
  animation: shimmer 1.4s linear infinite;
}
@keyframes shimmer { from { transform: translateX(-50%); } to { transform: none; } }
@media (prefers-reduced-motion: reduce) { .bar::after { animation: none; transform: translateX(-50%); } }
.artBox { width: var(--w-icon-lg); height: var(--w-icon-lg); flex: none; }
</style>
