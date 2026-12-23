<template>
  <WPanel ref="panel" data-w-switches :keys="windowKeys.help" :title="config.wmTitle || 'Loot filter'" icon="wisdom" width="68rem" max-height="85vh" :scroll="false" fill :class="{ [$style.dirtyFrame]: unsaved }"
    :busy="store.loading.value && !!store.doc.value" :hotkey="config.editorHotkey ?? undefined">
    <template #actions>
      <ProfileSwitcher :config="config" :store="store" />
      <!-- How the filter works (Guy's pick C): lit until first opened. -->
      <button v-if="ours && store.doc.value" type="button" :class="[$style.helpBtn, { [$style.helpLit]: helpLit }]" :aria-pressed="helpOpen" title="How the filter works"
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
      <template v-if="store.error.value">The filter couldn't be read. Pick another one above, or fix the file and press Retry.</template>
      <template v-else>Start with Woke's filter, or pick a filter file from the list above.</template>
      <template #actions>
        <WButton v-if="!store.error.value" size="sm" variant="primary" icon="fas fa-filter" @click="pickSource('own')">Use Woke's filter</WButton>
        <WButton size="sm" icon="fas fa-folder-open" @click="openFolder">Open filter folder</WButton>
      </template>
    </WEmpty>

    <RulesTab v-else-if="tab === 'rules'" ref="rulesTab" :store="store" :config="config" :sel="sel" :anchor="panel?.el"
      @open-rule="jumpTo" @drop-edit="removeEdit" @clear-search="search = ''" />

    <!-- Rendered below, kept alive so Back returns to the same pile. -->
    <template v-else-if="tab === 'preview'" />
    <LootLegend v-else-if="tab === 'legend'" :key="legendKind ?? 'all'" :class="$style.legendTab" :config="config" :store="store" :start="legendKind" data-legend-tab data-goto-spot="loot-legend" />
    <LootTab v-else-if="tab === 'currency'" ref="lootTab" :store="store" :config="config" :focus="tabFocus" @open-rule="r => jumpTo(r.type, r.tier)" />
    <EquipmentTab v-else-if="tab === 'weights'" :store="store" :config="config" :focus="tabFocus" @open-rule="openRule" />
    <LookPage v-else-if="tab === 'style'" :store="store" :config="config" />
    <!-- A filter file that isn't ours: its own rules, presets and price moves. -->
    <PresetsTab v-else-if="tab === 'presets'" :store="store" :config="config" />
    <GearTab v-else-if="tab === 'gear'" :store="store" :config="config" view="table" @open-rule="openRule" />
    <!-- Our own filter: price moves to review (step-hold.ts review mode). -->
    <PriceReviewTab v-else-if="tab === 'prices' && ours" :store="store" :config="config" />
    <PricesTab v-else-if="tab === 'prices'" :store="store" :config="config" :anchor="panel?.el" @open-rule="r => jumpTo(r.type, r.tier, r.base)" @open-loot="tab = 'currency'" />

    <!-- changes -->
    <div v-else :class="$style.changes" class="w-scroll" data-filter-history-tab>
      <div v-if="store.problems.value.length" :class="$style.problems">
        <div v-for="(p, i) in store.problems.value.slice(0, 6)" :key="i" class="text-sm">
          <i class="fas fa-exclamation-triangle" style="color: var(--w-down);" /> {{ describeProblem(p) }}
          <WButton v-if="p.block.type && p.block.tier" size="sm" variant="ghost" @click="jumpTo(p.block.type!, p.block.tier!)">Open rule</WButton>
        </div>
      </div>
      <div :class="$style.changeRow">
        <i class="fas fa-bell w-dim" />
        <WToggle :model-value="dockNotice" @update:model-value="setDockNotice">Tell me on the dock icon</WToggle>
      </div>
      <HistoryList :store="store" data-goto-spot="history" />
      <div class="w-group-label" v-if="config.edits.length || activePriceMoves" :class="$style.historyLabel">In effect now</div>
      <div v-if="activePriceMoves" :class="$style.changeRow">
        <i class="fas fa-chart-line w-dim" />
        <span class="grow min-w-0">{{ activePriceMoves }} item{{ activePriceMoves === 1 ? '' : 's' }} moved by prices</span>
      </div>
      <WEmpty v-if="!config.edits.length && !activePriceMoves && !store.timeline.value.steps.length" icon="fas fa-pen">No changes yet. Sample an item with <WKbd v-if="config.sampleHotkey" :keys="config.sampleHotkey" /> or edit a tier here.</WEmpty>
      <div v-for="s in store.statuses.value" :key="s.edit.id" :class="[$style.changeRow, { [$style.failed]: !s.ok }]">
        <i :class="iconFor(s.edit.kind)" class="w-dim" />
        <span class="grow min-w-0">
          <span class="w-trunc">{{ describeEdit(s.edit) }}</span>
          <span v-if="!s.ok" class="text-xs" style="color: var(--w-warn);"> · {{ s.message }}</span>
        </span>
        <WSelect v-if="!s.ok && homes(s.edit).length" :model-value="''" style="max-width: 16rem;"
          :options="[{ value: '', label: 'Give it a new home…' }, ...homes(s.edit).map((o, i) => ({ value: String(i), label: o.label }))]"
          @update:model-value="v => v !== '' && store.replaceEdit(rehome(s.edit, homes(s.edit)[Number(v)]))" />
        <WButton size="sm" variant="ghost" icon="fas fa-undo" title="Drop this change (you can bring it back from the note)" @click="removeEdit(s.edit)">Drop</WButton>
      </div>
      <div class="w-group-label" :class="$style.historyLabel">Share</div>
      <div :class="$style.changeRow">
        <i class="fas fa-share-alt w-dim" />
        <span class="grow min-w-0 text-sm w-dim">To share this profile or bring one in, open the profile menu at the top: Share… or Import a shared filter….</span>
      </div>
      <template v-if="store.saves.value.length">
        <div class="w-group-label" :class="$style.historyLabel">Earlier saves</div>
        <div v-for="h in store.saves.value" :key="h.ts" :class="$style.changeRow">
          <i class="fas fa-history w-dim" />
          <span class="grow min-w-0 w-trunc">{{ h.label }}</span>
          <span class="w-faint text-xs w-num" :title="new Date(h.ts).toLocaleString()">{{ agoPhrase(h.ts) }}</span>
          <WButton size="sm" variant="ghost" title="Put your changes back the way they were at this save" @click="restoreSave(h.ts)">Go back to this</WButton>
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
        <!-- Short (Guy 2026-11-29): what's unsaved, hover for the list. -->
        <span v-if="unsaved && store.unsavedSteps.value.length" ref="chgEl" :class="[$style.chg, 'text-xs']" tabindex="0" data-filter-unsaved-count
          @mouseenter="openChg" @mouseleave="closeChgSoon" @focus="openChg" @blur="closeChgSoon">{{ countOf(store.unsavedSteps.value.length, 'change') }}</span>
        <Teleport to="body">
          <div v-if="chgOpen && unsaved" :class="$style.chgList" :style="chgPos" data-filter-unsaved-list data-no-item-tip="the names of your changes, not items" @mouseenter="keepChg" @mouseleave="closeChgSoon">
            <b>Since your last save</b>
            <button v-for="x in store.unsavedSteps.value.slice(0, 12)" :key="x.ts" type="button" :class="$style.chgLine" title="Open History" @click="tab = 'changes'; chgOpen = false">{{ x.label }}</button>
            <span v-if="store.unsavedSteps.value.length > 12" class="w-faint">…{{ store.unsavedSteps.value.length - 12 }} more in History</span>
          </div>
        </Teleport>
        <span class="text-xs grow w-trunc" data-filter-foot :style="store.error.value ? 'color: var(--w-down)' : ''" :class="store.error.value ? '' : 'w-dim'">
          <template v-if="store.error.value">{{ store.error.value }}</template>
          <template v-else-if="noAppDone"><span data-filter-noapp-saved>Saved <span class="w-num">{{ noAppDone.name }}</span>{{ noAppDone.level != null ? `, ${LEVEL_NAMES[noAppDone.level]}` : '' }}{{ noAppDone.leagueStart ? ' · League start: not included' : '' }}</span></template>
          <template v-else>
            <span class="w-num" title="The file Save writes">{{ outName }}</span>
            <span v-if="config.sourceOnline" style="color: var(--w-warn);" title="Online filters can't be edited, so edits go into a local copy: pick it in game. When the online filter updates, open the editor and save again."> (local copy: won't auto-update)</span>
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
import { WPanel, WButton, WSelect, WTabs, WToggle, WEmpty, WKbd, WBanner, WInfo, agoPhrase, openMenu, toast } from '../ui'
import WBackLink from '../ui/WBackLink.vue'
import ProfileSwitcher from './ProfileSwitcher.vue'
import { useWindowKeys } from '../ui/window-keys'
import ItemSearchField from './ItemSearchField.vue'
import type { SearchItem } from './item-search'
import type { FilterRarity, ItemFacts } from './item-facts'
import PreviewTab from './PreviewTab.vue'
import EquipmentTab from './EquipmentTab.vue'
import PresetsTab from './PresetsTab.vue'
import GearTab from './GearTab.vue'
import PricesTab from './PricesTab.vue'
import PriceReviewTab from './PriceReviewTab.vue'
import LookPage from './LookPage.vue'
import { CURRENCY_TYPE } from './currency-settings'
import { TURN_OFF_IDS } from './notices'
import RulesLoading from './RulesLoading.vue'
import { useRuleSelect } from './rule-select'
// The Loot tab loads when opened: the price check's score card shares this
// chunk, and the Loot tab's pages and grounds would ride along into memory.
const LootTab = defineAsyncComponent(() => import('./LootTab.vue'))
// The Rules tab is for a filter file that isn't ours, and most people run
// ours. Its chunk is asked for as soon as such a file is open, and the
// loading look the filter itself has stands in if the tab gets there first.
const loadRulesTab = () => import('./RulesTab.vue')
const RulesTab = defineAsyncComponent({ loader: loadRulesTab, loadingComponent: RulesLoading, delay: 0 })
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
import { GEAR_TYPE } from './gear'
import { LOOK_RULE_TYPE } from './look'
import { RULE_TYPE } from './rules'
import { LEVEL_NAMES } from './strictness'
import { choiceLabel, copyChoices } from './noapp'
import HistoryList from './HistoryList.vue'
import { describeProblem } from './validate'
import type { LootFilterStore } from './store'
import { countOf } from './store'
import { levelsOn, outputName } from './widget'
import type { LootFilterWidget } from './widget'
import { RELOAD_STEPS } from './new-file'
import { OWN_RULE_TYPE, describeEdit, rehome, rehomeOptions } from './edits'
import { livePriceMoves } from './economy'
import type { RehomeOption } from './edits'
import type { FilterEdit } from './edits'
import { ruleLabel } from './parse'
import type { FilterBlock } from './parse'
import { navStamp } from './nav'
import { groupName } from './groups'
import { hostRequest } from '../shared/host'
import { flashLevellingSpot } from './levelling-spot'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  // Group/tier to show first (from the sample card).
  focus?: { type: string, tier: string, itemClass?: string } | null
  // A tab to show (from the dock card). A new object each time.
  openTab?: { tab: 'prices' | 'currency' | 'changes' | 'gear' | 'weights' | 'preview' } | null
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
// never reached it (Guy 2026-11-28: Go to rule opened Currency, not Gems).
let focusTab: string | null = null
// Loot, Gear, Style, Preview and History (Guy's layout A, 2026-11-28). With
// our own filter "rules" has no tab: it is the file's own rule list, where a
// jump lands only when no page owns the rule. A filter file that isn't ours
// also gets Rules, Drop tiers, Presets and Prices, which edit that file.
const tab = ref<'rules' | 'preview' | 'legend' | 'currency' | 'weights' | 'style' | 'presets' | 'gear' | 'prices' | 'changes'>(props.config.ownBase === true ? 'currency' : 'rules')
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
// The Loot tab's pages filter their rows by this one field (Guy's pick A,
// WOKEPOET-1093): no second search box on the page.
provide('lootSearch', search)
// The Rules tab's pick (rule-select.ts), kept here so a jump lands on it
// whether or not the tab is there yet.
const sel = useRuleSelect(() => props.store.doc.value)
const { selType, selTier, selectGroup } = sel
// The search box shows items as they drop where you are now.
const searchAreaLevel = computed(() => props.store.areaLevel.value ?? props.config.fallbackAreaLevel)
// Items searched on the Preview tab lie on its ground, newest first, a few at most.
const previewPicks = shallowRef<Array<{ key: string, item: SearchItem, rarity: FilterRarity, facts?: ItemFacts }>>([])
function dropPick (p: { item: SearchItem, rarity: FilterRarity, facts?: ItemFacts }) {
  // A pasted copy is its own drop, apart from the plain base.
  const key = p.facts ? `pasted|${Date.now()}` : `${p.item.kind}|${p.item.name}|${p.item.gear ? p.rarity : ''}`
  previewPicks.value = [{ key, ...p }, ...previewPicks.value.filter(x => x.key !== key)].slice(0, 6)
}
const outName = computed(() => props.config.sourceName || levelsOn(props.config) ? outputName(props.config) : '—')

// The dock icon's notices (prices, safety net): on or off as a set.
const dockNotice = computed(() => !TURN_OFF_IDS.every(id => props.config.noticesOff.includes(id)))
function setDockNotice (on: boolean) {
  props.config.noticesOff = on
    ? props.config.noticesOff.filter(id => !TURN_OFF_IDS.includes(id))
    : [...new Set([...props.config.noticesOff, ...TURN_OFF_IDS])]
}

// Stored moves only count while re-tiering is on: otherwise they aren't applied.
const activePriceMoves = computed(() => props.config.priceTiers.on ? livePriceMoves(props.config.priceTiers.moves).length : 0)

const ours = computed(() => props.config.ownBase === true)
const tabOptions = computed(() => [
  { value: 'currency', label: 'Loot', title: 'Everything that drops, by what it is worth, with your own rules first' },
  { value: 'weights', label: 'Gear', title: isPoe2Loot() ? 'Rare gear, charms and flasks by a score you tune, and base ranks' : 'Rare gear, flasks and tinctures by a score you tune, base ranks and special gear' },
  { value: 'style', label: 'Style', title: 'The look and sound of the whole filter' },
  ...(ours.value
    ? [{ value: 'prices', label: 'Price updates', count: props.store.reviewCount.value || undefined, title: 'How your filter follows poe.ninja prices: by itself or asking you first, and what moved each day' }]
    : [
        { value: 'rules', label: 'Rules', title: 'This filter file\'s own rules' },
        { value: 'gear', label: 'Drop tiers', count: props.config.presets.gear.on ? '✓' : undefined, title: 'Which magic and rare gear shows, by rank, rarity and drop tier' },
        { value: 'presets', label: 'Presets', count: Object.entries(props.config.presets).filter(([k, x]) => k !== 'look' && k !== 'gear' && k !== 'weights' && k !== 'currency' && k !== 'clusterPrices' && x.on).length || undefined },
        { value: 'prices', label: 'Prices', count: props.store.plan.value?.moves.length || undefined }
      ]),
  { value: 'preview', label: 'Preview' },
  // The Loot and Gear looks, on any filter (their rules go above the file's).
  { value: 'legend', label: 'Legend', title: 'Every class from Small to Tink, with its map icon' },
  // Price moves are changes to your filter too.
  { value: 'changes', label: 'History', count: props.config.edits.length + activePriceMoves.value || undefined }
])
watch(() => !ours.value && !!props.config.sourceName, file => { if (file) loadRulesTab().catch(() => {}) }, { immediate: true })
// Back to Loot when the profile switches to our own filter on a file's tab.
watch(ours, o => { if (o && (tab.value === 'rules' || tab.value === 'presets' || tab.value === 'gear')) tab.value = 'currency' })

// Online filters are keyed "online:<id>" in the picker,
// our own filter "own".
const sourceKey = computed(() => props.config.ownBase ? 'own' : props.config.sourceOnline ? `online:${props.config.sourceName}` : props.config.sourceName)

interface BannerAction { label: string, run: () => void, primary?: boolean }
const banner = computed<{ text: string, tone: 'warn' | 'info', actions: BannerAction[] } | null>(() => bannerOf())
function bannerOf (): { text: string, tone: 'warn' | 'info', actions: BannerAction[] } | null {
  const s = props.store
  const failed = s.failed.value.length
  const review = { label: 'Review changes', run: () => { tab.value = 'changes' } }
  if (s.updatedSinceSave.value) {
    const total = s.statuses.value.length
    return { tone: 'warn', actions: [review], text: `NeverSink ${s.baseVersion.value} found (you last saved against ${props.config.lastVersion}). ${total - failed} of ${total} changes reapplied${failed ? `, ${failed} need a new home under Changes` : ''}. Save to update the game's copy.` }
  }
  if (failed) return { tone: 'warn', actions: [review], text: `${failed} change${failed > 1 ? 's need' : ' needs'} a new home in this filter version. See Changes.` }
  if (s.problems.value.length) return { tone: 'warn', actions: [review], text: 'The game would reject this filter as it is. See Changes for the rule to fix.' }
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

function homes (edit: FilterEdit): RehomeOption[] {
  return props.store.doc.value ? rehomeOptions(props.store.doc.value, edit).slice(0, 40) : []
}

// Where a jump came from, for Back and the mouse's back button.
interface Place { tab: typeof tab.value, type: string | null, tier: string | null, search: string, stamp: number }
const trail = ref<Place[]>([])

function rememberPlace () {
  trail.value = [...trail.value.slice(-19), { tab: tab.value, type: selType.value, tier: selTier.value, search: search.value, stamp: navStamp() }]
}

// The back link names where it goes: the rule type, else the tab.
const backTo = computed(() => {
  const place = trail.value[trail.value.length - 1]
  if (!place) return 'Back'
  if (place.tab === 'rules' && place.type) return groupName(place.type)
  return tabOptions.value.find(o => o.value === place.tab)?.label || 'Back'
})
function goBack () {
  const place = trail.value[trail.value.length - 1]
  if (!place) return
  trail.value = trail.value.slice(0, -1)
  tab.value = place.tab
  sel.pick(place.type, place.tier)
  search.value = place.search
}

// The mouse's back button undoes the newest of a jump or a folder step in the
// rule list; forward redoes folder steps.
const rulesTab = ref<{ lastStep: () => number, back: () => void, forward: () => void } | null>(null)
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
    const onRules = tab.value === 'rules' && rulesTab.value
    if (jump && (!onRules || jump.stamp > rulesTab.value!.lastStep())) goBack()
    else if (onRules) rulesTab.value!.back()
  },
  forward () {
    if (tab.value === 'rules') rulesTab.value?.forward()
  }
}, { shown: () => props.config.wmWants === 'show', undoAnywhere: true })

// The footer's "N changes": hover lists them (Guy 2026-11-29), above the
// footer, outside the panel so nothing clips it.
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

// Discard (Guy's F1, 2026-11-29): back to the last save at once, with Undo.
function discard () {
  const n = props.store.unsavedSteps.value.length
  const undo = props.store.discardUnsaved()
  if (undo) toast(`Discarded ${n ? countOf(n, 'change') : 'your changes'}, back to your last save`, { anchor: panel.value?.el, undo })
}

// A jump to a rule can carry the item and the block that caught it, so a Loot
// step rule (one rule for many sections) opens the item's own row.
interface RuleJump { type: string, tier: string | null, base?: string, facts?: ItemFacts | null, block?: FilterBlock | null, levelling?: boolean, itemClass?: string }

function openRule (rule: RuleJump) {
  if (ours.value) { openOwn(rule, true).catch(() => {}); return }
  if (rule.tier) jumpTo(rule.type, rule.tier, rule.base)
  else { rememberPlace(); search.value = ''; tab.value = 'rules'; selectGroup(rule.type) }
}

function jumpTo (type: string, t: string, base?: string) {
  if (ours.value) { openRule({ type, tier: t, base }); return }
  rememberPlace()
  goTo(type, t, base)
}

function goTo (type: string, t: string, base?: string) {
  search.value = ''
  tab.value = 'rules'
  sel.goToTier(type, t, base)
}

watch(() => props.focus, (f) => {
  if (!f) return
  // The Drop tiers table's own rules live on that tab, while it has one.
  if (f.type === GEAR_TYPE && !ours.value) { tab.value = 'gear'; return }
  if (openOnTab(f)) return
  // Our own filter has no Rules page: Alt+F's other rules land where they live.
  if (ours.value) { openOwn({ type: f.type, tier: f.tier, itemClass: f.itemClass }).catch(() => {}); return }
  goTo(f.type, f.tier)
}, { immediate: true })

// A Loot, Gear or Drop tiers rule opens on its tab. The rule's tier says which
// page (Alt+F's "Open on the Loot tab"); once, so opening the tab later starts
// where it always does. The old Drop tiers table's rules open on Rare gear;
// special gear's rows are on the Gear tab (Guy's pick B).
function openOnTab (f: { type: string, tier: string | null }): boolean {
  if (f.type !== GEAR_TYPE && f.type !== WEIGHT_TYPE && f.type !== CURRENCY_TYPE) return false
  const at = f.type === GEAR_TYPE ? 'rares' : f.tier || null
  const to = f.type === CURRENCY_TYPE && !/^cat:sg[a-z]+:/.test(f.tier ?? '') ? 'currency' : 'weights'
  // The same row again (the search box on the Loot tab): clear it first, so
  // the tab sees a change and scrolls there once more.
  if (tab.value === to && tabFocus.value === at && at) { tabFocus.value = null; nextTick(() => { tabFocus.value = at }).catch(() => {}) } else tabFocus.value = at
  tab.value = to
  focusTab = to
  return true
}

// Where a rule opens on our own filter (Guy's pick A, WOKEPOET-763). It has no
// Rules page (that's the filter-file editor), so every jump lands on the tab
// that owns the item: a Loot step rule on the item's own row, as Alt+F's Go to
// rule does, levelling on Loot › Levelling, your rules on Your rules, the
// look on Style. A rule with no page of its own says so and stays put.
// A newer jump wins over one still loading the Loot row lookup.
let jumpSeq = 0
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
  if (toLevelling) { type = CURRENCY_TYPE; tier = 'levelling' } else if (type === CURRENCY_TYPE && /^s[0-5]$/.test(tier ?? '') && r.facts && block) {
    const { lootPlaceOf } = await import('./loot-place')
    if (seq !== jumpSeq) return
    const p = lootPlaceOf(props.store, r.facts, block)
    if (p) tier = `cat:${p.cat}:${p.name}`
  }
  if (type === RULE_TYPE) { type = CURRENCY_TYPE; tier = 'own' }
  const lands = type === LOOK_RULE_TYPE || type === GEAR_TYPE || type === WEIGHT_TYPE || type === CURRENCY_TYPE
  // Back and a cleared search only when it goes somewhere.
  // A jump from the Loot tab to another Loot page: the Loot tab keeps that
  // step itself, so mouse back has no dead press (reviewer 2026-11-30).
  if (lands) { if (remember && !(type === CURRENCY_TYPE && tab.value === 'currency')) rememberPlace(); search.value = '' }
  if (type === LOOK_RULE_TYPE) { tab.value = 'style'; return }
  if (openOnTab({ type, tier })) {
    // The page opens at its top; the reason a levelling gear rule hides an
    // item is its class's tile in Your build (Guy 13 Dec: "generic filter window").
    const cls = r.itemClass ?? r.facts?.itemClass
    if (r.type === 'woke->levelling' && cls) flashLevellingSpot(cls)
    return
  }
  toast(`${ruleLabel(r.type, r.tier)} has no page of its own`, { anchor: panel.value?.el })
}

watch(tab, t => { if (focusTab && t !== focusTab) { focusTab = null; tabFocus.value = null } })

watch(() => props.openTab, (t) => {
  if (!t) return
  if (t.tab === 'weights' || (t.tab === 'gear' && ours.value)) {
    // Rare gear (What's new "Show me"), whichever Gear section was open; with
    // our own filter there's no Drop tiers table, so its spots land here too.
    tabFocus.value = 'rares'; tab.value = 'weights'; nextTick(() => { tabFocus.value = null }).catch(() => {})
    emit('tab-opened')
    return
  }
  // On our own filter the Prices tab (Review price moves) is there in every
  // mode: what opens it chose it (each notice picks its tab, notices.ts).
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
const tourOn = computed(() => tourWanted.value && overlayOpen.value && ours.value && !!props.store.doc.value && props.config.wmWants === 'show' && !helpOpen.value &&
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

function restoreSave (ts: number) {
  const undo = props.store.restore(ts)
  toast('Changes are back the way they were at that save', { anchor: panel.value?.el, undo })
}

function iconFor (kind: FilterEdit['kind']): string {
  switch (kind) {
    case 'move': return 'fas fa-exchange-alt'
    case 'style': return 'fas fa-palette'
    case 'visibility': return 'fas fa-eye'
    case 'group': return 'fas fa-eye-slash'
    case 'item': return 'fas fa-star'
    case 'stack': return 'fas fa-layer-group'
    case 'number': return 'fas fa-sort-numeric-up'
  }
}

async function pickSource (key: string) {
  if (!key || key === sourceKey.value) return
  if (key === 'own') {
    props.config.ownBase = true
    tab.value = 'currency'
    return
  }
  props.config.ownBase = false
  const online = key.startsWith('online:')
  const name = online ? key.slice('online:'.length) : key
  props.config.sourceName = name
  props.config.sourceOnline = online
  props.config.sourceTitle = online ? (props.store.files.value.find(f => f.online && f.name === name)?.title ?? name) : ''
  await props.store.load()
}

async function refresh () {
  await props.store.listFiles()
  await props.store.load()
}

function openFolder () {
  hostRequest('filter-folder', { dir: props.config.folder }).catch(() => {})
}

// The no-app copy (noapp.ts): the footer says what it wrote, with Use it now,
// for a little while.
// The "i" beside No-app copy (Guy 2026-12-01: "what does it actually mean").
const NO_APP_HELP = `A frozen copy of your filter for when woke isn't running. Woke never rewrites it, and your woke filter stays as it is.
- Keeps your changes, build rules and the safety net at today's prices.
- Pick its Strictness as you save it: yours, or looser for weeks off as prices drift. League start's looser rules aren't in it.
- Leaves out price moves that hid or lowered an item: those go stale first.
- Pick it in the game's item filter list. Back in woke, the loot filter icon offers Switch back.`
const noAppDone = shallowRef<{ name: string, level: number | null, created: boolean, leagueStart: boolean } | null>(null)
let noAppTimer: ReturnType<typeof setTimeout> | undefined
// Our own filter: pick the copy's Strictness first (Guy's pick C).
function pickNoApp (e: MouseEvent) {
  if (!props.config.ownBase) { exportNoApp().catch(() => {}); return }
  const from = props.config.neversink.level
  openMenu(e, copyChoices(from).map(c => ({ label: choiceLabel(c, LEVEL_NAMES[c.level]), icon: 'fas fa-file-export', action: () => { exportNoApp(c.level).catch(() => {}) } })))
}
async function exportNoApp (level?: number) {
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
.chgLine { text-align: left; background: none; border: 0; padding: 2px 4px; color: var(--w-fg); border-radius: 3px; cursor: pointer; font: inherit; }
.chgLine:hover { background: var(--w-panel-2); }
.lastStep { display: inline-block; max-width: 9rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; vertical-align: bottom; opacity: 0.75; text-transform: none; letter-spacing: 0; margin-left: 4px; }
.discard { color: var(--w-down, #e8957f); }
.keys { font-family: var(--w-mono); font-size: 0.85em; opacity: 0.75; margin-left: 6px; }
.changed { color: var(--w-warn); white-space: nowrap; }
.changes {
  max-height: min(36rem, calc(70vh / var(--w-ui-scale, 1)));
  /* Fills the window once it's resized (WPanel's data-w-sized). */
  flex: 1 1 auto;
  min-height: 0;
  padding: 6px 0;
}
:global([data-w-sized]) .changes { max-height: none; }
.buildBody {
  padding-top: 4px;
}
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
.select {
  background: var(--w-panel-2);
  color: var(--w-fg);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  padding: 2px 4px;
}
.legendTab { flex: 1; min-height: 0; overflow: auto; padding: 8px var(--w-pad); }
</style>
