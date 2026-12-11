<template>
  <!-- The Loot filter tool in PoE 2 (index.ts loads this instead of PoE 1's
       widget there): same widget, hotkeys and dock icon, PoE 2's filter. -->
  <Widget :config="mode === 'card' ? { ...config, anchor: cardAnchor } : config"
    :move-handles="mode === 'card' ? 'none' : 'corners'" :inline-edit="false" :readonly="true">
    <DockItem ref="dockRef" id="loot-filter" :art="dockArt" title="Loot filter" :show="dockShow" :menu="dockMenu"
      :readouts="dockReadouts" :wm-id="config.wmId" card-width="24rem" @activate="openEditor">
      <template #card>
        <div :class="$style.dock">
          <div :class="$style.status">
            <span :class="$style.levelName">{{ LEVEL_NAMES[state.ns.level] }}</span>
            <Loot2StartChip :start="store.leagueStart.value" @off="dockStartOff" />
            <span class="w-faint text-xs" data-loot2-dock-auto>{{ state.auto.on ? (state.auto.paused ? 'by tier, paused' : 'by tier') : 'manual' }}</span>
            <span class="grow" />
            <WButton v-if="state.auto.on && state.auto.paused" size="sm" variant="ghost" title="Let your waystone tier pick the strictness again" @click="store.resumeLadder()">Back to auto</WButton>
            <span v-else class="w-faint text-xs w-num">{{ state.ns.version ? `NeverSink ${state.ns.version}` : '' }}</span>
          </div>
          <div :class="$style.levels" role="group" aria-label="Strictness">
            <button v-for="(short, i) in LEVEL_SHORT" :key="i" type="button" :class="{ [$style.levelOn]: i === state.ns.level }"
              :title="LEVEL_NAMES[i]" :aria-label="LEVEL_NAMES[i]" :aria-pressed="i === state.ns.level" @click="pickLevel(i)">{{ short }}</button>
          </div>
          <!-- The tier ladder, each waystone band under the strictness it picks. -->
          <div v-if="state.auto.on" :class="$style.levels" data-loot2-dock-ladder>
            <span v-for="(_, i) in LEVEL_SHORT" :key="i" :class="{ [$style.step]: ladderAt[i], [$style.stepOn]: ladderAt[i] && i === state.ns.level }">{{ ladderAt[i] }}</span>
          </div>
          <div v-if="store.pendingReload.value && !store.newFile.value" :class="$style.reload">
            <div class="text-xs">Loot filter saved. The game still uses your old filter.</div>
            <div class="flex items-center gap-2">
              <WButton size="sm" variant="primary" @click="store.reloadInGame()">Reload now</WButton>
              <span v-if="config.reloadHotkey" class="flex items-center gap-1 text-xs w-dim">or press <WKbd :keys="config.reloadHotkey" /></span>
            </div>
          </div>
          <div v-if="config.sampleHotkey" class="w-faint text-xs" data-filter-sample-key><WKbd :keys="config.sampleHotkey" /> on an item: the rule that shows or hides it</div>
        </div>
      </template>
    </DockItem>
    <Loot2Card v-if="mode === 'card' && sample" :store="store" :state="state" :facts="sampleWithArea" @close="close" @open-editor="openEditorAt" />
    <Loot2Editor v-else :store="store" :state="state" :focus="focus" :page="page" />
  </Widget>
</template>

<script lang="ts">
import { widgetLootFilterSpec } from '../../widget-specs'

export default { widget: widgetLootFilterSpec }
</script>

<script setup lang="ts">
import { computed, inject, onUnmounted, ref, shallowRef, watch } from 'vue'
import { MainProcess } from '@/web/background/IPC'
import { parseClipboard } from '@/parser'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { WButton, WKbd, gameIcon, toast } from '../../ui'
import DockItem from '../../dock/DockItem.vue'
import { dockPinId } from '../../dock/dock'
import type { DockMenuAction } from '../../dock/dock'
import { isPinned } from '../../pins/pins'
import { LOOT_FILTER_SAMPLE_TARGET, initLootFilterWidget, normalizeLootFilterWidget, parseEditorHotkeyTarget, parseReloadHotkeyTarget, parseStrictnessTarget } from '../widget'
import type { LootFilterWidget } from '../widget'
import Loot2Card from './Loot2Card.vue'
import Loot2Editor from './Loot2Editor.vue'
import { normalizePoe2Loot } from './edits'
import type { Poe2LootState } from './edits'
import { itemFacts2 } from './match'
import type { ItemFacts2 } from './match'
import { useLoot2 } from './store'
import { useBuildPending2, useBuildRuleInput2 } from './build-input2'
import { activeLoot2, loot2FallbackArea } from './active'
import { setRuleOpener } from '../open-rule'
import { useGoto } from '../../tab-bar/goto'
import { GOTO_SPOTS } from '../../tab-bar/goto-targets'
import { LEVEL_NAMES, LEVEL_SHORT } from './levels'
import { tierBand } from './ladder2'
import { readLists, useShadow2 } from './shadow/store'
import { activeShadow2 } from './shadow/active'
import { normalizeShadow } from './shadow/log'
import { useLeagueStart2 } from './league-start2'
import Loot2StartChip from './Loot2StartChip.vue'
import { useLeagues } from '@/web/background/Leagues'
import { usePoeninja } from '@/web/background/Prices'
import { localDaysStore } from '@/web/background/poe2/ninja'
import type { ShadowState } from './shadow/log'

// PoE 2's settings live on the same widget, beside PoE 1's (which stay as they are).
// Shadow mode's record (our own PoE 2 filter judged beside NeverSink's) too.
// The PoE 2 league league start mode was turned off in (league-start2.ts).
type Widget2 = LootFilterWidget & { poe2Loot?: Poe2LootState, poe2Shadow?: ShadowState, poe2StartOff?: string }

const normalizeStartOff = (w: Widget2) => { if (typeof w.poe2StartOff !== 'string' || w.poe2StartOff.length > 100) delete w.poe2StartOff }

const props = defineProps<{ config: Widget2 }>()
const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  // PoE 1's fields too, so the tool is ready when PoE 1 starts next.
  initLootFilterWidget(props.config)
  wm.show(props.config.wmId)
}
normalizeLootFilterWidget(props.config)
props.config.poe2Loot = normalizePoe2Loot(props.config.poe2Loot)
props.config.poe2Shadow = normalizeShadow(props.config.poe2Shadow)
normalizeStartOff(props.config)
if (props.config.wmZorder === 'exclusive') props.config.wmZorder = null
props.config.wmFlags = props.config.wmFlags.filter(f => f !== 'hide-on-blur')
watch(() => props.config, (c) => {
  normalizeLootFilterWidget(c)
  c.poe2Loot = normalizePoe2Loot(c.poe2Loot)
  c.poe2Shadow = normalizeShadow(c.poe2Shadow)
  normalizeStartOff(c)
})

const state = computed(() => props.config.poe2Loot!)
// Rules from the active PoB build (PoB builds › Filter) go at the top.
const buildInput = useBuildRuleInput2()
const buildPending = useBuildPending2()
// League start mode: the selected PoE 2 league's first days (league-start2.ts).
const leagues = useLeagues()
const ninja = usePoeninja()
const leagueStart = useLeagueStart2(() => leagues.selectedId.value ?? null, () => props.config.poe2StartOff ?? null, l => localDaysStore.load(l), () => ninja.updatedAt.value ?? null)
function leagueStartOff () {
  const l = leagues.selectedId.value
  if (l) props.config.poe2StartOff = l
}
// Never hide value (safety2.ts): poe.ninja's prices, none while it has only
// the first days' stand-ins (est rows) or no prices at all.
ninja.queuePricesFetch()
function netPrices () {
  if (ninja.updatedAt.value == null || !ninja.xchgRate.value) return null
  const lists = readLists()
  if (!lists) return null
  const real = (p: { chaos: number, est?: string } | null) => p && !p.est && p.chaos > 0 ? p.chaos : null
  return {
    lists,
    prices: {
      divine: ninja.xchgRate.value,
      item: (name: string) => real(ninja.findPriceByQuery({ ns: 'ITEM', name, variant: undefined })),
      unique: (name: string, base: string) => real(ninja.findPriceByQuery({ ns: 'UNIQUE', name, variant: base }) ?? ninja.findPriceByQuery({ ns: 'UNIQUE', name, variant: undefined }) ?? ninja.findPriceByQuery({ ns: 'UNIQUE', name, variant: 'Relic' }))
    }
  }
}
const store = useLoot2(() => props.config.poe2Loot!, () => ({ viaChat: props.config.reloadViaChat, whenSafe: props.config.reloadWhenSafe }), () => buildInput.value, () => buildPending.value, () => leagueStart.value, leagueStartOff, netPrices)
activeLoot2.value = store
onUnmounted(() => { if (activeLoot2.value === store) activeLoot2.value = null })
const shadow = useShadow2(store, () => props.config.poe2Loot!, () => props.config.poe2Shadow!)
activeShadow2.value = shadow
onUnmounted(() => { if (activeShadow2.value === shadow) activeShadow2.value = null })
watch(() => props.config.fallbackAreaLevel, (l) => { loot2FallbackArea.value = l }, { immediate: true })
const mode = ref<'card' | 'editor'>('editor')
const focus = shallowRef<{ type: string, tier: string } | null>(null)
const sample = shallowRef<ItemFacts2 | null>(null)
const samplePosition = ref({ x: 0, y: 0 })
const sampleWithArea = computed(() => sample.value ? { ...sample.value, areaLevel: store.areaLevel.value ?? props.config.fallbackAreaLevel } : null!)

function ensureLoaded () {
  if (!store.source.value && !store.loading.value) store.load().catch(() => {})
}

const itemEvents = MainProcess.onEvent('MAIN->CLIENT::item-text', (e) => {
  if (e.target !== LOOT_FILTER_SAMPLE_TARGET) return
  samplePosition.value = e.position
  sample.value = itemFacts2(e.clipboard, parseClipboard(e.clipboard).unwrapOr(null))
  mode.value = 'card'
  wm.show(props.config.wmId)
  ensureLoaded()
  // Shadow mode judges it with our own filter too, once NeverSink's is in.
  const facts = sampleWithArea.value
  Promise.resolve(store.source.value ? null : store.load()).then(() => { shadow.logLive(facts, null) }).catch(() => {})
})
const itemFailed = MainProcess.onEvent('MAIN->CLIENT::item-text-failed', (e) => {
  if (e.target === LOOT_FILTER_SAMPLE_TARGET) toast('The game gave no item text for what is under the mouse.')
})

const hotkeys = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  const step = parseStrictnessTarget(e.target)
  if (step && step.wmId === props.config.wmId) {
    pickLevel(state.value.ns.level + (step.dir === 'stricter' ? 1 : -1))
    return
  }
  if (parseReloadHotkeyTarget(e.target) === props.config.wmId) {
    if (state.value.savedSig != null) store.reloadInGame()
    else toast('No saved loot filter to reload yet. Save it in the editor first.')
    return
  }
  if (parseEditorHotkeyTarget(e.target) !== props.config.wmId) return
  mode.value = 'editor'
  wm.show(props.config.wmId)
  ensureLoaded()
})

onUnmounted(() => {
  itemEvents.abort()
  itemFailed.abort()
  hotkeys.abort()
})

// Under each strictness, the waystone tiers the ladder gives it ("T1-T10").
const ladderAt = computed(() => {
  const ladder = state.value.auto.ladder
  const sorted = [...ladder].sort((a, b) => a.from - b.from)
  return LEVEL_SHORT.map((_, level) => sorted.map((st, i) => st.level === level ? tierBand(ladder, i) : null).filter(Boolean).join(' '))
})

// A strictness press writes the file at once (when one is out) and reloads it.
// It's yours, so the tier ladder pauses (hotkeys, dock and editor alike).
function pickLevel (level: number) {
  store.pickByHand(Math.max(0, Math.min(LEVEL_SHORT.length - 1, level)))
  const before = state.value.ns.level
  store.setLevel(level, { save: true }).then(() => {
    if (state.value.ns.level !== before && store.pendingReload.value && !store.newFile.value) store.reloadIfAllowed()
  }).catch(() => {})
}

function dockStartOff () {
  leagueStartOff()
  toast('League start mode off for this league: Strictness and currency are back to your settings.')
}

function close () {
  wm.hide(props.config.wmId)
}

function openEditor () {
  mode.value = 'editor'
  ensureLoaded()
}

function openEditorAt (at?: { type: string, tier: string }) {
  focus.value = at ?? null
  mode.value = 'editor'
  wm.show(props.config.wmId)
}
// "Go to rule" from the price check's filter chip (Loot2VerdictChip.vue).
onUnmounted(setRuleOpener((at) => {
  openEditorAt(at)
  ensureLoaded()
}))

// What's new's Show me: the editor, on the page a line is about. PoE 1's
// spots just open the editor here.
const page = shallowRef<{ id: string } | null>(null)
const showPage = (id: string) => () => { openEditorAt(); ensureLoaded(); page.value = { id } }
useGoto(props.config, 'woke-loot-filter', {
  editor: () => { openEditorAt(); ensureLoaded() },
  spots: {
    ...Object.fromEntries(Object.keys(GOTO_SPOTS['woke-loot-filter']).map(k => [k, () => { openEditorAt(); ensureLoaded() }])) as Record<keyof typeof GOTO_SPOTS['woke-loot-filter'], () => void>,
    'poe2-pages': showPage('own'),
    'poe2-tiers': showPage('currency'),
    'poe2-preview': showPage('preview'),
    'poe2-charms': showPage('charms'),
    'poe2-gear': showPage('gearranks'),
    'poe2-safety': showPage('always')
  }
})

watch(() => props.config.wmWants, (wants) => {
  if (wants === 'hide') mode.value = 'editor'
  else ensureLoaded()
}, { immediate: true })

// ---- dock icon ----
const dockRef = shallowRef<InstanceType<typeof DockItem> | null>(null)
const dockArt = computed(() => gameIcon('Orb of Chance', 'ITEM'))
const reloadWaiting = computed(() => store.pendingReload.value && !store.newFile.value)
const dockReadouts = computed(() => reloadWaiting.value ? [{ id: 'reload', text: 'Reload', tone: 'up' as const }] : undefined)
const dockShow = computed(() => reloadWaiting.value || (Boolean(store.doc.value) &&
  (wm.active.value || isPinned(dockPinId('loot-filter')) || Boolean(dockRef.value?.pinned))))
const dockMenu = computed<DockMenuAction[]>(() => [
  { label: 'Stricter', icon: 'fas fa-filter', action: () => { pickLevel(state.value.ns.level + 1) } },
  { label: 'Looser', icon: 'fas fa-border-none', action: () => { pickLevel(state.value.ns.level - 1) } },
  ...(store.doc.value
    ? [{
        label: 'Offline copy (your Strictness)',
        icon: 'fas fa-file-export',
        action: () => {
          store.exportNoApp().then(got => {
            if (got) toast(`Saved ${got.name}, ${LEVEL_NAMES[got.level]}. Pick it in game when you play without woke${got.created ? ' (press the refresh button by the item filter list first)' : ''}.`, { ms: 10000 })
            else if (store.error.value) toast(store.error.value)
          }).catch(() => {})
        }
      }]
    : [])
])
watch(() => state.value.ns.level, (l, old) => {
  if (old != null && l !== old) dockRef.value?.peek(LEVEL_NAMES[l])
})

// Same placement as PoE 1's card: beside the stash or inventory panel.
const cardAnchor = computed(() => {
  const width = wm.size.value.width
  const poePanelWidth = wm.poePanelWidth.value
  const side = samplePosition.value.x > (window.screenX + width / 2) ? 'inventory' : 'stash'
  return {
    pos: side === 'stash' ? 'cl' : 'cr',
    y: 50,
    x: side === 'stash'
      ? (poePanelWidth / width) * 100
      : ((width - poePanelWidth) / width) * 100
  } as const
})
</script>

<style module>
.dock { padding: 6px var(--w-pad) 8px; display: flex; flex-direction: column; gap: 5px; }
.reload { display: flex; flex-direction: column; gap: 6px; padding: 8px; border: 1px solid var(--w-line-strong); border-radius: var(--w-radius-sm); background: var(--w-accent-soft); }
.status { display: flex; align-items: center; gap: var(--w-s2); min-height: 26px; white-space: nowrap; }
.levelName { font-size: var(--w-fs-lg); }
.levels { display: grid; grid-template-columns: repeat(7, minmax(0, 1fr)); gap: 2px; }
.levels button { position: relative; padding: 5px 0; font-size: var(--w-fs-xs); font-weight: 600; color: var(--w-dim); background: var(--w-line-soft); border: 0; border-radius: var(--w-radius-sm); cursor: pointer; }
.levels button:hover { background: var(--w-accent-soft); color: var(--w-fg); }
.levels button.levelOn { background: var(--w-accent); color: var(--w-accent-fg); }
.step { text-align: center; font-size: var(--w-fs-xs); color: var(--w-dim); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.stepOn { color: var(--w-fg); }
</style>
