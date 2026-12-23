<template>
  <!-- The stash search as one card (Guy's pick A, map mods polish 2026-12-19),
       the same in PoE 1 (Maps, Heist, Charts) and PoE 2 (Waystones, Tablets):
       the meter sits on the box, what was trimmed or is too long shows as
       chips you can click, and Copy, Paste and Save share one row. -->
  <section :class="$style.card">
    <div :class="$style.head">
      <span class="w-group-label" style="padding: 0;">Stash search</span>
      <WSegmented :model-value="highlight" :options="highlightOptions" :title="highlightTitle"
        @update:model-value="emit('highlight', $event as 'good' | 'bad')" />
    </div>
    <div :class="[$style.box, { [$style.over]: tooLong }]">
      <code :class="[$style.regex, { 'w-dim': !text }]" :title="text">{{ text || emptyText }}</code>
      <div :class="$style.foot">
        <span :class="$style.bar"><span :class="{ [$style.barOver]: tooLong }" :style="{ width: meterWidth }" /></span>
        <span class="w-num" :class="tooLong ? 'w-down' : 'w-dim'" :title="`${length} of the ${MAX_SEARCH_LENGTH} characters the stash search box takes`">{{ length }}/{{ MAX_SEARCH_LENGTH }}</span>
      </div>
    </div>
    <div v-if="tooLong || dropped.length || missing.length" :class="$style.chips" data-testid="map-search-problems">
      <template v-if="tooLong">
        <span :class="[$style.pill, $style.down]" data-testid="map-search-too-long">+{{ length - MAX_SEARCH_LENGTH }} too long</span>
        <span class="w-dim text-xs">Biggest</span>
        <button v-for="c in costliest" :key="c.key" type="button" :class="$style.pill" class="w-focusable"
          :title="`${c.key}\nSearched as &quot;${c.token}&quot;, ${c.cost} characters. Click to show it in the list`"
          @click="emit('jump', c.key)"><span class="w-trunc" :class="$style.pillText">{{ c.label }}</span> <span class="w-num">{{ c.cost }}</span></button>
      </template>
      <button v-else-if="dropped.length" type="button" :class="[$style.pill, $style.warn]" class="w-focusable" data-testid="map-search-trimmed"
        :title="`Left out to fit:\n${dropped.join('\n')}\n\nClick to list them`" @click="emit('show-dropped')">
        <i class="fas fa-cut" /> {{ dropped.length }} trimmed
      </button>
      <span v-if="missing.length" :class="[$style.pill, $style.warn]" :title="`No unique text found for:\n${missing.join('\n')}`">
        <i class="fas fa-exclamation-triangle" /> {{ missing.length }} can't be searched
      </span>
    </div>

    <template v-if="naming">
      <form :class="$style.savebox" data-layout-ok="the name box wraps its buttons to a second line on a narrow pane (flex-wrap)" @submit.prevent="confirmSave">
        <span class="text-xs w-accent">{{ existingName ? 'Rename' : target ? 'Overwrite' : 'Save as' }}</span>
        <WField ref="nameField" v-model="saveName" :clear-on-esc="false" :class="$style.saveName" label="Name in the Regex library" />
        <button v-if="!existingName && saves.length" type="button" :class="$style.pickBtn" class="w-focusable"
          :aria-expanded="pickOpen" title="Pick a saved search to overwrite" aria-label="Saved searches"
          @click="pickOpen = !pickOpen"><i class="fas" :class="pickOpen ? 'fa-chevron-up' : 'fa-chevron-down'" /></button>
        <span :class="$style.saveBtns">
          <WButton size="sm" variant="primary" :disabled="!saveName.trim()" @click="confirmSave">{{ saveVerb }}</WButton>
          <WButton size="sm" variant="ghost" @click="naming = false">Cancel</WButton>
        </span>
      </form>
      <div v-if="pickOpen && saves.length" :class="$style.picks" class="w-scroll" role="listbox" aria-label="Saved searches to overwrite">
        <button v-for="(e, i) in saves" :key="i" type="button" role="option" :aria-selected="target === e"
          :class="[$style.pick, { [$style.picked]: target === e }]" class="w-focusable" :title="e.text" @click="pick(e)">
          <span class="w-trunc">{{ e.name }}</span>
          <code class="w-trunc w-faint">{{ e.text }}</code>
        </button>
      </div>
      <div class="w-faint text-xs">
        <template v-if="existingName">Already saved as "{{ existingName }}".</template>
        <template v-else-if="target">Replaces the search saved as "{{ target.name }}". Its notes and hotkey stay.</template>
        <template v-else-if="saves.length">Goes into the Regex library under {{ library }}. The arrow picks a saved one to overwrite.</template>
        <template v-else>Goes into the Regex library under {{ library }}. Enter saves.</template>
      </div>
    </template>
    <div v-else :class="$style.actions">
      <WButton size="sm" variant="primary" :icon="copied ? 'fas fa-check' : 'far fa-copy'" :disabled="!text" @click="copy">Copy</WButton>
      <WButton size="sm" icon="fas fa-search" :disabled="!text" title="Paste in stash: type it into the open stash's search box" @click="paste">
        Paste<WKbd v-if="pasteKey" :keys="pasteKey" :class="$style.kbd" />
      </WButton>
      <WButton size="sm" variant="ghost" icon="far fa-bookmark" :disabled="!text" title="Keep this search in the Regex library" @click="startSave">Save…</WButton>
      <span class="flex-1" />
      <button type="button" :class="[$style.trim, { [$style.trimOn]: autoTrim }]" class="w-focusable" :aria-pressed="autoTrim" aria-label="Trim to fit"
        :title="`Trim to fit: ${autoTrim ? 'on' : 'off'}. ${trimTitle}`" @click="emit('trim', !autoTrim)"><i class="fas fa-cut" /></button>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed, nextTick, shallowRef, watch } from 'vue'
import type { ComponentPublicInstance } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { WButton, WField, WKbd, WSegmented, toast } from '../ui'
import { useCopy } from '../ui/copy'
import { SAVE_MESSAGE, renameSavedRegex, replaceSavedRegex, saveToRegexLibrary, savedRegexName } from '../regex-library/save'
import { regexesIn } from '../regex-library/folders'
import type { RegexEntry } from '../regex-library/widget'
import { MAX_SEARCH_LENGTH, tokenCost } from './regex'

const props = defineProps<{
  text: string
  length: number
  tooLong: boolean
  // The mods left out to fit, and those with no text of their own.
  dropped: string[]
  missing: string[]
  // Each rated mod's search token, for the "Biggest" chips.
  tokens: Record<string, string>
  highlight: 'good' | 'bad'
  highlightOptions: Array<{ value: string, label: string }>
  highlightTitle: string
  autoTrim: boolean
  trimTitle: string
  emptyText: string
  // The Regex library folder a save goes in, and the name it starts with.
  library: string
  defaultName: string
  pasteKey?: string | null
}>()
const emit = defineEmits<{
  (e: 'highlight', v: 'good' | 'bad'): void
  (e: 'trim', v: boolean): void
  (e: 'jump', key: string): void
  (e: 'show-dropped'): void
}>()

const meterWidth = computed(() => `${Math.min(100, props.length / MAX_SEARCH_LENGTH * 100)}%`)

// The three rated mods that cost the most characters.
const costliest = computed(() => Object.entries(props.tokens)
  .map(([key, token]) => ({ key, token, cost: tokenCost(token), label: key.replace(/#/g, 'N') }))
  .sort((a, b) => b.cost - a.cost)
  .slice(0, 3))

const { copied, copy: copyText } = useCopy(1200)
async function copy () { await copyText(props.text) }
function paste () {
  MainProcess.sendEvent({ name: 'CLIENT->MAIN::user-action', payload: { action: 'stash-search', text: props.text } })
}

// Save asks for a name first. A string that's already saved offers to rename
// it. Picking one of the folder's saved searches, or typing its name, overwrites it.
const naming = shallowRef(false)
const saveName = shallowRef('')
const existingName = shallowRef<string | null>(null)
const nameField = shallowRef<ComponentPublicInstance | null>(null)
const pickOpen = shallowRef(false)
const saves = computed(() => naming.value && existingName.value == null ? regexesIn(props.library) : [])
const target = computed(() => {
  const name = saveName.value.trim().toLowerCase()
  return name ? saves.value.find(e => e.name.trim().toLowerCase() === name) ?? null : null
})
const saveVerb = computed(() => existingName.value != null ? 'Rename' : target.value ? 'Overwrite' : 'Save')
function pick (e: RegexEntry) {
  saveName.value = e.name
  pickOpen.value = false
}
async function startSave () {
  if (!props.text) return
  existingName.value = savedRegexName(props.text)
  saveName.value = existingName.value ?? props.defaultName
  pickOpen.value = false
  naming.value = true
  await nextTick()
  const input = (nameField.value?.$el as HTMLElement | undefined)?.querySelector('input')
  input?.focus()
  input?.select()
}
function confirmSave () {
  const name = saveName.value.trim()
  if (!name || !props.text) return
  if (existingName.value != null) {
    toast(renameSavedRegex(props.text, name) ? `Renamed to "${name}"` : SAVE_MESSAGE['module-off'])
  } else if (target.value) {
    const old = target.value.name
    toast(replaceSavedRegex(target.value, props.text) ? `Overwrote "${old}"` : SAVE_MESSAGE['module-off'])
  } else {
    toast(SAVE_MESSAGE[saveToRegexLibrary({ name, text: props.text, category: props.library })])
  }
  naming.value = false
}
// A changed search is a different string, and another tab another folder: start over.
watch(() => [props.text, props.library], () => { naming.value = false })
</script>

<style module>
.card { display: flex; flex-direction: column; gap: 7px; padding: 10px var(--w-pad); }
/* The label over the highlight switch: side by side they overflow the
   narrow right pane (PoE 2's "Waystones to run / to skip"). */
.head { display: flex; flex-direction: column; align-items: flex-start; gap: 5px; }
.box {
  display: flex; flex-direction: column; gap: 5px; padding: 6px 8px 4px; border-radius: var(--w-r-sm);
  background: var(--w-well, var(--w-panel)); border: 1px solid var(--w-well-line, var(--w-line)); box-shadow: var(--w-well-shadow, none);
}
.box.over { border-color: color-mix(in srgb, var(--w-down) 60%, transparent); }
.regex {
  font-family: var(--w-mono); font-size: var(--w-fs-sm); overflow-wrap: anywhere;
  max-height: 6.5em; overflow: auto; user-select: text;
}
.foot { display: flex; align-items: center; gap: 8px; font-size: var(--w-fs-xs); }
.bar { flex: 1; height: 3px; border-radius: 2px; background: var(--w-panel-3); overflow: hidden; }
.bar > span { display: block; height: 100%; background: var(--w-up); }
.bar > span.barOver { background: var(--w-down); }
.chips { display: flex; align-items: center; gap: 5px; flex-wrap: wrap; }
.pill {
  display: inline-flex; align-items: center; gap: 4px; max-width: 100%; padding: 0 7px; font-size: var(--w-fs-xs); line-height: 1.6;
  border-radius: var(--w-r-pill); border: 1px solid var(--w-line); color: var(--w-dim); white-space: nowrap;
}
button.pill:hover { color: var(--w-fg); border-color: var(--w-line-strong); }
.pillText { max-width: 13em; }
.pill.warn { color: var(--w-warn); border-color: color-mix(in srgb, var(--w-warn) 45%, transparent); background: color-mix(in srgb, var(--w-warn) 10%, transparent); }
.pill.down { color: var(--w-down); border-color: color-mix(in srgb, var(--w-down) 50%, transparent); background: color-mix(in srgb, var(--w-down) 12%, transparent); }
.actions { display: flex; align-items: center; gap: 6px; }
.kbd { margin-left: 6px; }
.trim {
  width: 26px; height: 24px; flex: none; display: inline-flex; align-items: center; justify-content: center;
  border-radius: var(--w-r-sm); border: 1px solid var(--w-chip-line, var(--w-line)); background: var(--w-chip-ground, transparent);
  color: var(--w-dim); font-size: var(--w-fs-xs);
}
.trim:hover { color: var(--w-fg); border-color: var(--w-frame-hi, var(--w-line-strong)); }
.trimOn { color: var(--w-gold-hi, var(--w-accent)); background: var(--w-chip-on, var(--w-accent-soft)); border-color: var(--w-frame-hi, var(--w-accent)); }
.savebox {
  display: flex; align-items: center; gap: 6px; padding: 5px 6px; border-radius: var(--w-r-sm);
  border: 1px solid var(--w-accent); background: var(--w-accent-soft); flex-wrap: wrap;
}
/* The name keeps room to read; the buttons drop to a second row when the pane is narrow. */
.saveName { flex: 1 1 9rem; }
.saveBtns { display: flex; gap: 6px; margin-left: auto; }
.pickBtn {
  width: 24px; height: 24px; flex: none; border-radius: var(--w-r-sm); border: 1px solid var(--w-line);
  background: var(--w-panel); color: var(--w-dim); font-size: var(--w-fs-xs);
}
.pickBtn:hover, .pickBtn[aria-expanded="true"] { color: var(--w-fg); border-color: var(--w-line-strong); }
/* flex: none: else the opening card's glide squashes the list to nothing, and a
   scroll in that moment slides the rows from under the pointer. */
.picks { flex: none; display: flex; flex-direction: column; max-height: 10rem; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel); }
.pick {
  display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 8px; padding: 4px 8px;
  text-align: left; font-size: var(--w-fs-sm); border-bottom: 1px solid var(--w-line-soft);
}
.pick:last-child { border-bottom: 0; }
.pick:hover { background: var(--w-panel-2); }
.pick code { font-family: var(--w-mono); font-size: var(--w-fs-xs); }
.picked { color: var(--w-accent); }
</style>
