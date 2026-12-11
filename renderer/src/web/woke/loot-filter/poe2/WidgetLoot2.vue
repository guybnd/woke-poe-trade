<template>
  <!-- The Loot filter tool in PoE 2 (index.ts loads this instead of PoE 1's
       widget there): same widget, hotkeys and dock icon, PoE 2's filter. -->
  <Widget :config="mode === 'card' ? { ...config, anchor: cardAnchor } : config"
    :move-handles="mode === 'card' ? 'none' : 'corners'" :inline-edit="false" :readonly="true">
    <DockItem ref="dockRef" id="loot-filter" :art="dockArt" title="Loot filter" :show="dockShow" :menu="dockMenu"
      :badge="nsNotice || nsDone ? 1 : null" :tone="nsNotice || nsDone ? 'accent' : undefined" :readouts="dockReadouts" :wm-id="config.wmId" card-width="24rem" @activate="openEditor">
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
          <!-- NeverSink's PoE 2 filter updated on its own (nsupdate pick B). -->
          <div v-if="nsDone" :class="$style.reload" data-loot2-dock-updated>
            <div class="text-xs">Updated NeverSink's filter: {{ nsDone.from }} → {{ nsDone.to }}.{{ nsDone.carried ? ' Your own changes came along.' : '' }}{{ store.pendingReload.value ? ' Reload when you like: it never reloads in game on its own.' : '' }}</div>
            <div class="flex items-center gap-2">
              <WButton size="sm" variant="ghost" @click="nsDone = null">Got it</WButton>
            </div>
          </div>
          <!-- A newer one it couldn't take on its own (something of yours unsaved, or the update failed): the editor's Update, from the dock. -->
          <div v-if="nsNotice" :class="$style.reload" data-loot2-dock-update :data-failed="nsFailedNow ? '' : undefined">
            <div class="text-xs">NeverSink {{ nsNotice }} is out (you have {{ state.ns.version }}). {{ nsFailedNow ? `It couldn't update on its own: ${nsFailedNow}` : 'You have unsaved changes, so it waits for you. Your own changes carry over.' }}</div>
            <div class="flex items-center gap-2">
              <WButton size="sm" variant="primary" icon="fas fa-download" :disabled="nsUpdating" :title="`Download NeverSink ${nsNotice}, keep your changes, save and reload`" data-loot2-dock-update-go @click="updateFromDock">Update</WButton>
              <WButton size="sm" variant="ghost" title="Hide this until the next NeverSink version. The editor keeps its Update button." @click="nsNotNow">Not now</WButton>
            </div>
          </div>
          <div v-if="config.sampleHotkey" class="w-faint text-xs" data-filter-sample-key><WKbd :keys="config.sampleHotkey" /> on an item: the rule that shows or hides it</div>
        </div>
      </template>
    </DockItem>
    <Loot2Card v-if="mode === 'card' && sample" :store="store" :state="state" :facts="sampleWithArea" :item="sampleItem" :undo-key="sample" :shown="config.wmWants === 'show'" @close="close" @open-editor="openEditorAt" />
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
import type { ParsedItem } from '@/parser'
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
import { runNsUpdate } from './ns-auto'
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
// The copied item itself, for the card's poe.ninja price.
const sampleItem = shallowRef<ParsedItem | null>(null)
const samplePosition = ref({ x: 0, y: 0 })
const sampleWithArea = computed(() => sample.value ? { ...sample.value, areaLevel: store.areaLevel.value ?? props.config.fallbackAreaLevel } : null!)

function ensureLoaded () {
  if (!store.source.value && !store.loading.value) store.load().catch(() => {})
}

const itemEvents = MainProcess.onEvent('MAIN->CLIENT::item-text', (e) => {
  if (e.target !== LOOT_FILTER_SAMPLE_TARGET) return
  samplePosition.value = e.position
  const parsed = parseClipboard(e.clipboard).unwrapOr(null)
  sampleItem.value = parsed
  sample.value = itemFacts2(e.clipboard, parsed)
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
const dockShow = computed(() => reloadWaiting.value || nsNotice.value != null || nsDone.value != null || (Boolean(store.doc.value) &&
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

// ---- a newer NeverSink (nsupdate pick B, "Update by itself") ----
// When a newer NeverSink PoE 2 filter is out and nothing of yours is unsaved,
// it updates on its own (the editor's Update: your changes ride on top) and
// saves, and the dock says so. It never reloads in game on its own: the
// dock's Reload waits for you (ns-auto.ts). With something unsaved, or when
// the update failed, the dock asks instead, with an Update button. Only for
// a filter you use (saved once), and never while the PoB build is still being
// read (a save then would leave its rules out).
const NS_NOTICE = 'ns2-update'
const unsavedNow = () => store.dirty.value || store.nsUnsaved.value
// Its own try that failed, and why: for that version only.
const nsFailed = ref<{ version: string, reason: string } | null>(null)
const nsFailedNow = computed(() => nsFailed.value && nsFailed.value.version === state.value.ns.latest ? nsFailed.value.reason : null)
const nsNotice = computed(() => {
  const ns = state.value.ns
  if (!store.updateWaiting.value || state.value.savedSig == null || !ns.latest || buildPending.value) return null
  // Waiting on its own update.
  if (!unsavedNow() && !nsFailedNow.value) return null
  return props.config.noticesSeen[NS_NOTICE] === ns.latest ? null : ns.latest
})
// What updated on its own this session, until Got it.
const nsDone = ref<{ from: string, to: string, carried: boolean } | null>(null)
// checkLatest asks GitHub at most once a day, loaded or not: someone who
// never opens the editor still gets it. The timer only looks whether that
// day is up, for an app left running.
function checkNeverSink () {
  if (state.value.ns.version) store.checkLatest().catch(() => {})
}
checkNeverSink()
const nsTimer = setInterval(checkNeverSink, 60 * 60 * 1000)
onUnmounted(() => { clearInterval(nsTimer) })
function nsNotNow () {
  const v = state.value.ns.latest
  if (v) props.config.noticesSeen = { ...props.config.noticesSeen, [NS_NOTICE]: v }
}
const nsUpdating = ref(false)
// One try per version on its own: a failed download doesn't loop.
const nsAutoTried = ref<string | null>(null)
watch(() => [store.updateWaiting.value, state.value.ns.latest, state.value.savedSig, store.dirty.value, store.nsUnsaved.value, buildPending.value] as const, () => {
  const latest = state.value.ns.latest
  if (!store.updateWaiting.value || !latest || state.value.savedSig == null || unsavedNow() || buildPending.value || nsUpdating.value || nsAutoTried.value === latest) return
  nsAutoTried.value = latest
  updateNeverSinkNow(true).catch(() => {})
}, { immediate: true })

// From the dock's button (or on its own). With unsaved changes, those stay
// for the editor's Save.
async function updateNeverSinkNow (auto = false) {
  if (nsUpdating.value) return
  nsUpdating.value = true
  const latest = state.value.ns.latest
  try {
    const got = await runNsUpdate(store, () => state.value, auto)
    if (got.kind === 'failed') {
      if (auto && latest) nsFailed.value = { version: latest, reason: got.reason }
      else toast(got.reason)
      return
    }
    nsFailed.value = null
    if (got.kind === 'unsaved') {
      toast(`NeverSink ${got.to} is in. You have unsaved changes: save them in the editor and the update goes with them.`, { ms: 8000 })
      return
    }
    if (auto) nsDone.value = { from: got.from, to: got.to, carried: got.carried }
    toast(`Loot filter updated: NeverSink ${got.from} → ${got.to}.${got.carried ? ' Your changes came along.' : ''}${auto && !got.created ? ' Reload it from the dock when you like.' : ''}`, { ms: 8000 })
  } finally {
    nsUpdating.value = false
  }
}
const updateFromDock = () => { updateNeverSinkNow().catch(() => {}) }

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
