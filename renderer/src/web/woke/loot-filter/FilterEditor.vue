<template>
  <WPanel ref="panel" data-w-switches :keys="windowKeys.help" :title="config.wmTitle || 'Loot filter'" icon="wisdom" width="68rem" max-height="85vh" :scroll="false" fill :class="{ [$style.dirtyFrame]: unsaved }"
    :busy="(store.loading.value && !!store.doc.value) || waiting > 0" :hotkey="config.editorHotkey ?? undefined">
    <template #actions>
      <ProfileSwitcher :config="config" :store="store" />
      <!-- How the filter works: lit until first opened. -->
      <button v-if="store.doc.value" type="button" :class="[$style.helpBtn, { [$style.helpLit]: helpLit }]" :aria-pressed="helpOpen" title="How the filter works"
        aria-label="How the filter works" :data-lit="helpLit ? '' : undefined" data-filter-help-btn data-goto-spot="filter-help" @click="toggleHelp">?</button>
    </template>
    <template #tabs>
      <WTabs v-model="tab" :options="tabOptions" badges data-goto-spot="editor-tabs" />
    </template>
    <template #toolbar>
      <WBackLink v-if="trail.length" :to="backTo" title="Back to where you were (mouse back button)" @back="goBack" />
      <span :title="config.sampleHotkey ? `In game, hover an item and press ${config.sampleHotkey} to find its rule: inventory, stash or ground labels. Hold Alt for items your filter hides.` : undefined" @paste.capture="onSearchPaste">
        <ItemSearchField v-model="search" :doc="store.doc.value" :area-level="searchAreaLevel" :drop="tab === 'preview'" @open-rule="openRule" @drop-item="dropPick" />
      </span>
    </template>
    <template v-if="store.error.value || banner" #banner>
      <WBanner v-if="store.error.value">{{ store.error.value }}
        <template #actions><WButton size="sm" @click="refresh">Retry</WButton></template>
      </WBanner>
      <WBanner v-else-if="banner" :tone="banner.tone">{{ banner.text }}
        <template #actions><WButton v-for="a in banner.actions" :key="a.label" size="sm" :variant="a.primary ? 'primary' : 'ghost'" @click="a.run()">{{ a.label }}</WButton></template>
      </WBanner>
    </template>

    <RulesLoading v-if="!store.doc.value && store.loading.value" />
    <WEmpty v-else-if="!store.doc.value" :art="{ item: 'Orb of Scouring' }">
      <template v-if="store.error.value">The filter couldn't be read. Press Retry, or open the filter folder and check the file.</template>
      <template v-else>Woke's filter shows what is worth picking up at today's prices, and you change what you like.</template>
      <template #actions>
        <WButton v-if="!store.error.value" size="sm" variant="primary" icon="fas fa-filter" @click="useOwnFilter">Use Woke's filter</WButton>
        <WButton size="sm" icon="fas fa-folder-open" @click="openFolder">Open filter folder</WButton>
      </template>
    </WEmpty>

    <!-- Rendered below, kept alive so Back returns to the same pile. -->
    <template v-else-if="tab === 'preview'" />
    <LootLegend v-else-if="tab === 'legend'" :key="legendKind ?? 'all'" :class="$style.legendTab" :config="config" :store="store" :start="legendKind" data-legend-tab data-goto-spot="loot-legend" />
    <LootTab v-else-if="tab === 'currency'" ref="lootTab" :store="store" :config="config" :focus="tabFocus" @open-rule="openRule" />
    <EquipmentTab v-else-if="tab === 'weights'" :store="store" :config="config" :focus="tabFocus" />
    <LookPage v-else-if="tab === 'style'" :config="config" />
    <!-- Price moves to review (step-hold.ts review mode). -->
    <PriceReviewTab v-else-if="tab === 'prices'" :store="store" :config="config" />

    <!-- changes -->
    <div v-else :class="$style.changes" class="w-scroll" data-filter-history-tab>
      <div v-if="store.problems.value.length" :class="$style.problems">
        <div v-for="(p, i) in store.problems.value.slice(0, 6)" :key="i" class="text-sm">
          <i class="fas fa-exclamation-triangle" style="color: var(--w-down);" /> {{ describeProblem(p) }}
          <WButton v-if="p.block.type && p.block.tier" size="sm" variant="ghost" @click="openRule({ type: p.block.type, tier: p.block.tier })">Open rule</WButton>
        </div>
      </div>
      <div :class="$style.changeRow">
        <i class="fas fa-bell w-dim" />
        <WToggle :model-value="dockNotice" @update:model-value="setDockNotice">Tell me on the dock icon</WToggle>
      </div>
      <div :class="$style.changeRow" data-filter-steps data-goto-spot="history">
        <WButton size="sm" variant="ghost" icon="fas fa-undo" :disabled="!store.lastStep.value" title="Undo" data-tip-keys="Ctrl + Z" data-filter-step-undo @click="store.undoStep()">Undo</WButton>
        <WButton size="sm" variant="ghost" icon="fas fa-redo" :disabled="!nextStep" :title="nextStep ? `Redo: ${nextStep}` : 'Redo'" data-tip-keys="Ctrl + Y" data-filter-step-redo @click="store.redoStep()">Redo</WButton>
        <span class="grow min-w-0 w-trunc text-sm w-dim" data-no-item-tip="your last change in words, not an item">{{ store.lastStep.value ? `Last change: ${store.lastStep.value}` : 'Nothing to undo' }}</span>
      </div>
      <div class="w-group-label" v-if="store.failed.value.length" :class="$style.historyLabel">Does nothing now</div>
      <div v-for="s in store.failed.value" :key="s.edit.id" :class="[$style.changeRow, $style.failed]" data-filter-failed>
        <i class="fas fa-exclamation-triangle w-dim" />
        <span class="grow min-w-0">
          <span class="w-trunc">{{ describeEdit(s.edit) }}</span>
          <span class="text-xs" style="color: var(--w-warn);"> · {{ s.message }}</span>
        </span>
        <WSelect v-if="!s.unnamed && homes(s.edit).length" :model-value="''" style="max-width: 16rem;"
          :options="[{ value: '', label: 'Give it a new home…' }, ...homes(s.edit).map((o, i) => ({ value: String(i), label: o.label }))]"
          @update:model-value="v => v !== '' && store.replaceEdit(rehome(s.edit, homes(s.edit)[Number(v)]))" />
        <WButton size="sm" variant="ghost" icon="fas fa-undo" title="Drop this change (you can bring it back from the note)" @click="removeEdit(s.edit)">Drop</WButton>
      </div>
      <OlderChanges :store="store" :config="config" @drop="removeEdit" />
      <div class="w-group-label" :class="$style.historyLabel">Share</div>
      <div :class="$style.changeRow">
        <i class="fas fa-share-alt w-dim" />
        <span class="grow min-w-0 text-sm w-dim">To share this profile or bring one in, open the profile menu at the top: Share… or Import a shared filter….</span>
      </div>
      <template v-if="store.saves.value.length">
        <div class="w-group-label" :class="$style.historyLabel">Earlier saves</div>
        <div v-for="h in store.saves.value" :key="h.ts" :class="$style.changeRow">
          <i class="fas fa-history w-dim" />
          <span class="grow min-w-0 w-trunc" data-no-item-tip="what that save changed in words, not an item">{{ h.label }}</span>
          <span v-if="!isWhole(h)" class="w-faint text-xs" :title="OLD_SAVE" data-filter-old-save>only rule changes</span>
          <span class="w-faint text-xs w-num" :title="new Date(h.ts).toLocaleString()">{{ agoPhrase(h.ts) }}</span>
          <WButton size="sm" variant="ghost" :title="isWhole(h) ? 'Everything you set goes back to how it was at this save. Strictness stays.' : OLD_SAVE" @click="restoreSave(h)">Go back to this</WButton>
        </div>
      </template>
    </div>

    <KeepAlive>
      <PreviewTab v-if="store.doc.value && tab === 'preview'" :store="store" :config="config" :anchor="panel?.el" :picks="previewPicks" @open-rule="openRule"
        @drop-pick="key => previewPicks = previewPicks.filter(p => p.key !== key)" />
    </KeepAlive>

    <!-- The tutorial (filter-tour.ts): the first-open tour, and the ? page. -->
    <TourCard v-if="tourOn" :key="tourRun" :steps="FILTER_TOUR_STEPS" :tour="FILTER_TOUR" label="Loot filter tour" :scope="`#widget-${config.wmId} `"
      :replay="tourReplay" spot need-first data-filter-tour @end="endTour" />
    <FilterHelp v-if="helpOpen" :config="config" :store="store" :top="headHeight" @close="helpOpen = false" @replay="replayTour" @show="showMe" />

    <template #footer>
      <!-- Unsaved (as on the Atlas tree): a gold frame, a stamp and a bigger
           Save, because changes do nothing in game until they're saved. -->
      <div class="flex items-center gap-2" :class="unsaved ? $style.unsavedRow : 'w-full'" data-goto-spot="editor-footer">
        <template v-if="unsaved"><span :class="$style.unsavedDot" /><span :class="$style.unsavedStamp" role="status">Unsaved</span></template>
        <!-- Short: what's unsaved, hover for the list. -->
        <span v-if="unsaved && store.unsavedSteps.value.length" ref="chgEl" :class="[$style.chg, 'text-xs']" tabindex="0" data-filter-unsaved-count
          @mouseenter="openChg" @mouseleave="closeChgSoon" @focus="openChg" @blur="closeChgSoon">{{ countOf(store.unsavedSteps.value.length, 'change') }}</span>
        <Teleport to="body">
          <div v-if="chgOpen && unsaved" :class="$style.chgList" :style="chgPos" data-filter-unsaved-list data-no-item-tip="the names of your changes, not items" @mouseenter="keepChg" @mouseleave="closeChgSoon">
            <b>Since your last save</b>
            <span v-for="x in store.unsavedSteps.value.slice(0, 12)" :key="x.ts" :class="$style.chgLine">{{ x.label }}</span>
            <span v-if="store.unsavedSteps.value.length > 12" class="w-faint">…and {{ store.unsavedSteps.value.length - 12 }} more</span>
          </div>
        </Teleport>
        <span class="text-xs grow w-trunc" data-filter-foot :style="store.error.value ? 'color: var(--w-down)' : ''" :class="store.error.value ? '' : 'w-dim'">
          <template v-if="store.error.value">{{ store.error.value }}</template>
          <template v-else-if="noAppDone"><span data-filter-noapp-saved>Saved <span class="w-num">{{ noAppDone.name }}</span>, {{ LEVEL_NAMES[noAppDone.level] }}{{ noAppDone.leagueStart ? ' · League start: not included' : '' }}</span></template>
          <template v-else>
            <span class="w-num" title="The file Save writes">{{ outName }}</span>
            <!-- Short, so it fits beside Undo: the steps are in the pop-up and on hover. -->
            <span v-if="store.pendingReload.value && !unsaved" :title="store.newInGame.value ? `To use it, ${RELOAD_STEPS}, then press Reload now` : 'Press Reload now to use it'"> · not in game yet</span>
            <template v-else-if="!store.dirty.value && store.lastSaved.value"> · saved</template>
          </template>
        </span>
        <WButton v-if="store.lastStep.value" size="sm" variant="ghost" icon="fas fa-undo" :title="`Undo: ${store.lastStep.value} (Ctrl + Z)`" data-filter-undo @click="store.undoStep()">Undo <span :class="$style.lastStep">{{ store.lastStep.value }}</span><span :class="$style.keys">Ctrl Z</span></WButton>
        <WButton v-if="unsaved && config.savedSettings" size="sm" variant="ghost" icon="fas fa-trash-alt" :class="$style.discard" title="Back to what your last save wrote; Undo brings it all back" data-filter-discard @click="discard">Discard</WButton>
        <WButton size="sm" variant="ghost" icon="fas fa-folder-open" title="Open the filter folder" aria-label="Open the filter folder" @click="openFolder" />
        <WButton v-if="noAppDone && !noAppDone.created" size="sm" variant="ghost" title="Type /itemfilter in chat now to play on the offline copy" data-filter-noapp-use @click="useNoApp">Use it now</WButton>
        <WButton v-else-if="!noAppDone" size="sm" variant="ghost" icon="fas fa-file-export" :disabled="!store.doc.value || store.exportingNoApp.value" data-goto-spot="noapp-copy" data-filter-noapp
          title="Save a copy: pick its Strictness" @click="pickNoApp">Offline copy</WButton>
        <WInfo v-if="!noAppDone" :text="NO_APP_HELP" data-filter-noapp-info />
        <WButton v-if="config.reloadViaChat && store.outputSaved.value && !unsaved" size="sm" variant="ghost" title="Type /itemfilter in chat now to reload the saved filter" @click="store.reloadInGame(true)">Reload now</WButton>
        <WButton size="sm" variant="primary" :disabled="store.saving.value || !store.doc.value" title="Ctrl + S" @click="store.save({ reloadNow: true })">{{ config.reloadViaChat ? 'Save + reload' : 'Save' }}<span v-if="unsaved" :class="$style.keys">Ctrl S</span></WButton>
      </div>
    </template>
  </WPanel>
</template>

<script setup lang="ts">
import { isPoe2Loot } from './loot-game'
import { computed, defineAsyncComponent, nextTick, onBeforeUnmount, onUnmounted, provide, ref, shallowRef, watch } from 'vue'
import { closeOnHide } from './close-on-hide'
import { WPanel, WButton, WSelect, WTabs, WToggle, WEmpty, WBanner, WInfo, agoPhrase, openMenu, toast } from '../ui'
import WBackLink from '../ui/WBackLink.vue'
import ProfileSwitcher from './ProfileSwitcher.vue'
import { useWindowKeys } from '../ui/window-keys'
import ItemSearchField from './ItemSearchField.vue'
import type { SearchItem } from './item-search'
import type { FilterRarity, ItemFacts } from './item-facts'
import PreviewTab from './PreviewTab.vue'
import EquipmentTab from './EquipmentTab.vue'
import PriceReviewTab from './PriceReviewTab.vue'
import LookPage from './LookPage.vue'
import OlderChanges from './OlderChanges.vue'
import { CURRENCY_TYPE } from './currency-settings'
import { OWN_REST_TYPE, PLAIN_GEAR } from './own-base'
import { TURN_OFF_IDS } from './notices'
import RulesLoading from './RulesLoading.vue'
// The Loot tab loads when opened: the price check's score card shares this
// chunk, and the Loot tab's pages and grounds would ride along into memory.
const LootTab = defineAsyncComponent(() => import('./LootTab.vue'))
// The tutorial loads when it shows.
const TourCard = defineAsyncComponent(() => import('../shared/TourCard.vue'))
const FilterHelp = defineAsyncComponent(() => import('./FilterHelp.vue'))
const LootLegend = defineAsyncComponent(() => import('./LootLegend.vue'))
import { legendAsk } from './legend-ask'
import { FILTER_HELP, FILTER_TOUR, FILTER_TOUR_STEPS, SAMPLE_ITEM } from './filter-tour'
import type { HelpTile } from './filter-tour'
import { hintsOff, isHintDone, overlayOpen, retireHint } from '../shared/hints'
import { allOpen } from './all-open'
import { WEIGHT_TYPE } from './weights'
import { gearRanksAsk, takeRanksAsk } from './gear-drag'
import { LOOK_RULE_TYPE } from './look'
import { RULE_TYPE } from './rules'
import { LEVEL_NAMES } from './strictness'
import { choiceLabel, copyChoices } from './noapp'
import { describeProblem } from './validate'
import type { LootFilterStore } from './store'
import { countOf } from './store'
import { levelsOn, outputName } from './widget'
import type { LootFilterWidget, SavePoint } from './widget'
import { isWhole } from './history-file'
import { RELOAD_STEPS } from './new-file'
import { OWN_RULE_TYPE, describeEdit, rehome, rehomeOptions } from './edits'
import type { RehomeOption } from './edits'
import type { FilterEdit } from './edits'
import { ruleLabel } from './parse'
import type { FilterBlock } from './parse'
import { navStamp } from './nav'
import { hostRequest } from '../shared/host'
import { flashLevellingSpot } from './levelling-spot'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  // Group/tier to show first (from the sample card).
  focus?: { type: string, tier: string, itemClass?: string } | null
  // A tab to show (from the dock card). A new object each time.
  openTab?: { tab: 'prices' | 'currency' | 'changes' | 'weights' | 'preview' } | null
}>()

const emit = defineEmits<{ (e: 'close' | 'tab-opened'): void, (e: 'paste-item', text: string): void }>()

// Pasting a copied item finds its rule, like the hotkey does in game.
function onSearchPaste (e: ClipboardEvent) {
  const text = e.clipboardData?.getData('text') ?? ''
  if (!text.startsWith('Item Class:')) return
  e.preventDefault()
  emit('paste-item', text)
}

const tabFocus = ref<string | null>(null)
// The tab a jump's focus is for. Kept until another tab opens: the Loot tab
// is a lazy chunk that mounts after the next tick, so a focus cleared then
// never reached it (Go to rule opened Currency, not Gems).
let focusTab: string | null = null
// Loot, Gear, Style, Preview and History.
const tab = ref<'preview' | 'legend' | 'currency' | 'weights' | 'style' | 'prices' | 'changes'>('currency')
// Base ranks is a section of the Gear tab.
function openRanks () {
  // Kept till another tab opens (focusTab): the Gear tab mounts after the next
  // tick. Asked again: cleared first, so the tab sees a change.
  if (tab.value === 'weights' && tabFocus.value === 'ranks') { tabFocus.value = null; nextTick(() => { tabFocus.value = 'ranks' }).catch(() => {}) } else tabFocus.value = 'ranks'
  tab.value = 'weights'
  focusTab = 'weights'
}
watch(gearRanksAsk, () => { if (takeRanksAsk('tab')) openRanks() }, { immediate: true })
const search = ref('')
// The Loot tab's pages filter their rows by this one field: no second
// search box on the page.
provide('lootSearch', search)
// The search box shows items as they drop where you are now.
const searchAreaLevel = computed(() => props.store.areaLevel.value ?? props.config.fallbackAreaLevel)
// Items searched on the Preview tab lie on its ground, newest first, a few at most.
const previewPicks = shallowRef<Array<{ key: string, item: SearchItem, rarity: FilterRarity, facts?: ItemFacts }>>([])
function dropPick (p: { item: SearchItem, rarity: FilterRarity, facts?: ItemFacts }) {
  // A pasted copy is its own drop, apart from the plain base.
  const key = p.facts ? `pasted|${Date.now()}` : `${p.item.kind}|${p.item.name}|${p.item.gear ? p.rarity : ''}`
  previewPicks.value = [{ key, ...p }, ...previewPicks.value.filter(x => x.key !== key)].slice(0, 6)
}
const outName = computed(() => levelsOn(props.config) ? outputName(props.config) : '—')

// The dock icon's notices (prices, safety net): on or off as a set.
const dockNotice = computed(() => !TURN_OFF_IDS.every(id => props.config.noticesOff.includes(id)))
function setDockNotice (on: boolean) {
  props.config.noticesOff = on
    ? props.config.noticesOff.filter(id => !TURN_OFF_IDS.includes(id))
    : [...new Set([...props.config.noticesOff, ...TURN_OFF_IDS])]
}

const tabOptions = computed(() => [
  { value: 'currency', label: 'Loot', title: 'Everything that drops, by what it is worth, with your own rules first' },
  { value: 'weights', label: 'Gear', title: isPoe2Loot() ? 'Rare gear, charms and flasks by a score you tune, and base ranks' : 'Rare gear, flasks and tinctures by a score you tune, base ranks and special gear' },
  { value: 'style', label: 'Style', title: 'The look and sound of the whole filter' },
  { value: 'prices', label: 'Price updates', count: props.store.reviewCount.value || undefined, title: 'How your filter follows poe.ninja prices: by itself or asking you first, and what moved each day' },
  { value: 'preview', label: 'Preview' },
  { value: 'legend', label: 'Legend', title: 'Every class from Small to Tink, with its map icon' },
  { value: 'changes', label: 'History', count: props.store.failed.value.length || undefined }
])

interface BannerAction { label: string, run: () => void, primary?: boolean }
const banner = computed<{ text: string, tone: 'warn' | 'info', actions: BannerAction[] } | null>(() => bannerOf())
function bannerOf (): { text: string, tone: 'warn' | 'info', actions: BannerAction[] } | null {
  const s = props.store
  const failed = s.failed.value.length
  const review = { label: 'Review changes', run: () => { tab.value = 'changes' } }
  if (failed) return { tone: 'warn', actions: [review], text: failed > 1 ? `${failed} of your changes do nothing in this filter. See History.` : '1 of your changes does nothing in this filter. See History.' }
  if (s.problems.value.length) return { tone: 'warn', actions: [review], text: 'The game would reject this filter as it is. See History for the rule to fix.' }
  if (s.gameFilter.value.loaded === false) {
    return { tone: 'warn', actions: [], text: 'The game couldn\'t load your filter last time it tried. In Options › Game, press Reload next to Item Filter, then reload it here. Still failing? Save again; the syntax check will name the rule if one is broken.' }
  }
  if (s.wrongFilterInGame.value) {
    return {
      tone: 'warn',
      text: `Your changes won't show in game: it's using "${s.gameFilter.value.name}", not your saved copy "${outName.value.replace(/\.filter$/i, '')}".`,
      actions: props.config.reloadViaChat ? [{ label: 'Use mine in game', primary: true, run: () => s.reloadInGame(true) }] : []
    }
  }
  return null
}

// What Redo puts back.
const nextStep = computed(() => props.store.timeline.value.steps[props.store.timeline.value.at]?.label ?? null)

function homes (edit: FilterEdit): RehomeOption[] {
  return props.store.doc.value ? rehomeOptions(props.store.doc.value, edit).slice(0, 40) : []
}

// Where a jump came from, for Back and the mouse's back button.
interface Place { tab: typeof tab.value, search: string, stamp: number }
const trail = ref<Place[]>([])

function rememberPlace () {
  trail.value = [...trail.value.slice(-19), { tab: tab.value, search: search.value, stamp: navStamp() }]
}

// The back link names the tab it goes to.
const backTo = computed(() => {
  const place = trail.value[trail.value.length - 1]
  if (!place) return 'Back'
  return tabOptions.value.find(o => o.value === place.tab)?.label || 'Back'
})
function goBack () {
  const place = trail.value[trail.value.length - 1]
  if (!place) return
  trail.value = trail.value.slice(0, -1)
  tab.value = place.tab
  search.value = place.search
}

const lootTab = ref<{ lastStep: () => number, back: () => void } | null>(null)
// Ctrl + Z / Y step the filter's changes while this window is up; Ctrl + S
// saves (and reloads) from inside it, a field too, never with nothing to save
// (it'd type /itemfilter).
const windowKeys = useWindowKeys(() => panel.value?.el, {
  undo: () => { props.store.undoStep() },
  redo: () => { props.store.redoStep() },
  save (repeat) {
    if (!repeat && unsaved.value && props.store.doc.value && !props.store.saving.value) props.store.save({ reloadNow: true }).catch(() => {})
  },
  back () {
    const jump = trail.value[trail.value.length - 1]
    // The Loot tab's own page steps (a row on Always on opened its page),
    // when they're newer than the editor's last jump.
    const loot = tab.value === 'currency' ? lootTab.value : null
    const lootStep = loot?.lastStep() ?? 0
    if (loot && lootStep && lootStep > (jump?.stamp ?? 0)) { loot.back(); return }
    if (jump) goBack()
  }
}, { shown: () => props.config.wmWants === 'show', undoAnywhere: true })

// The footer's "N changes": hover lists them, above the footer, outside the
// panel so nothing clips it.
const chgEl = ref<HTMLElement | null>(null)
const chgOpen = ref(false)
onBeforeUnmount(closeOnHide(() => { chgOpen.value = false }))
const chgPos = ref<Record<string, string>>({})
let chgTimer: ReturnType<typeof setTimeout> | undefined
function openChg () {
  clearTimeout(chgTimer)
  const r = chgEl.value?.getBoundingClientRect()
  if (!r) return
  chgPos.value = { left: `${Math.round(r.left)}px`, bottom: `${Math.round(window.innerHeight - r.top + 6)}px` }
  chgOpen.value = true
}
function keepChg () { clearTimeout(chgTimer) }
function closeChgSoon () {
  clearTimeout(chgTimer)
  chgTimer = setTimeout(() => { chgOpen.value = false }, 200)
}
onUnmounted(() => clearTimeout(chgTimer))

// Discard: back to the last save at once, with Undo.
function discard () {
  const n = props.store.unsavedSteps.value.length
  const undo = props.store.discardUnsaved()
  if (undo) toast(`Discarded ${n ? countOf(n, 'change') : 'your changes'}, back to your last save`, { anchor: panel.value?.el, undo })
}

// A jump to a rule can carry the item and the block that caught it, so a Loot
// step rule (one rule for many sections) opens the item's own row.
interface RuleJump { type: string, tier: string | null, base?: string, facts?: ItemFacts | null, block?: FilterBlock | null, levelling?: boolean, itemClass?: string }

function openRule (rule: RuleJump) {
  openOwn(rule, true).catch(() => {})
}

let jumpSeq = 0
// Jumps waiting for prices: the window shows it's busy.
const waiting = ref(0)
onUnmounted(() => { jumpSeq++ })
watch(() => props.focus, (f) => {
  if (!f) return
  // Newer than a jump still waiting for prices.
  jumpSeq++
  if (openOnTab(f)) return
  openOwn({ type: f.type, tier: f.tier, itemClass: f.itemClass }).catch(() => {})
}, { immediate: true })

// A Loot or Gear rule opens on its tab. The rule's tier says which page (Alt+F's
// "Open on the Loot tab"); once, so opening the tab later starts where it always
// does. Special gear's rows are on the Gear tab.
function openOnTab (f: { type: string, tier: string | null }): boolean {
  if (f.type !== WEIGHT_TYPE && f.type !== CURRENCY_TYPE) return false
  const at = f.tier || null
  const to = f.type === CURRENCY_TYPE && !/^cat:sg[a-z]+:/.test(f.tier ?? '') ? 'currency' : 'weights'
  // The same row again (the search box on the Loot tab): clear it first, so
  // the tab sees a change and scrolls there once more.
  if (tab.value === to && tabFocus.value === at && at) { tabFocus.value = null; nextTick(() => { tabFocus.value = at }).catch(() => {}) } else tabFocus.value = at
  tab.value = to
  focusTab = to
  return true
}

// Where a rule opens: every jump lands on the tab that owns the item: a Loot
// step rule on the item's own row, as Alt+F's Go to rule does, levelling on
// Loot › Levelling, your rules on Your rules, the look on Style. A rule with
// no page of its own says so and stays put. A newer jump wins over one still
// loading the Loot row lookup.
async function openOwn (r: RuleJump, remember = false) {
  const seq = ++jumpSeq
  let type = r.type
  let tier = r.tier
  let block = r.block ?? null
  // An item's own rule (Always show / Hide from Preview or Alt+F) belongs to
  // the rule it was made from.
  const made = type === OWN_RULE_TYPE && block?.editId != null ? props.config.edits.find((e): e is Extract<FilterEdit, { kind: 'item' }> => e.id === block!.editId && e.kind === 'item') : undefined
  if (made) { type = made.type; tier = made.tier; block = block && { ...block, type, tier } }
  const toLevelling = r.levelling || type === 'woke->levelling' || type === 'woke->build'
  if (toLevelling) { type = CURRENCY_TYPE; tier = 'levelling' } else if ((type === OWN_REST_TYPE || (type === CURRENCY_TYPE && /^s[0-5]$/.test(tier ?? ''))) && r.facts && block) {
    const { lootPlaceOf, pricesIn } = await import('./loot-place')
    if (seq !== jumpSeq) return
    // Plain gear has its own tab, whatever the prices.
    if (type !== OWN_REST_TYPE || !PLAIN_GEAR.test(tier ?? '')) {
      // Whatever you do meanwhile wins: another tab or Loot page, or other words in the search.
      const at = () => [tab.value, search.value, lootTab.value?.lastStep()].join('|')
      const from = at()
      waiting.value++
      await pricesIn(props.store).finally(() => { waiting.value-- })
      if (seq !== jumpSeq || at() !== from) return
    }
    const p = lootPlaceOf(props.store, r.facts, block)
    if (p) { type = CURRENCY_TYPE; tier = `cat:${p.cat}:${p.name}` }
  }
  if (type === OWN_REST_TYPE && PLAIN_GEAR.test(tier ?? '')) { type = WEIGHT_TYPE; tier = 'weights' }
  if (type === RULE_TYPE) { type = CURRENCY_TYPE; tier = 'own' }
  const lands = type === LOOK_RULE_TYPE || type === WEIGHT_TYPE || type === CURRENCY_TYPE
  // Back and a cleared search only when it goes somewhere. A jump from the
  // Loot tab to another Loot page: the Loot tab keeps that step itself, so
  // mouse back has no dead press.
  if (lands) { if (remember && !(type === CURRENCY_TYPE && tab.value === 'currency')) rememberPlace(); search.value = '' }
  if (type === LOOK_RULE_TYPE) { tab.value = 'style'; return }
  if (openOnTab({ type, tier })) {
    // The page opens at its top; the reason a levelling gear rule hides an item is
    // its class's tile in Your build ("generic filter window").
    const cls = r.itemClass ?? r.facts?.itemClass
    if (r.type === 'woke->levelling' && cls) flashLevellingSpot(cls)
    return
  }
  toast(`${ruleLabel(r.type, r.tier)} has no page of its own`, { anchor: panel.value?.el })
}

watch(tab, t => { if (focusTab && t !== focusTab) { focusTab = null; tabFocus.value = null } })

watch(() => props.openTab, (t) => {
  if (!t) return
  if (t.tab === 'weights') {
    // Rare gear (What's new "Show me"), whichever Gear section was open.
    tabFocus.value = 'rares'; tab.value = 'weights'; nextTick(() => { tabFocus.value = null }).catch(() => {})
    emit('tab-opened')
    return
  }
  tab.value = t.tab
  // Once: the editor is rebuilt each time it opens, and must not come back here.
  emit('tab-opened')
}, { immediate: true })

const unsaved = computed(() => props.store.dirty.value && !props.store.error.value)

const panel = ref<InstanceType<typeof WPanel> | null>(null)

// ---- the tutorial (filter-tour.ts) ----
// The tour runs the first time the window shows our own filter; Replay tour
// on the ? page runs it again.
const tourRun = ref(0)
const tourReplay = ref(false)
const helpOpen = ref(false)
// The Legend tab, on the class a Loot page asked for; forgotten on leaving.
const legendKind = ref<string | null>(null)
watch(legendAsk, a => { if (Date.now() - a.at < 15_000) { legendKind.value = a.kind; tab.value = 'legend'; helpOpen.value = false } }, { immediate: true })
watch(tab, t => { if (t !== 'legend') legendKind.value = null })
// Read once a run: the last card retires it, and stays up until closed.
const tourWanted = ref(!isHintDone(FILTER_TOUR))
const tourOn = computed(() => tourWanted.value && overlayOpen.value && !!props.store.doc.value && props.config.wmWants === 'show' && !helpOpen.value &&
  (tourReplay.value || !hintsOff()))
watch(() => props.config.wmWants, (w) => {
  if (w === 'show') return
  tourReplay.value = false
  tourWanted.value = !isHintDone(FILTER_TOUR)
})
function endTour () {
  tourReplay.value = false
  tourWanted.value = false
}
const helpLit = computed(() => !helpOpen.value && !hintsOff() && !isHintDone(FILTER_HELP))
const headHeight = ref(32)
function toggleHelp () {
  if (helpOpen.value) { helpOpen.value = false; return }
  headHeight.value = panel.value?.el?.querySelector<HTMLElement>('[data-widget-drag]')?.offsetHeight ?? 32
  helpOpen.value = true
  retireHint(FILTER_HELP)
}
function replayTour () {
  helpOpen.value = false
  tab.value = 'currency'
  tourReplay.value = true
  tourWanted.value = true
  tourRun.value++
}
// Show me: to the tab, then the part scrolled to and flashed (What's new's
// flash). Alt+F's opens the Alt+F card on a sample Chaos Orb.
function showMe (t: HelpTile) {
  helpOpen.value = false
  if ('sample' in t.show) { emit('paste-item', SAMPLE_ITEM); return }
  const at = t.show
  tab.value = at.tab
  if (at.open) allOpen.value = true
  import('../tab-bar/goto-flash').then(m => { m.flashAt(`#widget-${props.config.wmId} ${at.at}`, `loot filter help: ${t.id}`) }).catch(() => {})
}

// No "are you sure": drop now, offer Undo (P9).
function removeEdit (e: FilterEdit) {
  const undo = props.store.removeEdit(e.id)
  toast(`Dropped: ${describeEdit(e)}`, { anchor: panel.value?.el, undo })
}

// A save kept by an older version holds less: say so.
const OLD_SAVE = 'An older save: it only holds rule changes. Loot steps, looks, Gear and your own rules stay as they are now.'
function restoreSave (h: SavePoint) {
  const undo = props.store.restore(h.ts)
  toast(isWhole(h) ? 'Your filter is back the way it was at that save' : 'Your rule changes are back the way they were. That older save holds nothing else', { anchor: panel.value?.el, undo })
}

// The store loads it on the change.
function useOwnFilter () {
  props.config.ownBase = true
  tab.value = 'currency'
}

async function refresh () {
  await props.store.listFiles()
  await props.store.load()
}

function openFolder () {
  hostRequest('filter-folder', { dir: props.config.folder }).catch(() => {})
}

// The no-app copy (noapp.ts): the footer says what it wrote, with Use it now,
// for a little while. The "i" beside No-app copy ("what does it actually
// mean").
const NO_APP_HELP = `A frozen copy of your filter for when woke isn't running. Woke never rewrites it, and your woke filter stays as it is.
- Keeps your changes, build rules and the safety net at today's prices.
- Pick its Strictness as you save it: yours, or looser for weeks off as prices drift. League start's looser rules aren't in it.
- Pick it in the game's item filter list. Back in woke, the loot filter icon offers Switch back.`
const noAppDone = shallowRef<{ name: string, level: number, created: boolean, leagueStart: boolean } | null>(null)
let noAppTimer: ReturnType<typeof setTimeout> | undefined
// Pick the copy's Strictness first.
function pickNoApp (e: MouseEvent) {
  const from = props.config.neversink.level
  openMenu(e, copyChoices(from).map(c => ({ label: choiceLabel(c, LEVEL_NAMES[c.level]), icon: 'fas fa-file-export', action: () => { exportNoApp(c.level).catch(() => {}) } })))
}
async function exportNoApp (level: number) {
  const got = await props.store.exportNoApp(level)
  if (!got) return
  noAppDone.value = got
  // The game lists a new filter file only after its Reload: Use it now would fail.
  if (got.created) toast(`Saved as a new filter file. To use it, ${RELOAD_STEPS}, then pick it there.`, { ms: 12000 })
  clearTimeout(noAppTimer)
  noAppTimer = setTimeout(() => { noAppDone.value = null }, 20000)
}
function useNoApp () {
  const name = noAppDone.value?.name
  noAppDone.value = null
  if (name) props.store.useFilter(name)
}
onUnmounted(() => { clearTimeout(noAppTimer) })
</script>
<style module>
.helpBtn {
  width: 20px;
  height: 20px;
  display: grid;
  place-items: center;
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
  color: var(--w-dim);
  font-weight: 600;
  font-size: var(--w-fs-xs);
  line-height: 1;
}
.helpBtn:hover, .helpBtn[aria-pressed='true'] { color: var(--w-fg); border-color: var(--w-accent); }
.helpLit { color: var(--w-accent); border-color: var(--w-accent); box-shadow: 0 0 0 2px var(--w-accent-soft); }
.dirtyFrame {
  outline: 2px solid var(--w-accent);
  outline-offset: -1px;
  box-shadow: 0 0 18px color-mix(in srgb, var(--w-accent) 45%, transparent), 0 10px 30px rgb(0 0 0 / 0.5);
}
.unsavedRow {
  /* Wider than the footer's padding box: no w-full, it grows into the margins. */
  flex: 1 1 auto;
  min-width: 0;
  margin: -5px calc(-1 * var(--w-pad));
  padding: 5px var(--w-pad);
  background: color-mix(in srgb, var(--w-accent) 12%, transparent);
}
.unsavedStamp {
  font-family: var(--w-caps-face);
  font-weight: 600;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--w-accent);
  white-space: nowrap;
}
.unsavedDot { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--w-accent); }
@media (prefers-reduced-motion: no-preference) {
  .unsavedDot { animation: unsavedPulse 2.4s ease-in-out infinite; }
}
@keyframes unsavedPulse { 50% { opacity: 0.35; } }
.chg { position: relative; text-decoration: underline dotted; cursor: help; color: var(--w-fg); }
.chgList { display: flex; position: fixed; z-index: 1000; width: 20rem; font-size: var(--w-fs-sm); padding: 6px 8px; flex-direction: column; gap: 1px; background: var(--w-panel); border: 1px solid var(--w-accent, #c8a565); border-radius: var(--w-r-sm); box-shadow: 0 6px 18px rgba(0, 0, 0, .5); white-space: normal; cursor: default; }
.chgLine { padding: 2px 4px; color: var(--w-fg); }
.lastStep { display: inline-block; max-width: 9rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; vertical-align: bottom; opacity: 0.75; text-transform: none; letter-spacing: 0; margin-left: 4px; }
.discard { color: var(--w-down, #e8957f); }
.keys { font-family: var(--w-mono); font-size: 0.85em; opacity: 0.75; margin-left: 6px; }
.changes {
  max-height: min(36rem, calc(70vh / var(--w-ui-scale, 1)));
  /* Fills the window once it's resized (WPanel's data-w-sized). */
  flex: 1 1 auto;
  min-height: 0;
  padding: 6px 0;
}
:global([data-w-sized]) .changes { max-height: none; }
.changeRow {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 6px var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
}
.problems {
  padding: 6px var(--w-pad);
  display: flex;
  flex-direction: column;
  gap: 4px;
  border-bottom: 1px solid var(--w-line-soft);
}
.historyLabel {
  padding: 12px var(--w-pad) 4px;
}
.failed {
  background: rgba(224, 103, 90, 0.08);
}
.legendTab { flex: 1; min-height: 0; overflow: auto; padding: 8px var(--w-pad); }
</style>
