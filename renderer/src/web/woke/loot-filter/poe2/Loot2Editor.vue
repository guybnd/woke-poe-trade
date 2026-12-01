<template>
  <!-- PoE 2's loot filter editor: NeverSink's PoE 2 filter at your strictness,
       the Loot tab's rail of loot classes on the left (PoE 1's layout A), the
       picked class's sections, each on its ruler, on the right. -->
  <WPanel title="Loot filter" icon="wisdom" width="52rem" height="36rem" :scroll="false" fill data-loot2-editor>
    <template v-if="store.error.value" #banner>
      <WBanner>{{ store.error.value }}<template #actions><WButton size="sm" @click="store.load()">Retry</WButton></template></WBanner>
    </template>
    <template v-else-if="store.newFile.value" #banner>
      <WBanner>Saved as a new filter file. The game only sees new filters after a refresh: in Options › Game, press the refresh button by the item filter list, then pick "{{ stem(state.output) }}".</WBanner>
    </template>
    <div :class="$style.top">
      <span class="text-xs w-dim">Strictness</span>
      <WSegmented :model-value="String(state.ns.level)" :options="levelOptions" data-loot2-level @update:model-value="v => store.setLevel(Number(v))" />
      <span class="grow" />
      <span class="text-xs w-dim">Style</span>
      <WSelect :model-value="state.ns.style" :options="styleOptions" data-loot2-style @update:model-value="store.setStyle" />
      <span class="text-xs w-faint w-num" :title="store.updateWaiting.value ? `NeverSink ${state.ns.latest} is out` : 'NeverSink\'s PoE 2 filter, from GitHub'">NeverSink {{ state.ns.version ?? '…' }}</span>
      <WButton v-if="store.updateWaiting.value" size="sm" variant="ghost" icon="fas fa-download" @click="store.updateNeverSink()">Update to {{ state.ns.latest }}</WButton>
    </div>
    <div :class="$style.wrap">
      <nav :class="$style.rail" class="w-scroll" aria-label="Loot classes" data-no-item-tip="loot class names, not items">
        <button v-for="k in classes" :key="k.id" type="button" :class="$style.cls" :aria-pressed="k.id === sel" :data-loot2-class="k.id" @click="sel = k.id">
          <WIcon v-if="k.art" :item="k.art" :title="k.name" :fallback="k.fa" />
          <i v-else :class="[k.fa, $style.fa]" aria-hidden="true" />
          <span :class="$style.name">{{ k.name }}</span>
          <span :class="$style.state">{{ hiddenIn(k.id) }}</span>
        </button>
      </nav>
      <div :class="$style.main" class="w-scroll">
        <WSkeleton v-if="store.loading.value && !store.source.value" :rows="5" />
        <template v-else>
          <Loot2Section v-for="s in shown" :key="`${s.type}:${state.ns.level}`" :section="s" :store="store" :state="state" :focus-tier="focus?.type === s.type ? focus.tier : null" />
          <WEmpty v-if="!shown.length && store.source.value" :art="{ item: 'Orb of Chance' }">NeverSink's filter has no rules here at this strictness.</WEmpty>
        </template>
      </div>
    </div>
    <template #footer>
      <span class="text-xs w-dim" data-loot2-changes>{{ store.changes.value ? `${store.changes.value} change${store.changes.value === 1 ? '' : 's'} of yours` : 'NeverSink as is' }}</span>
      <WButton v-if="store.changes.value" size="sm" variant="ghost" icon="fas fa-undo" title="Back to NeverSink's filter as it is" @click="store.resetAll()">Undo all</WButton>
      <span v-if="store.buildBlocks.value.length" class="text-xs w-faint" data-loot2-build
        title="Rules from your active PoB build, at the top of the filter. Turn them on or off in PoB builds › Filter.">
        <i class="fas fa-diagram-project" /> {{ store.buildBlocks.value.length }} build rule{{ store.buildBlocks.value.length === 1 ? '' : 's' }}
      </span>
      <span class="grow" />
      <template v-if="noAppDone">
        <span class="text-xs w-dim" data-loot2-noapp-saved>Saved {{ noAppDone.name }}, {{ LEVEL_NAMES[noAppDone.level] }}<template v-if="noAppDone.created">. Refresh the item filter list in game to pick it</template></span>
        <WButton v-if="!noAppDone.created" size="sm" variant="ghost" title="Type /itemfilter in chat now to play on the no-app copy" data-loot2-noapp-use @click="useNoApp">Use it now</WButton>
      </template>
      <template v-else>
        <span v-if="!store.dirty.value && state.savedSig != null" class="text-xs w-faint">Saved to {{ state.output }}</span>
        <WButton size="sm" variant="ghost" icon="fas fa-file-export" :disabled="!store.doc.value || store.exportingNoApp.value" data-loot2-noapp
          title="A copy one Strictness looser, in a file of its own, to play on without woke running. Your woke filter stays as it is." @click="exportNoApp">No-app copy</WButton>
      </template>
      <WButton v-if="store.pendingReload.value && !store.newFile.value" size="sm" variant="ghost" icon="fas fa-sync" @click="store.reloadInGame()">Reload in game</WButton>
      <WButton size="sm" variant="primary" :disabled="!store.doc.value || store.saving.value || (!store.dirty.value && state.savedSig != null)" data-loot2-save @click="saveAndReload">
        {{ state.savedSig == null ? 'Save filter' : 'Save' }}
      </WButton>
    </template>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, onUnmounted, ref, shallowRef, watch } from 'vue'
import { WBanner, WButton, WEmpty, WIcon, WPanel, WSegmented, WSelect, WSkeleton } from '../../ui'
import Loot2Section from './Loot2Section.vue'
import { CLASSES2, sectionsOf } from './sections'
import { LEVEL_NAMES, LEVEL_SHORT, STYLES2, styleName } from './levels'
import type { Loot2Store } from './store'
import type { Poe2LootState } from './edits'

const props = defineProps<{
  store: Loot2Store
  state: Poe2LootState
  // Alt+F's "Open in editor": the group and step to show.
  focus: { type: string, tier: string } | null
}>()

const stem = (n: string) => n.replace(/\.filter$/i, '')

// The no-app copy (../noapp.ts): the footer says what it wrote, with Use it
// now, for a little while.
const noAppDone = shallowRef<{ name: string, level: number, created: boolean } | null>(null)
let noAppTimer: ReturnType<typeof setTimeout> | undefined
async function exportNoApp () {
  const got = await props.store.exportNoApp()
  if (!got) return
  noAppDone.value = got
  clearTimeout(noAppTimer)
  noAppTimer = setTimeout(() => { noAppDone.value = null }, 20000)
}
function useNoApp () {
  const name = noAppDone.value?.name
  noAppDone.value = null
  if (name) props.store.useFilter(name)
}
onUnmounted(() => { clearTimeout(noAppTimer) })

const levelOptions = LEVEL_SHORT.map((s, i) => ({ value: String(i), label: s, title: LEVEL_NAMES[i] }))
const styleOptions = STYLES2.map(s => ({ value: s, label: styleName(s) }))

// Only classes NeverSink's file has rules for.
const classes = computed(() => CLASSES2.filter(k => sectionsOf(props.store.sections.value, k.id).length))
const sel = ref('currency')
const shown = computed(() => sectionsOf(props.store.sections.value, sel.value))

watch(() => props.focus, (f) => {
  if (!f) return
  const sec = props.store.sections.value.find(s => s.type === f.type)
  if (sec) sel.value = sec.cls
}, { immediate: true })
watch(classes, (list) => {
  if (list.length && !list.some(k => k.id === sel.value)) sel.value = list[0].id
})

function hiddenIn (cls: string) {
  const n = sectionsOf(props.store.sections.value, cls).reduce((sum, s) => sum + s.steps.filter(st => st.visibility === 'Hide' && !st.disabled).length, 0)
  return n ? `${n} hidden` : ''
}

async function saveAndReload () {
  const res = await props.store.save()
  // The game only reloads a file it already lists.
  if (res && !res.created) props.store.reloadIfAllowed()
}
</script>

<style module>
.top { display: flex; align-items: center; gap: 8px; padding: 6px 8px; border-bottom: 1px solid var(--w-line); }
.wrap { display: flex; flex: 1 1 auto; min-height: 0; }
.rail { flex: 0 0 11rem; overflow-y: auto; display: flex; flex-direction: column; gap: 2px; padding: 6px; border-right: 1px solid var(--w-line); }
.cls { display: flex; align-items: center; gap: 7px; padding: 4px 7px; border: 1px solid transparent; border-radius: var(--w-r-sm); background: none; color: var(--w-text); font-size: var(--w-fs-sm); text-align: left; cursor: pointer; }
.cls:hover { background: var(--w-panel-2); }
.cls[aria-pressed='true'] { border-color: var(--w-accent); background: var(--w-panel-2); }
.cls:focus-visible { outline: 2px solid var(--w-accent); outline-offset: 1px; }
.fa { width: 18px; text-align: center; color: var(--w-dim); flex: none; }
.name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.state { font-size: var(--w-fs-xs); color: var(--w-dim); }
.main { flex: 1 1 auto; min-width: 0; overflow-y: auto; display: flex; flex-direction: column; gap: 8px; padding: 8px; }
</style>
