<template>
  <!-- PoE 2's Style page (PoE 1's Look & sound): the whole filter's text
       size, background and colour strength on top of NeverSink's looks, and
       every step you gave a look of its own, with its reset. -->
  <div :class="$style.wrap" class="w-scroll" data-loot2-style-page>
    <div :class="$style.strip">
      <div :class="$style.controls">
        <span :class="$style.title">Whole filter</span>
        <label v-for="c in CONTROLS" :key="c.key" :class="$style.ctl" :title="c.title">
          <span>{{ c.label }}</span>
          <input type="range" :min="c.min" :max="c.max" step="5" :value="draft[c.key]" :aria-label="c.label" :class="$style.range" :data-loot2-look="c.key"
            @input="draft[c.key] = Number(($event.target as HTMLInputElement).value)"
            @change="commit">
          <span class="w-num" :class="[$style.val, { [$style.moved]: draft[c.key] !== 100 }]">{{ draft[c.key] }}%</span>
        </label>
        <WInfo text="Applies to every rule when the filter is written: NeverSink's, your step looks, your rules and your build's.
- **Size** stays between 18 and 45.
- **Colour** makes every label more muted or more vivid by the same amount, so steps still read apart.

A step's Style editor (open a step on the Loot pages) shows its own look, before these sliders." />
        <span class="grow" />
        <WButton v-if="moved" size="sm" variant="ghost" icon="fas fa-undo" title="Every slider back to 100%" data-loot2-look-reset-all @click="reset">Reset</WButton>
      </div>
      <div :class="$style.samples" aria-label="Preview">
        <span v-for="s in samples" :key="s.key" v-item-tip="{ name: s.text }" :data-loot2-look-sample="s.key">
          <LabelPreview :text="s.text" :actions="s.actions" :visibility="s.visibility" :scale="1.15" />
        </span>
      </div>
    </div>

    <section :class="$style.list" data-loot2-restyled>
      <div :class="$style.head">
        <span :class="$style.title">Steps with your look</span>
        <span class="w-faint text-xs">{{ restyled.length || 'none yet' }}</span>
        <span class="grow" />
        <WButton v-if="restyled.length" size="sm" variant="ghost" icon="fas fa-undo" title="Every step back to NeverSink's look" @click="resetSteps">All back to NeverSink's</WButton>
      </div>
      <WEmpty v-if="!restyled.length" icon="fas fa-palette">Open a step on a Loot page and press Style to give it a look of its own.</WEmpty>
      <div v-for="r in restyled" :key="r.key" :class="$style.row" :data-loot2-restyled-row="r.key">
        <span v-if="r.text" v-item-tip="{ name: r.text }"><LabelPreview :text="r.text" :actions="r.actions" :visibility="r.visibility" /></span>
        <button type="button" :class="$style.name" data-no-item-tip="a filter step's name, not an item" :title="r.step ? 'Open it on its page' : 'Not in NeverSink\'s filter at this strictness'" :disabled="!r.step" @click="r.step && emit('open', { type: r.step.type, tier: r.step.tier })">{{ r.name }}</button>
        <span class="w-faint text-xs">{{ r.what }}</span>
        <span class="grow" />
        <button type="button" class="w-icon-btn" title="Back to NeverSink's look" :aria-label="`${r.name} back to NeverSink's look`" @click="store.resetStepLook(r.key)"><i class="fas fa-undo" /></button>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, reactive, watch } from 'vue'
import { WButton, WEmpty, WInfo, vItemTip } from '../../ui'
import LabelPreview from '../LabelPreview.vue'
import type { FilterAction } from '../parse'
import type { StylePatch } from '../edits'
import type { Look } from '../look'
import { stepItems } from './store'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'
import type { Section2, Step2 } from './sections'

const props = defineProps<{ store: Loot2Store, state: Poe2LootState }>()
const emit = defineEmits<{ (e: 'open', at: { type: string, tier: string }): void }>()

type Key = 'size' | 'background' | 'colour'
const CONTROLS: Array<{ key: Key, label: string, min: number, max: number, title: string }> = [
  { key: 'size', label: 'Text size', min: 50, max: 150, title: 'Every label\'s text size' },
  { key: 'background', label: 'Background', min: 0, max: 100, title: 'How see-through label backgrounds are' },
  { key: 'colour', label: 'Colour', min: 0, max: 150, title: 'Muted (less) or vivid (more) colours, for every label at once' }
]

// The sliders move a draft; letting go writes it (one History step).
const draft = reactive({ size: 100, background: 100, colour: 100 })
watch(() => props.state.look, (l) => { draft.size = l.size; draft.background = l.background; draft.colour = l.colour }, { immediate: true, deep: true })
function commit () {
  const next: Look = { on: true, size: draft.size, background: draft.background, colour: draft.colour }
  if (next.size === 100 && next.background === 100 && next.colour === 100) next.on = false
  props.store.setLook(next)
}
onBeforeUnmount(() => {
  const l = props.state.look
  if (l.size !== draft.size || l.background !== draft.background || l.colour !== draft.colour) commit()
})
const moved = computed(() => draft.size !== 100 || draft.background !== 100 || draft.colour !== 100)
function reset () {
  draft.size = 100
  draft.background = 100
  draft.colour = 100
  commit()
}

// The best shown step of a few classes, as the game will draw it.
const SAMPLE_CLASSES = ['currency', 'waystones', 'uniques', 'gems', 'rares']
const firstItem = (sec: Section2, s: Step2) => stepItems(sec, s)[0] ?? s.bases[0] ?? null
const samples = computed(() => {
  const out: Array<{ key: string, text: string, actions: FilterAction[], visibility: Step2['visibility'] }> = []
  for (const cls of SAMPLE_CLASSES) {
    for (const sec of props.store.sections.value.filter(x => x.cls === cls)) {
      const s = sec.steps.find(st => !st.disabled && st.visibility !== 'Hide' && firstItem(sec, st))
      if (!s) continue
      out.push({ key: s.key, text: firstItem(sec, s)!, actions: s.actions, visibility: s.visibility })
      break
    }
  }
  return out
})

const WORDS: Record<keyof StylePatch, string> = { fontSize: 'size', text: 'text', border: 'border', background: 'background', sound: 'sound', effect: 'beam', icon: 'map icon' }
const restyled = computed(() => Object.entries(props.state.looks).map(([key, patch]) => {
  let step: Step2 | null = null
  let sec: Section2 | null = null
  for (const x of props.store.sections.value) {
    const hit = x.steps.find(s => s.key === key)
    if (hit) { step = hit; sec = x; break }
  }
  const [type, tier] = key.split('|')
  return {
    key,
    step,
    name: sec && step ? `${sec.name} › ${step.name}` : `${type} › ${tier}`,
    text: sec && step ? firstItem(sec, step) : null,
    actions: step?.actions ?? [],
    visibility: step?.visibility ?? 'Show',
    what: (Object.keys(patch) as Array<keyof StylePatch>).map(k => WORDS[k] ?? k).join(', ')
  }
}).sort((a, b) => a.name.localeCompare(b.name)))

function resetSteps () {
  for (const k of Object.keys(props.state.looks)) props.store.resetStepLook(k)
}
</script>

<style module>
.wrap { flex: 1 1 auto; min-width: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 10px; padding: 8px; }
.strip { display: flex; flex-direction: column; gap: 8px; padding: 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel); }
.controls { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 14px; }
.title { font-weight: 600; }
.ctl { display: inline-flex; align-items: center; gap: 6px; font-size: var(--w-fs-sm); color: var(--w-dim); }
.range { width: 7rem; }
.val { width: 4ch; text-align: right; font-size: var(--w-fs-xs); }
.moved { color: var(--w-accent); }
.samples { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; padding: 8px; border-radius: var(--w-r-sm); background: #1a1a1a; }
.list { display: flex; flex-direction: column; gap: 4px; padding: 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel); }
.head { display: flex; align-items: baseline; gap: 8px; }
.row { display: flex; align-items: center; gap: 8px; padding: 3px 4px; border-radius: var(--w-r-sm); }
.row:hover { background: var(--w-panel-2); }
.name { background: none; border: 0; padding: 0; color: var(--w-text); font-size: var(--w-fs-sm); cursor: pointer; text-align: left; }
.name:disabled { cursor: default; color: var(--w-dim); }
.name:not(:disabled):hover { color: var(--w-accent); }
</style>
