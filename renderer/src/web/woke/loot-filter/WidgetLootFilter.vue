<template>
  <Widget :config="mode === 'card' ? { ...config, anchor: cardPlace } : config"
    move-handles="corners" :inline-edit="false" :readonly="true" @moved="cardMoved = mode === 'card'">
    <!-- Strictness and anything that needs you, behind one dock icon. -->
    <DockItem :menu="dockMenu" ref="dockRef" id="loot-filter" :art="dockArt" title="Loot filter" :show="dockShow"
      :badge="dockBadge" :tone="dockTone" :readouts="dockReadouts" :wm-id="config.wmId" card-width="24rem" @activate="openFromDock">
      <template #card>
        <div :class="$style.dock">
          <template v-if="levelsOn(config)">
            <div :class="$style.status">
              <span :class="$style.levelName">{{ LEVEL_NAMES[shownLevel] }}</span>
              <span class="w-faint text-xs">{{ config.strictAuto.on ? (config.strictAuto.paused ? 'auto paused' : 'auto') : 'manual' }}</span>
              <span class="grow" />
              <span v-if="!(config.strictAuto.on && config.strictAuto.paused)" class="w-faint text-xs w-num"></span>
              <WButton v-else size="sm" variant="ghost" title="Let your map tier pick the strictness again" @click="backToAuto">Back to auto</WButton>
              <WInfo v-if="keysHelp.length" :keys="keysHelp" />
            </div>
            <div :class="$style.levels" role="group" aria-label="Strictness" @wheel.prevent="onLevelWheel">
              <button v-for="(short, i) in LEVEL_SHORT" :key="i" type="button" :class="{ [$style.levelOn]: i === shownLevel, [$style.levelWanted]: wantedLevel === i }"
                :title="wantedLevel === i ? `${LEVEL_NAMES[i]}: what auto would pick` : LEVEL_NAMES[i]" :aria-label="LEVEL_NAMES[i]" :aria-pressed="i === shownLevel" @click="pickNow(i)">{{ short }}</button>
            </div>
            <!-- Auto's ladder, each map band under the strictness it picks. -->
            <div v-if="config.strictAuto.on" :class="$style.ladder">
              <span v-for="(_, i) in LEVEL_SHORT" :key="i" :class="{ [$style.step]: ladderAt[i], [$style.stepOn]: ladderAt[i] && i === config.neversink.level }">{{ ladderAt[i] }}</span>
            </div>
          </template>
          <div v-if="reloadWaiting" :class="$style.reload">
            <div v-if="store.newInGame.value" class="text-xs" data-filter-new-file>Loot filter saved as a new file, which the game can't see yet. In Options › Game, press Reload next to Item Filter, then reload here.</div>
            <div v-else class="text-xs">{{ store.pendingReload.value ? 'Loot filter saved.' : autoNote(store.autoWhy.value) }} The game still uses your old filter.</div>
            <div class="flex items-center gap-2">
              <WButton size="sm" variant="primary" @click="store.reloadInGame(true)">Reload now</WButton>
              <span v-if="config.reloadHotkey" class="flex items-center gap-1 text-xs w-dim">or press <WKbd :keys="config.reloadHotkey" /></span>
            </div>
          </div>
          <div v-for="n in dockNotes" :key="n.id" class="text-xs" :style="n.warn ? 'color: var(--w-warn)' : ''">{{ n.text }}</div>
          <!-- The saved file's prices, days old or another league's (WOKEPOET-861). -->
          <div v-if="fileNoteShown" class="w-actions" data-filter-prices-old>
            <WButton size="sm" variant="primary" :disabled="store.saving.value" @click="rebuild">{{ fileNote?.league ? `Rebuild for ${fileNote.league}` : 'Rebuild' }}</WButton>
            <WButton size="sm" variant="ghost" @click="otherLeague">Other league</WButton>
          </div>
          <div v-if="noAppNote" class="w-actions" data-filter-noapp-back>
            <WButton size="sm" variant="primary" @click="switchBack">Switch back</WButton>
          </div>
          <div v-if="updateNoteShown" class="w-actions" data-filter-update-waits>
            <!-- Guy 2026-12-23: "why not give me a reload button here?" -->
            <WButton size="sm" variant="primary" :disabled="store.saving.value" data-filter-update-save @click="store.save({ reloadNow: true })">{{ config.reloadViaChat ? 'Save + reload' : 'Save' }}</WButton>
            <WButton size="sm" variant="ghost" @click="openUnsaved">Open editor</WButton>
          </div>
          <div v-if="dismissable.length" class="w-actions">
            <WButton v-if="seeable.length" size="sm" variant="primary" @click="seeNotice">{{ noticeAction(seeable[0]) }}</WButton>
            <WButton size="sm" variant="ghost" @click="gotIt">Got it</WButton>
            <span class="grow" />
            <WButton v-if="dismissable.some(canTurnOff)" size="sm" variant="ghost" icon="fas fa-bell-slash" aria-label="Don't tell me about this"
              title="Don't tell me about this again. You can turn it back on in the editor's History tab" @click="turnOff" />
          </div>
          <div v-if="config.editorHotkey && !levelsOn(config)" class="w-faint text-xs">Open the editor with <WKbd :keys="config.editorHotkey" /></div>
          <!-- The filter's least known key (hidden-features audit F6). -->
          <div v-if="config.sampleHotkey" class="w-faint text-xs" data-filter-sample-key><WKbd :keys="config.sampleHotkey" /> on an item: the rule that shows or hides it</div>
        </div>
      </template>
    </DockItem>
    <template v-if="mode === 'card'">
      <ScoreCard v-if="sample && match && scoreView" :store="store" :config="config" :facts="sample" :match="match"
        @close="close" @open-editor="openEditorFromCard" />
      <SampleCard v-else-if="sample && match" :store="store" :config="config" :facts="sample" :match="match" :game-match="gameMatch" :area-level="effectiveAreaLevel"
        @close="close" @open-editor="openEditorFromCard" @area-level="areaOverride = $event" />
      <WPanel v-else title="Filter rule for this item" icon="wisdom" width="24rem" :resizable="false">
        <template v-if="store.error.value" #banner>
          <WBanner>{{ store.error.value }}<template #actions><WButton size="sm" @click="retry">Retry</WButton></template></WBanner>
        </template>
        <WSkeleton v-if="store.loading.value" :rows="3" />
        <WEmpty v-else-if="!store.error.value" :art="{ item: 'Orb of Scouring' }">
          No filter picked yet. Open the editor to start with our own filter.
        </WEmpty>
        <template #footer><WButton size="sm" variant="primary" @click="mode = 'editor'">Open editor</WButton></template>
      </WPanel>
    </template>
    <FilterEditor v-else :store="store" :config="config" :focus="focus" :open-tab="openTab" @close="close" @tab-opened="openTab = null" @paste-item="showSample($event, { x: 1, y: 1 })" />
  </Widget>
</template>

<script lang="ts">
import { widgetLootFilterSpec } from '../widget-specs'

export default { widget: widgetLootFilterSpec }
</script>

<script setup lang="ts">
import { computed, defineAsyncComponent, inject, onUnmounted, reactive, ref, shallowRef, watch, watchEffect } from 'vue'
import { beforeQuitSave } from '@/web/Config'
import { MainProcess } from '@/web/background/IPC'
import { parseClipboard } from '@/parser'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { WPanel, WEmpty, WButton, WBanner, WSkeleton, WKbd, WInfo, gameIcon, toast } from '../ui'
import DockItem from '../dock/DockItem.vue'
import { dockPinId, openSettingsPage, showWithOverlay } from '../dock/dock'
import { isPinned } from '../pins/pins'
import { configTaken } from '../shared/apply-config'
import type { DockMenuAction } from '../dock/dock'
import { LEVEL_NAMES, LEVEL_SHORT, clampLevel, stepLabel } from './strictness'
import { canTurnOff, markSeen, noticeAction, priceNoticeTab, visibleNotices } from './notices'
import { choiceLabel, copyChoices, dayLabel, oldPricesDays } from './noapp'
import type { Notice } from './notices'
import SampleCard from './SampleCard.vue'
import { WEIGHT_TYPE as WEIGHT_TYPE_ID } from './weight-settings'
import FilterEditor from './FilterEditor.vue'
import { useGoto } from '../tab-bar/goto'
import { askLegend } from './legend-ask'
import { askBaseExtra, askGearRanks, askGearScore, askRareLegend } from './gear-drag'
import { useLootFilter } from './store'
import { isValidEdit } from './edits'
import { cleanEdit, setFilterApplier } from '../claude-link/suggestions'
import { setRuleOpener } from './open-rule'
import { pressedKeys, sortKeys } from './hotkey-match'
import { itemFacts } from './item-facts'
import type { ItemFacts } from './item-facts'
import { matchItem, sameOutcome } from './match'
import { LOOT_FILTER_SAMPLE_TARGET, initLootFilterWidget, levelsOn, normalizeLootFilterWidget, parseEditorHotkeyTarget, parseReloadHotkeyTarget, parseStrictnessTarget } from './widget'
import type { LootFilterWidget } from './widget'
import { RELOAD_STEPS } from './new-file'
import type { Anchor } from '@/web/overlay/widgets'
import { activeGame } from '../game'
import { lootGame } from './loot-game'
import { autoNote } from './auto-note'

const props = defineProps<{
  config: LootFilterWidget
}>()

const wm = inject<WidgetManager>('wm')!
// The loot filter's own copy of the game, for its pure modules (loot-game.ts).
lootGame.value = activeGame.value

if (props.config.wmFlags[0] === 'uninitialized') {
  initLootFilterWidget(props.config)
  // A new filter starts with the Loot and Equipment tabs on, in both games
  // (PoE 2 scores its rares too: v9 turned them on for saved configs).
  props.config.presets.currency.on = true
  props.config.presets.weights.on = true
  wm.show(props.config.wmId)
}
normalizeLootFilterWidget(props.config)
// This game's first start (game-fields.ts): the Loot tab on, as a new filter.
if (props.config.lootFresh) {
  props.config.presets.currency.on = true
  props.config.presets.weights.on = true
  // Your own rules from the old PoE 2 filter come along (the same rule builder).
  const old = (props.config as { poe2Loot?: { rules?: LootFilterWidget['rules'] } }).poe2Loot?.rules
  if (activeGame.value === 'poe2' && old?.length && !props.config.rules.length) props.config.rules = JSON.parse(JSON.stringify(old))
  delete props.config.lootFresh
}
// Left over if the app closed while the sample card was open.
if (props.config.wmZorder === 'exclusive') props.config.wmZorder = null
props.config.wmFlags = props.config.wmFlags.filter(f => f !== 'hide-on-blur')
// Settings can bring in a whole new config; fill in any new fields, before
// anything reads them.
watch([() => props.config, configTaken], ([c]) => { normalizeLootFilterWidget(c) }, { flush: 'sync' })

const store = useLootFilter(() => props.config)
// Undo steps still waiting to be written go out before the app quits.
beforeQuitSave.add(store.flushHistory)
onUnmounted(() => { beforeQuitSave.delete(store.flushHistory) })
const mode = ref<'card' | 'editor'>('editor')
const sample = shallowRef<ItemFacts | null>(null)
const samplePosition = shallowRef({ x: 1, y: 1 })
const focus = shallowRef<{ type: string, tier: string, itemClass?: string } | null>(null)
const openTab = shallowRef<{ tab: 'prices' | 'currency' | 'changes' | 'gear' | 'weights' | 'preview' } | null>(null)
const areaOverride = ref<number | null>(null)

// The card shows alone, not with every open panel, and closes when you go back
// to the game. The editor is an ordinary window.
watch(mode, (m) => {
  const w = props.config
  wm.setFlag(w.wmId, 'hide-on-blur', m === 'card')
  if (m === 'card') {
    w.wmZorder = 'exclusive'
  } else if (w.wmZorder === 'exclusive') {
    w.wmZorder = null
    if (w.wmWants === 'show') wm.bringToTop(w.wmId)
  }
}, { flush: 'sync' })

const effectiveAreaLevel = computed(() => areaOverride.value ?? store.areaLevel.value ?? props.config.fallbackAreaLevel)

const ScoreCard = defineAsyncComponent(() => import('./ScoreCard.vue'))
// Items Rare weights decide open the Score card (the rule card stays one key away).
const nsView = ref(false)
watch(sample, () => { nsView.value = false })
const scoreView = computed(() => !nsView.value && match.value?.final?.block.type === WEIGHT_TYPE_ID)

const match = computed(() => {
  const doc = store.doc.value
  if (!doc || !sample.value) return null
  return matchItem(doc, { ...sample.value, areaLevel: effectiveAreaLevel.value })
})

// What the game does with it now, when its file is older and says otherwise.
const gameMatch = computed(() => {
  const written = store.gameFileDoc()
  if (!written || !sample.value || !match.value) return null
  const m = matchItem(written, { ...sample.value, areaLevel: effectiveAreaLevel.value })
  return sameOutcome(m, match.value) ? null : m
})

// One load at a time: store.loading only turns on after listFiles resolves.
let loading: Promise<void> | null = null
function ensureLoaded () {
  if (store.doc.value || store.loading.value || loading) return loading
  loading = (async () => {
    try {
      await store.listFiles()
      await store.load()
    } finally {
      loading = null
    }
  })()
  return loading
}
// Never set up: read nothing until it's first used, so an overlay you haven't
// touched stays quiet.
if (props.config.sourceName || levelsOn(props.config) || props.config.wmWants === 'show') ensureLoaded()
// Show me on a Loot tab section or item: open the editor there.
const openEditor = () => { mode.value = 'editor'; ensureLoaded()?.catch(() => {}) }
const lootSpot = (tier: string) => () => { openEditor(); focus.value = { type: 'woke->currency', tier } }
// What's new's Show me: the editor, with its profile chip. Special gear
// (cat:sg...) opens on the Equipment tab.
useGoto(props.config, 'woke-loot-filter', {
  editor: openEditor,
  spots: { 'filter-help': () => { openEditor() }, 'editor-tabs': () => { openEditor() }, 'editor-footer': () => { openEditor() }, 'loot-gold': lootSpot('cat:gold:'), 'loot-levelling': lootSpot('levelling'), 'loot-always': lootSpot('always'), 'loot-special': lootSpot('cat:sgveil:'), 'loot-flasks': lootSpot('cat:flasklife:'), 'equip-tinctures': () => { openEditor(); focus.value = { type: WEIGHT_TYPE_ID, tier: 'flasktinc' } }, 'profiles': () => {}, 'gear-ranks': () => { openEditor(); askGearRanks() }, 'base-extra': () => { openEditor(); askBaseExtra() }, 'league-always': lootSpot('lgchron'), 'boss-world': lootSpot('cat:uniqbossmix:'), 'loot-kit': lootSpot('cat:orbs:Chaos Orb'), 'section-look': lootSpot('cat:orbs:Chaos Orb'), 'map-normal-mode': lootSpot('cat:mapnormal:'), 'section-steps': lootSpot('cat:orbs:Chaos Orb'), 'section-ruler': lootSpot('cat:orbs:Chaos Orb'), 'map-looks': lootSpot('mapfloor'), 'jewels-no-price': lootSpot('cat:jewplain:'), 'own-lists': lootSpot('cat:orbs:Divine Orb'), 'history': () => { openEditor(); openTab.value = { tab: 'changes' } }, 'recipes-by-price': lootSpot('recipes'), 'loot-strictness': lootSpot('cat:orbs:Chaos Orb'), 'id-mods': () => { openEditor(); askGearScore(); openTab.value = { tab: 'weights' } }, 'loot-on': lootSpot('cat:orbs:Chaos Orb'), 'own-filter': lootSpot('cat:orbs:Chaos Orb'), 'palette': lootSpot('cat:orbs:Chaos Orb'), 'loot-legend': () => { openEditor(); askLegend() }, 'rare-legend': () => { openEditor(); askRareLegend(); openTab.value = { tab: 'weights' } }, 'preview-steps': () => { openEditor(); openTab.value = { tab: 'preview' } }, 'gear-strictness': () => { openEditor(); openTab.value = { tab: 'weights' } }, 'noapp-copy': () => { openEditor() }, 'price-review': () => { openEditor(); openTab.value = { tab: 'prices' } }, 'price-log': () => { openEditor(); openTab.value = { tab: 'prices' } }, 'gear-special': () => { openEditor(); openTab.value = { tab: 'weights' } }, 'loot-pin': lootSpot('cat:orbs:Regal Orb'), 'exceptional-uniques': lootSpot('cat:uniqplain:'), 'loot-chancing': lootSpot('chancing') }
})

// A change Claude suggested, applied from the Suggestions card: added like an
// edit made here, kept only when the filter takes it, then saved.
onUnmounted(setFilterApplier(async (raw) => {
  const edit = { ...cleanEdit(raw), id: 0 }
  if (!isValidEdit(edit)) throw new Error('The suggested change is not one the editor knows')
  await ensureLoaded()
  // Loading started elsewhere (store.loading) isn't ours to await: wait it out.
  for (let i = 0; i < 100 && store.loading.value; i++) await new Promise(resolve => setTimeout(resolve, 100))
  if (!store.doc.value) throw new Error('Set up the loot filter editor first')
  // Saving writes every edit: never save half-done work of yours with it.
  if (store.dirty.value) throw new Error('Save or undo your own loot filter changes first')
  const failedBefore = new Set(store.failed.value.map(f => f.edit))
  const undo = store.editWithUndo(edit)
  const broke = store.failed.value.find(f => !failedBefore.has(f.edit))
  if (broke) {
    undo()
    throw new Error(`Not applied: ${broke.message ?? 'it matches nothing in this filter'}`)
  }
  if (!await store.save()) {
    const why = store.error.value
    undo()
    throw new Error(why || 'The filter did not save')
  }
  return { undo: () => { undo(); store.save().catch(() => {}) } }
}))

async function retry () {
  await store.listFiles()
  await store.load()
}

const itemEvents = MainProcess.onEvent('MAIN->CLIENT::item-text', (e) => {
  if (e.target !== LOOT_FILTER_SAMPLE_TARGET) return
  showSample(e.clipboard, e.position)
})

function showSample (text: string, position: { x: number, y: number }) {
  samplePosition.value = position
  const parsed = parseClipboard(text).unwrapOr(null)
  sample.value = itemFacts(text, parsed)
  areaOverride.value = null
  mode.value = 'card'
  wm.show(props.config.wmId)
  ensureLoaded()
}

const itemFailed = MainProcess.onEvent('MAIN->CLIENT::item-text-failed', (e) => {
  if (e.target === LOOT_FILTER_SAMPLE_TARGET) toast('The game gave no item text for what is under the mouse.')
})

// Hotkeys only reach the game while it has focus: say so instead of nothing.
function onOverlayKey (e: KeyboardEvent) {
  const key = props.config.sampleHotkey
  if (!key || e.repeat || props.config.wmWants !== 'show') return
  // Typing or recording a hotkey somewhere in the overlay, not trying to sample.
  const t = e.target as HTMLElement | null
  if (t?.closest?.('input, textarea, select, [contenteditable]')) return
  if (pressedKeys(e) === sortKeys(key)) toast(`Click into the game first, hover the item, then press ${key}.`)
}
window.addEventListener('keydown', onOverlayKey)

const hotkeys = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  const step = parseStrictnessTarget(e.target)
  if (step && step.wmId === props.config.wmId) {
    store.stepLevel(step.dir === 'stricter' ? 1 : -1).catch(() => {})
    return
  }
  if (parseReloadHotkeyTarget(e.target) === props.config.wmId) {
    if (store.outputSaved.value) store.reloadInGame(true)
    else toast('No saved loot filter to reload yet. Save it in the editor first.')
    return
  }
  if (parseEditorHotkeyTarget(e.target) !== props.config.wmId) return
  // Always opens: the key only fires from the game, where the editor can't be seen.
  mode.value = 'editor'
  wm.show(props.config.wmId)
  ensureLoaded()
})

onUnmounted(() => {
  window.removeEventListener('keydown', onOverlayKey)
  itemFailed.abort()
  itemEvents.abort()
  hotkeys.abort()
})

function close () {
  wm.hide(props.config.wmId)
}

// "Go to rule" from another window (the price check's filter chip).
onUnmounted(setRuleOpener((at) => {
  focus.value = { ...at }
  mode.value = 'editor'
  showWithOverlay(wm, props.config.wmId)
  ensureLoaded()
}))

function openEditorFromCard (at?: { type: string, tier: string }) {
  const b = match.value?.final?.block
  // The item's class, for a levelling gear rule's tile (levelling-spot.ts).
  const cls = sample.value?.itemClass ? { itemClass: sample.value.itemClass } : {}
  focus.value = at ? { ...at, ...cls } : (b?.type && b.tier ? { type: b.type, tier: b.tier, ...cls } : null)
  mode.value = 'editor'
}

// ---- dock icon ----

// Saved prices load a moment after the start: no warning about none until then.
const pricesSettled = ref(false)
const settleTimer = setTimeout(() => { pricesSettled.value = true }, 30000)
onUnmounted(() => { clearTimeout(settleTimer) })

const dockRef = shallowRef<InstanceType<typeof DockItem> | null>(null)

// The card's level row. Scrolling shows each step at once and saves once it
// stops, so five notches write one file.
const SCROLL_SETTLE_MS = 350
const scrolledTo = ref<number | null>(null)
let scrollTimer: ReturnType<typeof setTimeout> | undefined
const shownLevel = computed(() => scrolledTo.value ?? props.config.neversink.level)
// Only worth marking once it differs from what's on.
const wantedLevel = computed(() => props.config.strictAuto.on && props.config.strictAuto.paused && store.ladderPick.value !== shownLevel.value ? store.ladderPick.value : null)
// Hotkeys behind the "?" on the strictness row.
const keysHelp = computed(() => {
  const c = props.config
  return [
    { keys: c.sampleHotkey, label: 'On an item: the rule that shows or hides it' },
    { keys: c.looserHotkey, label: 'Looser' },
    { keys: c.stricterHotkey, label: 'Stricter' },
    { keys: 'Wheel', label: 'Over the levels: step through them' },
    { keys: c.reloadHotkey, label: 'Reload it in game' },
    { keys: c.editorHotkey, label: 'Editor' }
  ].filter((k): k is { keys: string, label: string } => !!k.keys)
})

function pickNow (level: number) {
  clearTimeout(scrollTimer)
  scrolledTo.value = null
  store.pickLevel(level).catch(() => {})
}

function onLevelWheel (e: WheelEvent) {
  if (!e.deltaY) return
  // One level per event: how far a notch reports depends on your Windows setting.
  const next = clampLevel(shownLevel.value + Math.sign(e.deltaY))
  scrolledTo.value = next
  clearTimeout(scrollTimer)
  scrollTimer = setTimeout(() => pickNow(next), SCROLL_SETTLE_MS)
}
function backToAuto () {
  clearTimeout(scrollTimer)
  scrolledTo.value = null
  store.resumeLadder()
  if (store.ladderPick.value == null) toast('Auto strictness is back on. It picks a level from your next map.')
}

onUnmounted(() => {
  // A scroll still settling is still what you asked for.
  if (scrolledTo.value != null) pickNow(scrolledTo.value)
})
const dockArt = computed(() => gameIcon('Orb of Scouring', 'ITEM'))
const sortedLadder = computed(() => [...props.config.strictAuto.ladder].sort((a, b) => a.from - b.from))
// The ladder's map bands by the strictness they pick ("" where none does).
const ladderAt = computed(() => LEVEL_SHORT.map((_, level) => sortedLadder.value
  .map((step, i) => step.level === level ? stepLabel(props.config.strictAuto.ladder, i) : null)
  .filter(Boolean).join(', ')))
const allNotes = computed<Notice[]>(() => {
  const out: Notice[] = []
  // Price moves re-tier a filter file that isn't ours; ours prices on Loot.
  const moves = props.config.ownBase ? store.reviewCount.value : store.plan.value?.moves.length ?? 0
  const tabOf = (id: string) => priceNoticeTab(id, props.config.ownBase === true)
  if (moves) out.push({ id: 'prices', value: moves, tab: tabOf('prices'), text: `${moves} item${moves > 1 ? 's' : ''} would move to match today's prices.` })
  // Only what the Prices list shows: small stacks the net catches aren't listed
  // there, and a note about them opened onto nothing.
  const caught = store.safetyCount.value - store.safetyStackCount.value
  if (caught > 0) out.push({ id: 'safety', value: caught, tab: tabOf('safety'), text: `Safety net shows ${caught} valuable item${caught > 1 ? 's' : ''} the filter hides.` })
  if (store.netWithoutPrices.value && pricesSettled.value) {
    out.push({
      id: 'net-prices',
      value: store.safetyCount.value,
      tab: tabOf('net-prices'),
      text: store.safetyCount.value
        ? `No poe.ninja prices for this league yet. The safety net is using its last list of ${store.safetyCount.value}.`
        : 'No poe.ninja prices for this league yet, so the safety net is empty.'
    })
  } else if (store.pricesStale.value) {
    const hours = Math.round(store.priceAgeHours.value ?? 0)
    out.push({ id: 'prices-old', value: Math.floor(hours / 24), warn: true, tab: tabOf('prices-old'), text: `Prices are ${hours >= 48 ? `${Math.round(hours / 24)} days` : `${hours} hours`} old, so the safety net and price moves may be off.` })
  }
  const file = fileNote.value
  if (file) out.push({ id: 'prices-file', value: file.value, warn: true, text: file.text })
  if (store.gameFilter.value.loaded === false) out.push({ id: 'load', value: 1, warn: true, tab: 'changes', text: 'The game couldn\'t load your filter. In Options › Game, press Reload next to Item Filter, then reload it here. Still failing? Open the editor and save again.' })
  else if (store.gameOnNoApp.value) out.push({ id: 'noapp', value: props.config.noApp?.at ?? 1, warn: true, text: `The game uses your offline copy${props.config.noApp ? ` from ${dayLabel(props.config.noApp.at)}` : ''}.` })
  else if (store.wrongFilterInGame.value) out.push({ id: 'wrong', value: store.gameFilter.value.name ?? '', warn: true, text: `The game is using "${store.gameFilter.value.name}", not your saved copy.` })
  if (store.failed.value.length) out.push({ id: 'failed', value: store.failed.value.length, warn: true, tab: 'changes', text: store.failed.value.length === 1 ? '1 of your changes no longer matches a rule in the filter, so it does nothing.' : `${store.failed.value.length} of your changes no longer match a rule in the filter, so they do nothing.` })
  // Guy's pick N1: an update's changes wait for yours, until you save or undo.
  if (store.updateWaits.value) out.push({ id: 'update-waits', value: 1, passing: true, tab: 'changes', text: 'An update changed your filter. Save your changes to put it in game.' })
  if (store.sourceChanged.value) out.push({ id: 'source-changed', value: 1, passing: true, tab: 'changes', text: 'The filter you started from has changed. Save to bring your copy up to date.' })
  return out
})
// Warnings' Got it lasts until a restart, so it isn't saved.
const sessionSeen = ref<Record<string, string | number>>({})
const dockNotes = computed(() => visibleNotices(allNotes.value, {
  off: props.config.noticesOff,
  seen: { ...props.config.noticesSeen, ...sessionSeen.value }
}))
const dismissable = computed(() => dockNotes.value.filter(n => !n.passing))
// Notices with their own buttons above: the editor button is for the rest.
const OWN_BUTTONS = ['prices-file', 'noapp']
const seeable = computed(() => dismissable.value.filter(n => !OWN_BUTTONS.includes(n.id)))
const noAppNote = computed(() => dockNotes.value.some(n => n.id === 'noapp'))
const fileNoteShown = computed(() => dockNotes.value.some(n => n.id === 'prices-file'))
const updateNoteShown = computed(() => dockNotes.value.some(n => n.id === 'update-waits'))
// The editor on your unsaved changes.
function openUnsaved () {
  openTab.value = { tab: 'changes' }
  mode.value = 'editor'
  showWithOverlay(wm, props.config.wmId)
  ensureLoaded()
}

// ---- the saved file's prices (WOKEPOET-861) ----
// Guy: on startup, when the saved filter's prices are over 3 days old, suggest
// a rebuild, and confirm the league is the right one. Every save stamps the
// prices it used (store.saveNow), so a rebuild clears it.
const fileNow = ref(Date.now())
const fileTimer = setInterval(() => { fileNow.value = Date.now() }, 30 * 60 * 1000)
onUnmounted(() => { clearInterval(fileTimer) })
const fileNote = computed<{ value: string | number, text: string, league: string | null } | null>(() => {
  const c = props.config
  if (!pricesSettled.value || !store.doc.value || !store.outputSaved.value || !c.savedPricesAt) return null
  const league = store.prices.currentLeague.value ?? null
  if (league && c.savedPricesLeague && c.savedPricesLeague !== league) {
    return { value: `league:${league}`, league, text: `Your filter's prices are for ${c.savedPricesLeague}, and the app is on ${league} now.` }
  }
  const age = store.priceAgeHours.value
  const days = oldPricesDays(c.savedPricesAt, age != null ? fileNow.value - age * 3600000 : null, fileNow.value)
  if (days == null) return null
  return { value: days, league: null, text: `Your filter's prices are ${days} days old. Rebuild it with today's prices${league ? ` for ${league}` : ''}?` }
})

async function rebuild () {
  // A save writes every change: yours still unsaved go through the editor.
  if (store.userDirty()) {
    toast('Your filter has unsaved changes: save them in the editor, and today\'s prices go with them.')
    openEditor()
    showWithOverlay(wm, props.config.wmId)
    return
  }
  const priced = store.prices.lookup.value != null
  if (await store.save()) toast((priced ? 'Loot filter rebuilt with today\'s prices.' : 'Loot filter saved for this league. poe.ninja has no prices for it yet, so the safety net keeps its last list.') + store.newFileHint())
}

function otherLeague () {
  openSettingsPage(wm, 'Game & league')
}

function switchBack () {
  store.reloadInGame(true)
}

// One Strictness looser, in a file of its own (noapp.ts).
async function exportNoApp (level?: number) {
  const got = await store.exportNoApp(level)
  if (got) toast(`Saved ${got.name}${got.level != null ? `, ${LEVEL_NAMES[got.level]}` : ''}. Pick it in game when you play without woke${got.created ? ` (${RELOAD_STEPS} first: the game only sees new filters after that)` : ''}.`, { ms: 10000 })
}

function gotIt () {
  const next = markSeen(dismissable.value, props.config.noticesSeen, sessionSeen.value)
  props.config.noticesSeen = next.saved
  sessionSeen.value = next.session
}

function turnOff () {
  const ids = dismissable.value.filter(canTurnOff).map(n => n.id)
  props.config.noticesOff = [...new Set([...props.config.noticesOff, ...ids])]
}

function seeNotice () {
  const n = seeable.value[0]
  if (!n) return
  openTab.value = n.tab ? { tab: n.tab } : null
  mode.value = 'editor'
  showWithOverlay(wm, props.config.wmId)
  ensureLoaded()
}

// The icon or the card's Open row: straight to what the card is telling you. An
// editor you can see stays on its tab; one left open stays 'show' behind the game.
function openFromDock () {
  const tab = seeable.value[0]?.tab
  if (tab && (!wm.active.value || props.config.wmWants !== 'show' || mode.value === 'card')) openTab.value = { tab }
  mode.value = 'editor'
  ensureLoaded()
}

// A saved filter the game hasn't loaded. Reloading takes a key press or a click:
// GGG's rules don't allow it on a log line or a timer.
const reloadWaiting = computed(() => props.config.reloadViaChat && (store.pendingReload.value || store.netWaitsForReload.value))
const dockReadouts = computed(() => reloadWaiting.value ? [{ id: 'reload', text: 'Reload', tone: 'up' as const }] : undefined)
// While you play, only when there's something to apply: a reload waiting or a
// note that needs you. With the overlay open it stays, for the strictness
// picker (Guy, 2026-11-24: no strictness chip on screen all the time).
// A card you pinned stays too.
const dockShow = computed(() => reloadWaiting.value || (Boolean(store.doc.value) &&
  (dockNotes.value.length > 0 || (levelsOn(props.config) &&
    (wm.active.value || isPinned(dockPinId('loot-filter')) || Boolean(dockRef.value?.pinned))))))
const dockBadge = computed(() => dockNotes.value.length || null)
const dockTone = computed(() => dockNotes.value.some(n => n.warn) ? 'warn' : (dockNotes.value.some(n => n.id === 'update') ? 'accent' : undefined))

// Say it briefly when the strictness changes.
watch(() => props.config.neversink.level, (l, old) => {
  if (old != null && l !== old) dockRef.value?.peek(LEVEL_NAMES[l])
})

// The card is a one-off; showing the widget again from the menu opens the editor.
watch(() => props.config.wmWants, (wants) => {
  if (wants === 'hide') mode.value = 'editor'
  else ensureLoaded()
})

// Same placement as APT's item info: next to the stash or inventory panel,
// on the side away from the hovered item.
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
  }
})
// The card drags by its title bar (Guy 2026-12-12: "why cant i move it
// around"): once moved, it opens where you left it.
const cardPlace = reactive<Anchor>({ pos: 'cl', x: 0, y: 50 })
const cardMoved = ref(false)
watchEffect(() => {
  if (mode.value === 'card') Object.assign(cardPlace, props.config.cardAnchor ?? cardAnchor.value)
})
watch(() => [cardPlace.pos, cardPlace.x, cardPlace.y], () => {
  if (cardMoved.value && mode.value === 'card') props.config.cardAnchor = { ...cardPlace }
})

// The icon's right-click menu.
const dockMenu = computed<DockMenuAction[]>(() => [
  // Each sets the filter once, from this click.
  ...(levelsOn(props.config)
    ? [
        { label: 'Stricter', icon: 'fas fa-filter', action: () => { store.stepLevel(1).catch(() => {}) } },
        { label: 'Looser', icon: 'fas fa-border-none', action: () => { store.stepLevel(-1).catch(() => {}) } }
      ]
    : []),
  ...(store.doc.value
    ? (props.config.ownBase ? copyChoices(props.config.neversink.level) : [{ level: -1, looser: 0 }]).map(c => ({
        label: c.level < 0 ? 'Offline copy' : `Offline copy: ${choiceLabel(c, LEVEL_NAMES[c.level])}`,
        icon: 'fas fa-file-export',
        action: () => { exportNoApp(c.level < 0 ? undefined : c.level).catch(() => {}) }
      }))
    : []),
  ...(dismissable.value.length
    ? [
        ...(seeable.value.length ? [{ label: 'See the notice', icon: 'fas fa-eye', action: seeNotice }] : []),
        { label: 'Got it', icon: 'fas fa-check', action: gotIt },
        ...(dismissable.value.some(canTurnOff) ? [{ label: "Don't tell me about this", icon: 'fas fa-bell-slash', action: turnOff }] : [])
      ]
    : [])
])
</script>

<style module>
.dock {
  padding: 6px var(--w-pad) 8px;
  display: flex;
  flex-direction: column;
  gap: 5px;
}
.reload {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 8px;
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-radius-sm);
  background: var(--w-accent-soft);
}
.status {
  display: flex;
  align-items: center;
  gap: var(--w-s2);
  min-height: 26px;
  white-space: nowrap;
}
.levelName { font-size: var(--w-fs-lg); }
.levels {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 2px;
}
.levels button {
  position: relative;
  padding: 5px 0;
  font-size: var(--w-fs-xs);
  font-weight: 600;
  color: var(--w-dim);
  background: var(--w-line-soft);
  border: 0;
  border-radius: var(--w-radius-sm);
  cursor: pointer;
}
.levels button:hover { background: var(--w-accent-soft); color: var(--w-fg); }
.levels button.levelOn { background: var(--w-accent); color: var(--w-accent-fg); }
/* What auto would pick, while you've paused it. */
.levels button.levelWanted::after {
  content: "";
  position: absolute;
  left: 50%;
  bottom: -1px;
  margin-left: -3px;
  border: 3px solid transparent;
  border-bottom-color: var(--w-accent);
}
/* Same columns as the strictness buttons, so each band sits under its pick. */
.ladder {
  display: grid;
  grid-template-columns: repeat(7, minmax(0, 1fr));
  gap: 2px;
  margin-top: -2px;
  font-size: var(--w-fs-xs);
  text-align: center;
  line-height: 1.25;
  color: var(--w-dim);
  /* Two bands on one strictness, or big text: wrap inside the column, never into the next. */
  overflow-wrap: anywhere;
}
.step { border-top: 3px solid var(--w-line); padding-top: 2px; }
.stepOn { border-color: var(--w-accent); color: var(--w-fg); font-weight: 600; }
</style>
