<template>
  <!-- PoE 2's History page: each change to your edits, newest first, with
       Undo, Redo and Back to here (PoE 1's History, simpler: PoE 2 has no
       prices or presets to track). -->
  <div :class="$style.wrap" class="w-scroll" data-loot2-history>
    <div class="flex items-center gap-2" :class="$style.head">
      <span :class="$style.title">History</span>
      <span class="w-faint text-xs">newest first</span>
      <span class="grow" />
      <WButton size="sm" variant="ghost" icon="fas fa-undo" :disabled="at === 0" title="Undo" data-tip-keys="Ctrl + Z" data-loot2-undo @click="store.undoStep()">Undo</WButton>
      <WButton size="sm" variant="ghost" icon="fas fa-redo" :disabled="at >= steps.length" title="Redo" data-tip-keys="Ctrl + Y" data-loot2-redo @click="store.redoStep()">Redo</WButton>
    </div>
    <div v-for="r in rows" :key="r.n" :class="[$style.row, { [$style.undone]: r.n >= at }]" data-loot2-history-row>
      <span class="grow min-w-0" :class="$style.lines">
        <span v-for="(c, i) in r.changes.slice(0, 4)" :key="i" class="w-trunc">
          <span v-if="c.item" v-item-tip="itemRefFromName(c.item)" class="w-dim">{{ c.where }}</span>
          <span v-else class="w-dim">{{ c.where }}</span>
          <span class="w-dim"> · </span><span>{{ c.what }}</span>
        </span>
        <span v-if="r.changes.length > 4" class="w-faint text-xs">and {{ r.changes.length - 4 }} more</span>
      </span>
      <span class="w-faint text-xs w-num" :title="new Date(r.ts).toLocaleString()">{{ agoPhrase(r.ts) }}</span>
      <WButton v-if="r.n + 1 !== at" size="sm" variant="ghost" title="Your changes go back to right after this one. You can redo." @click="store.goToStep(r.n + 1)">{{ r.n >= at ? 'Redo to here' : 'Back to here' }}</WButton>
      <WButton v-else size="sm" variant="ghost" @click="store.undoStep()">Undo</WButton>
    </div>
    <div v-if="!rows.length" class="w-faint text-sm" :class="$style.empty">No changes yet. Each change you make shows here, and you can step back to any of them.</div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WButton, agoPhrase, itemRefFromName, vItemTip } from '../../ui'
import { changes2 } from './history2'
import { stepName } from './sections'
import type { Loot2Store } from './store'

const props = defineProps<{ store: Loot2Store }>()

const steps = computed(() => props.store.history.value.steps)
const at = computed(() => props.store.history.value.at)

// "Currency › S", by NeverSink's tags as the editor names them.
function nameOfStep (key: string): string {
  const [type, tier] = key.split('|')
  const sec = props.store.sections.value.find(s => s.type === type)
  const step = sec?.steps.find(s => s.tier === tier)
  return `${sec?.name ?? type} › ${step?.name ?? stepName(tier ?? '')}`
}

const rows = computed(() => steps.value.map((s, n) => ({ n, ts: s.ts, changes: changes2(s.before, s.after, nameOfStep) })).reverse())
</script>

<style module>
.wrap { flex: 1 1 auto; min-width: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 4px; padding: 8px; }
.head { padding-bottom: 4px; }
.title { font-family: var(--w-head); font-size: var(--w-fs-lg); }
.row { display: flex; align-items: center; gap: 8px; padding: 5px 8px; background: var(--w-panel-2); border-radius: var(--w-r-sm); font-size: var(--w-fs-sm); }
.lines { display: flex; flex-direction: column; gap: 1px; }
.undone { opacity: 0.5; }
.empty { padding: 12px 4px; }
</style>
