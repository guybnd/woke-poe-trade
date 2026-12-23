<template>
  <WPanel :title="entry.name" size-key="detail" width="30rem" max-height="70vh">
    <!-- Not the build in use: a small "preview" by the name, and Use build glows (Guy's round 2 pick). -->
    <template #title>{{ entry.name }}<span v-if="!isActive" :class="$style.preview" data-build-preview :title="useHint">preview</span></template>
    <template v-if="readError" #banner>
      <!-- The read failed: the detail stays at its size, with a way back. -->
      <WBanner data-build-read-error>
        Couldn't read this build <span class="w-dim text-xs" :class="$style.errWords">{{ readError }}</span>
        <template #actions>
          <WButton size="sm" @click="emit('retry')">Try again</WButton>
          <WButton size="sm" variant="ghost" icon="fas fa-external-link-alt" @click="run(pobApi.open(config, entry.relPath))">Open in PoB</WButton>
        </template>
      </WBanner>
    </template>
    <template #actions>
      <button @click="emit('close')" class="w-icon-btn" title="Close"><i class="fas fa-times" /></button>
    </template>
    <template #toolbar>
      <WButton size="sm" :variant="isActive ? 'default' : 'primary'" :icon="isActive ? 'fas fa-check-circle' : undefined" :disabled="isActive"
        :class="{ [$style.glow]: !isActive }" :title="useHint" data-build-use @click="setActive">{{ isActive ? 'In use' : 'Use build' }}</WButton>
      <WButton size="sm" icon="fas fa-external-link-alt" @click="run(pobApi.open(config, entry.relPath))">Open in PoB</WButton>
      <WButton v-if="trees.length" size="sm" icon="fas fa-project-diagram" aria-label="Passive tree" title="This loadout's passive tree" @click="emit('tree', loadout?.tree?.title ?? trees[0].title)" />
      <WButton size="sm" variant="ghost" icon="fas fa-ellipsis-h" title="More" @click="moreMenu" />
    </template>
    <template #tabs>
      <WTabs v-model="tab" :options="tabOptions" />
    </template>
    <template v-if="error || followers.length" #meta>
      <span v-if="error" class="w-down">{{ error }}</span>
      <span v-else class="w-dim">Active while {{ followers.join(', ') }} {{ followers.length > 1 ? 'level' : 'levels' }} up</span>
    </template>

    <div :class="$style.body">
      <!-- Loading: grey bars where the numbers, the loadout and the gem links land, so nothing jumps. -->
      <div v-if="!details && !readError" :class="$style.placeholder" aria-busy="true" aria-label="Loading" data-build-loading>
        <div :class="$style.stats"><span v-for="i in 5" :key="i" :class="$style.phStat"><span :class="$style.bar" /><span :class="[$style.bar, $style.barSm]" /></span></div>
        <div :class="$style.phChips"><span v-for="i in 3" :key="i" :class="[$style.bar, $style.phChip]" /></div>
        <WSkeleton :rows="6" :value="false" />
      </div>
      <div v-if="oldTree" class="text-xs" style="color: var(--w-warn);">{{ oldTree }}</div>

      <div v-if="statCells.length" :class="$style.stats" :title="details?.statsSet ? `Saved in PoB for ${details.statsSet}` : 'Saved in PoB'">
        <div v-for="c in statCells" :key="c.label" :class="$style.stat" :data-stat="c.label">
          <span v-if="c.res" class="w-num">
            <template v-for="(r, i) in c.res" :key="r.ele"><template v-if="i"><span class="w-faint"> / </span></template><span class="w-ele" :data-ele="r.ele"
              :class="{ [$style.short]: r.value < RES_CAP }" :title="r.value < RES_CAP ? `${r.name} ${r.value}%: under ${RES_CAP}%` : `${r.name} ${r.value}%`">{{ r.value }}</span></template>
          </span>
          <span v-else class="w-num" :class="{ 'w-ele': c.ele }" :data-ele="c.ele">{{ c.value }}</span>
          <span :class="$style.statLabel">{{ c.label }}</span>
        </div>
        <div v-if="statsElsewhere" :class="$style.statsFor" class="w-faint text-xs">Saved for {{ details?.statsSet }}</div>
      </div>

      <!-- The loadout: one segmented strip per kind, the set in use lit. The mark at its start says how it was
           chosen: an arrow while it follows your level, a pin once picked by hand (click the pin to follow again). -->
      <template v-if="details && (tab === 'leveling' || tab === 'gear')">
        <div v-for="row in setChips" :key="row.label" :class="$style.stripRow" data-loadout-strip>
          <span v-if="row.label" :class="$style.stripLabel">{{ row.label }}</span>
          <div :class="$style.strip" role="group" :aria-label="row.label || 'Loadout'">
            <button v-if="row.mode === 'pin'" type="button" :class="[$style.mode, $style.pinned]" :title="row.modeHint" data-loadout-mode="pin" @click="row.unpick()">
              <i class="fas fa-thumbtack" />
            </button>
            <span v-else-if="row.mode === 'level'" :class="$style.mode" :title="row.modeHint" data-loadout-mode="level"><i class="fas fa-level-up-alt" /></span>
            <button v-for="(c, i) in row.chips" :key="i" type="button" :class="[$style.seg, { [$style.segOn]: c.active }]" :aria-pressed="c.active" :title="c.hint"
              @click="c.choose()">{{ c.title }}</button>
          </div>
          <button v-if="canUnlink && row.first" type="button" class="w-icon-btn" :class="{ 'w-icon-btn--on': linked }" data-loadout-link
            :title="linked ? 'Gems and gear move together. Click to pick them apart' : 'Gems and gear are picked apart. Click to move them together'"
            :aria-pressed="linked" @click="toggleLinked"><i class="fas" :class="linked ? 'fa-link' : 'fa-unlink'" /></button>
        </div>
      </template>

      <!-- Leveling -->
      <template v-if="details && tab === 'leveling'">
        <div class="w-dim">
          <template v-if="level != null">Level {{ level }}<template v-if="act != null && act <= 10"> · Act {{ act }}</template></template>
          <template v-else>Level unknown: Campaign reads it from Client.txt.</template>
        </div>
        <NextSection v-if="nextTree || nextGems_ || gearStep" :config="config" :tree="nextTree ?? null" :diff="treeData ? nextTreeDiff : null"
          :gems="nextGems_" :gear="gearStep" :pin="() => nextPin(entry.relPath, entry.name)" @tree="emit('tree', $event)" />
        <!-- Two views of the build's gems: its skills with their supports, or the list you tick off (PoE 2 by uncut gem, PoE 1 in campaign order). -->
        <WSegmented v-if="hasGemList" :model-value="gemView" :options="gemViewOptions" @update:model-value="pickGemView" :class="$style.gemSwitch" data-goto-spot="gem-view" />
        <template v-if="gemView === 'skills' || !hasGemList">
        <div :class="$style.heading" class="flex items-center">
          <span>{{ poe2 ? 'Skills' : 'Links' }}<template v-if="shownSet && skillSets.length > 1"> · {{ shownSet.title }}</template></span>
          <WChip v-if="personalOn && character" clickable class="ml-auto normal-case tracking-normal" :active="config.characterGemMarks === true" data-gem-mine
            :aria-pressed="config.characterGemMarks === true" :title="config.characterGemMarks === true ? 'Hide the marks for your character\'s gems' : 'Show your level beside gems where yours is lower or missing'"
            @click="toggleGemMarks"><i class="fas fa-user text-xs" /> Mine</WChip>
        </div>
        <div v-for="g in shownLinks" :key="groupKey(shownSet!.groups, g)" :class="$style.linkGroup">
          <!-- PoE 2 with no item named: no row of its own, the pin sits on the skill line. -->
          <div v-if="!poe2 || g.label || g.slot" :class="$style.link">
            <!-- PoE 2 has no linked sockets: supports sit in the skill gem. -->
            <SocketDots v-if="!poe2" :colours="linkColours(g)" />
            <span v-if="linkItem(g)" :class="$style.linkItem" class="ml-auto text-xs whitespace-nowrap"
              data-item-tip @mouseenter="showTip($event, { kind: 'item', item: linkItem(g)! })" @mouseleave="hideTip">{{ g.label || slotLabel(g.slot) }}</span>
            <span v-else-if="g.label || g.slot" class="ml-auto w-faint text-xs whitespace-nowrap">{{ g.label || slotLabel(g.slot) }}</span>
            <PinButton :class="$style.rowPin" :make="() => gemsPin(entry.relPath, shownSet!.groups, g)" title="Pin this gem chain: keep it on screen while you play" />
          </div>
          <!-- The skill(s), then its supports under it, each with its icon. -->
          <div :class="$style.skills">
            <GemName v-for="(x, j) in chain(g).skills" :key="j" :name="x.name" :level="x.level" :quality="x.quality" />
            <PinButton v-if="poe2 && !g.label && !g.slot" :class="$style.rowPin" class="ml-auto" :make="() => gemsPin(entry.relPath, shownSet!.groups, g)" title="Pin this gem chain: keep it on screen while you play" />
          </div>
          <div v-if="chain(g).supports.length" :class="$style.supports">
            <GemName v-for="(x, j) in chain(g).supports" :key="j" :name="x.name" :level="x.level" :quality="x.quality" />
          </div>
        </div>
        <WEmpty v-if="!shownLinks.length" icon="fas fa-gem">No gem groups in this skill set.</WEmpty>
        </template>
        <template v-else>

        <div v-if="!poe2" :class="$style.heading" class="flex">
          <span>Gems by campaign order</span>
          <span v-if="canTick" class="ml-auto w-num normal-case tracking-normal" :class="$style.gotCount" data-gems-got title="Gems you have, of this list">{{ gotOf(gems) }}</span>
        </div>
        <template v-for="grp in gemGroups" :key="grp.key">
        <div v-if="grp.newAct" :class="$style.actRule">{{ grp.act != null ? `Act ${grp.act}` : 'Trade or drop' }}</div>
        <div v-if="grp.quest" :class="$style.quest">{{ grp.quest }}</div>
        <button v-for="g in grp.gems" :key="g.name" :class="[$style.gemRow, { [$style.later]: g.when === 'later' || got.includes(g.name) }]"
          :disabled="!canTick" :aria-pressed="canTick ? got.includes(g.name) : undefined" @click="toggleGot(g.name)">
          <span class="w-num w-faint text-xs" :class="$style.lvl">{{ g.requiredLevel }}</span>
          <span v-if="canTick" :class="[$style.tick, { [$style.ticked]: got.includes(g.name) }]" aria-hidden="true"><i v-if="got.includes(g.name)" class="fas fa-check" /></span>
          <GemName :class="$style.gemName" :name="g.name" :struck="got.includes(g.name)" :note="gemNote(g)" />
          <span v-if="g.when === 'soon' && !got.includes(g.name)" class="w-accent text-xs whitespace-nowrap">soon</span>
          <span class="ml-auto w-dim text-xs w-trunc" :class="$style.src" :title="g.source ?? 'Not sold in the campaign: buy or drop'">{{ g.npc ? `${g.reward ? 'Reward' : 'Buy'} · ${g.npc}` : '' }}</span>
        </button>
        </template>

        <!-- PoE 2: no gem vendors. Gems are cut from uncut gems, by level. -->
        <template v-if="poe2 && uncutList.length">
          <div :class="$style.heading" class="flex" data-goto-spot="uncut-gems">
            <span>Gems by uncut gem</span>
            <span v-if="canTick" class="ml-auto w-num normal-case tracking-normal" :class="$style.gotCount" data-gems-got title="Gems you have, of this list">{{ gotOf(uncutList.flatMap(x => x.rows)) }}</span>
          </div>
          <template v-for="grp in uncutList" :key="grp.key">
            <div :class="$style.actRule"><span v-if="grp.key !== 'none'" v-item-tip="{ name: grp.title }">{{ grp.title }}</span><template v-else>{{ grp.title }}</template></div>
            <button v-for="g in grp.rows" :key="g.name" :class="[$style.gemRow, { [$style.later]: got.includes(g.name) }]"
              :disabled="!canTick" :aria-pressed="canTick ? got.includes(g.name) : undefined" @click="toggleGot(g.name)">
              <span class="w-num w-faint text-xs" :class="$style.lvl" :title="g.level != null ? `An ${grp.title} of level ${g.level} or higher cuts it` : undefined">{{ g.level ?? '' }}</span>
              <span v-if="canTick" :class="[$style.tick, { [$style.ticked]: got.includes(g.name) }]" aria-hidden="true"><i v-if="got.includes(g.name)" class="fas fa-check" /></span>
              <GemName :class="$style.gemName" :name="g.name" :struck="got.includes(g.name)" :note="canTick ? `Click to mark as ${got.includes(g.name) ? 'not got yet' : 'got'}` : undefined" />
              <span v-if="g.note" class="ml-auto w-dim text-xs w-trunc" :class="$style.src">{{ g.note }}</span>
            </button>
          </template>
        </template>
        </template>
      </template>

      <!-- Gear -->
      <template v-else-if="details && tab === 'gear'">
        <WEmpty v-if="!hasGear" icon="fas fa-tshirt">No items or gems in this set. Add them in PoB to see what to look for.</WEmpty>

        <template v-if="layout.main">
          <div :class="[$style.rowWrap, $style.main]">
            <PinButton :class="$style.cornerPin" :make="() => slotPin(entry.relPath, layout.main!.slot)" title="Pin this item: keep it on screen while you shop" />
            <GearRowHead :row="layout.main" main />
            <div :class="$style.chains">
              <GemChain v-for="(g, i) in layout.main.groups" :key="i" :group="g" />
            </div>
          </div>
        </template>

        <template v-if="layout.loose.length">
          <div :class="$style.heading">{{ poe2 ? 'Skills' : "Gems PoB doesn't tie to an item" }}</div>
          <div v-for="(g, i) in layout.loose" :key="i" :class="$style.loose">
            <PinButton :class="$style.cornerPin" :make="() => gemsPin(entry.relPath, shownSet!.groups, g)" title="Pin this gem chain: keep it on screen while you play" />
            <div v-if="g === mainLink" class="w-accent text-xs">Main skill</div>
            <GemChain :group="g" />
          </div>
        </template>

        <template v-if="layout.linked.length">
          <div :class="$style.heading">{{ layout.main || layout.loose.length ? 'Other links' : 'Gear' }}<template v-if="shownItemSet && itemSets.length > 1"> · {{ shownItemSet.title }}</template></div>
          <div v-for="r in layout.linked" :key="r.slot" :class="$style.rowWrap">
            <PinButton :class="$style.cornerPin" :make="() => slotPin(entry.relPath, r.slot)" title="Pin this item: keep it on screen while you shop" />
            <GearRowHead :row="r" />
            <div v-if="r.groups.length" :class="$style.chains">
              <GemChain v-for="(g, i) in r.groups" :key="i" :group="g" />
            </div>
          </div>
        </template>

        <template v-if="layout.plain.length">
          <div :class="$style.heading">{{ poe2 ? 'Gear' : 'Other gear' }}</div>
          <div :class="$style.plain">
            <div v-for="r in layout.plain" :key="r.slot" :class="$style.plainRow">
              <GearRowHead :row="r" small />
              <PinButton :class="$style.cornerPin" :make="() => slotPin(entry.relPath, r.slot)" title="Pin this item: keep it on screen while you shop" />
            </div>
          </div>
        </template>

        <BuildCosts :details="details" />

        <template v-if="trees.length > 1">
          <div :class="$style.heading">Passive trees</div>
          <a v-for="t in trees" :key="t.title + t.url" :href="safeUrl(t.url)" target="_blank"
            class="block w-trunc py-0.5 hover:underline" :class="t === loadout?.tree ? '' : 'w-dim'">
            <i class="fas fa-external-link-alt text-xs w-faint" /> {{ t.title }}<span v-if="t === loadout?.tree" class="w-accent"> · now</span>
          </a>
        </template>
      </template>

      <!-- Filter -->
      <template v-else-if="details && tab === 'filter'">
        <WEmpty v-if="!filterWidget || (poe2 && !poe2Rules)" icon="fas fa-filter">Add the Loot filter editor to put rules for this build into your NeverSink filter.</WEmpty>
        <template v-else>
          <div :class="$style.heading" class="flex items-center gap-1" data-build-filter-head>
            <span>Loot filter rules</span>
            <span v-if="!isActive" class="normal-case tracking-normal w-dim" data-build-filter-from :title="useHint">· from {{ activeName || 'no build' }}</span>
            <WInfo text="Rules from the build in use go at the top of your saved filter copy. Save in the loot filter editor to write them." />
            <WKbd v-if="filterWidget.editorHotkey" class="ml-auto" :keys="filterWidget.editorHotkey" title="Opens the loot filter editor, where Save writes them" />
          </div>
          <div v-if="isActive && skillSets.length > 1" class="w-dim pb-1">Uses {{ shownSet?.title }}<template v-if="shownItemSet && shownItemSet.title !== shownSet?.title"> and {{ shownItemSet.title }}</template>.</div>
          <template v-if="poe2Rules">
            <div v-for="r in BUILD2_ROWS" :key="r.key" :class="$style.ruleRow" :data-build2-rule="r.key">
              <span>{{ r.label }}</span>
              <WToggle :model-value="poe2Rules[r.key]" :aria-label="r.label" @update:model-value="poe2Rules[r.key] = $event" />
            </div>
          </template>
          <div v-for="r in FILTER_ROWS" v-else :key="r.key" :class="$style.ruleRow" :data-build-rule="r.key">
            <span>{{ r.label }}</span>
            <WToggle :model-value="filterWidget.buildRules[r.key]" :aria-label="r.label" @update:model-value="filterWidget.buildRules[r.key] = $event" />
          </div>
        </template>
      </template>

      <!-- Trades -->
      <BuildTrades v-else-if="details && tab === 'trades'" :config="config" :entry="entry" />

      <!-- Your character against this build -->
      <CharacterTabPoe2 v-else-if="poe2 && details && tab === 'character'" :config="config" :details="details" :pick="pick" :rel-path="entry.relPath" @tree="emit('tree-character', $event)" />
      <CharacterTab v-else-if="details && tab === 'character'" :config="config" :details="details" :pick="pick" @tree="emit('tree-character', $event)" />

      <!-- Notes -->
      <template v-else-if="details">
        <div :class="$style.heading" class="flex items-center gap-1"><span>Your notes</span><WInfo text="Kept by this app, not in the build file: PoB rewrites the whole file when it saves." /></div>
        <textarea :value="myNotes" :class="['w-field', $style.myNotes]" spellcheck="false" rows="4"
          placeholder="What to buy next, what to swap at which act…" @input="editNotes" @blur="saveNotes" />
        <div :class="$style.heading">Regex</div>
        <RegexFolderList :folder="buildRegexFolder(entry.relPath)" />
        <div v-if="details.notes" :class="$style.heading">From the build</div>
        <div v-if="details.notes" class="whitespace-pre-wrap w-dim"><span v-for="(r, i) in noteRuns(details.notesRaw || details.notes)" :key="i" :style="r.colour ? { color: r.colour } : undefined">{{ r.text }}</span></div>
        <div v-else class="w-faint text-xs pt-2">No notes in the build file.</div>
      </template>
    </div>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, inject, onBeforeUnmount, provide, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { WPanel, WButton, WEmpty, WTabs, WChip, WKbd, WSegmented, WBanner, WInfo, WSkeleton, WToggle, openMenu } from '../ui'
import { openMegalo } from '../megalo/open'
import { openForbidden } from '../forbidden/open'
import { buildRegexFolder } from '../regex-library/folder-names'
// Loads with the Notes tab.
const RegexFolderList = defineAsyncComponent(() => import('../regex-library/RegexFolderList.vue'))
import { AppConfig, saveConfig } from '@/web/Config'
import { CAMPAIGN_TYPE } from '../campaign/widget'
import type { CampaignWidget } from '../campaign/widget'
import { LOOT_FILTER_TYPE } from '../loot-filter/widget'
import { activeGame } from '../game'
import { isHiddenByGame } from '../modules'
import type { LootFilterWidget } from '../loot-filter/widget'
import type { BuildRuleSwitches } from '../loot-filter/build-rules'
import type { Poe2LootState } from '../loot-filter/poe2/edits'
import type { Build2Key } from '../loot-filter/poe2/build-rules2'
import BuildCosts from './BuildCosts.vue'
import BuildTrades from './BuildTrades.vue'
import CharacterTab from './CharacterTab.vue'
// PoE 2's reads your character from its PoB import: its own chunk.
const CharacterTabPoe2 = defineAsyncComponent(() => import('./poe2/CharacterTabPoe2.vue'))
import { CHARACTER_GEMS_ON, character } from './character'
import { personalOn } from '../personal'
import GearRowHead from './GearRowHead.vue'
import GemChain from './GemChain.vue'
import GemName from './GemName.vue'
import NextSection from './NextSection.vue'
import SocketDots from './SocketDots.vue'
import PinButton from '../pins/PinButton.vue'
import { gemsPin, groupKey, nextPin, slotPin } from './build-pins'
import { GEM_CLASS, gemWhere, nextGems, poe2Gems, uncutGroups, usePoe2Gems } from './gems'
import type { NextGem } from './gems'
import {
  RES_CAP, statCellsOf, allLinkGroups, gearLayout, itemSetsOf, linkColours, loadoutOf, mainGroupOf, noteRuns, skillChain,
  gearChange, gemChange, nextSet, realSets, relevantGems, skillSetsOf, slotLabel, treeStep
} from './build-model'
import { hideTip, showTip } from '../ui/tooltip/tooltip'
import { vItemTip } from '../ui/tooltip/item-tip'
import { loadPassiveTree, treeDiff } from './passive-tree'
import { passiveIds } from './passive-ids'
import type { TreeNode } from './passive-tree'
import { pobApi } from './widget'
import type { LoadoutPick, PobBuildEntry, PobBuildsWidget, PobDetails, PobItem, PobSkillGroup } from './widget'
import { useActiveBuild } from './active'

const props = defineProps<{
  config: PobBuildsWidget
  entry: PobBuildEntry
  details: PobDetails | null
  // The build file couldn't be read: the detail shows it with Try again.
  readError?: string
}>()
const emit = defineEmits<{ (e: 'close' | 'retry'): void, (e: 'tree' | 'compare' | 'tree-character', value: string): void }>()

const build = useActiveBuild()
const level = build.level
const act = build.act
const charName = build.charName
const error = shallowRef('')

// In PoE 2: the loot filter takes fewer build rules, and your character is its PoB import.
const poe2 = activeGame.value === 'poe2'
const tab = shallowRef<'leveling' | 'gear' | 'filter' | 'notes' | 'trades' | 'character'>('leveling')
// Signed out of the stash reader: the tab goes with it.
watch(personalOn, (on) => { if (!on && !poe2 && tab.value === 'character') tab.value = 'leveling' })
// The hovered row leaves with the tab, so no mouseleave comes.
watch(tab, hideTip)
// What's new Show me for the uncut gem list: it sits on Leveling.
defineExpose({ showLeveling: (list = true) => { tab.value = 'leveling'; if (list) gemView.value = 'gems' } })
onBeforeUnmount(hideTip)
const tabOptions = computed(() => [
  { value: 'leveling', label: 'Leveling' },
  { value: 'gear', label: 'Gear' },
  ...(isHiddenByGame(LOOT_FILTER_TYPE) ? [] : [{ value: 'filter', label: 'Filter' }]),
  { value: 'notes', label: 'Notes' },
  ...(isHiddenByGame('woke-trade-searches') ? [] : [{ value: 'trades', label: 'Trades' }]),
  // PoE 1: only with the stash reader on, which reads your character.
  ...(poe2 || personalOn.value ? [{ value: 'character', label: 'Character' }] : [])
])

const isActive = computed(() => props.config.activeBuild === props.entry.relPath)
const followers = computed(() => Object.entries(props.config.followChars)
  .filter(([, rel]) => rel === props.entry.relPath).map(([name]) => name))
const followsMe = computed(() => props.config.followChars[charName.value] === props.entry.relPath)

// The build in use now, by its file name.
const activeName = computed(() => props.config.activeBuild?.split('/').pop()?.replace(/\.xml$/i, '') ?? '')
// Use build's hover: what it switches, and the build in use now.
const useHint = computed(() => {
  if (isActive.value) return 'Other windows use this build'
  const now = activeName.value
  return `Preview: other windows use ${now ? `"${now}"` : 'no build'}. Use build to make them use this one`
})

function setActive () {
  props.config.activeBuild = props.entry.relPath
  saveConfig()
}

const wm = inject<WidgetManager>('wm')!

function moreMenu (e: MouseEvent) {
  const name = charName.value
  openMenu(e, [
    { label: 'Compare with another build', icon: 'fas fa-balance-scale', action: () => emit('compare', props.entry.relPath) },
    { label: 'Show file', icon: 'fas fa-folder-open', action: () => run(pobApi.show(props.config, props.entry.relPath)) },
    // PoE 1's jewels.
    ...(poe2
      ? []
      : [
          { label: 'Jewel searcher: Megalomaniac', icon: 'fas fa-circle-nodes', action: () => openMegalo(wm, { pobPath: props.entry.relPath, tab: 'megalo' }) },
          { label: 'Jewel searcher: Forbidden Flame and Flesh', icon: 'fas fa-fire', action: () => openForbidden(wm, { pobPath: props.entry.relPath }) }
        ]),
    ...(name
      ? [{
          label: followsMe.value ? `Stop following ${name}` : `Follow ${name}`,
          icon: followsMe.value ? 'fas fa-unlink' : 'fas fa-link',
          action: toggleFollow
        }]
      : [])
  ])
}

// A levelling build is usually saved on its last set, far from where you are.
const statsElsewhere = computed(() => {
  const saved = props.details?.statsSet
  return Boolean(saved && skillSets.value.length > 1 && saved !== shownSet.value?.title)
})

// What PoB saved, for the sets active when it saved.
const statCells = computed(() => {
  const st = props.details?.stats
  if (!st) return []
  return statCellsOf(st)
})

function toggleFollow () {
  const name = charName.value
  if (!name) return
  const next = Object.fromEntries(Object.entries(props.config.followChars).filter(([n]) => n !== name))
  const off = props.config.followOff.filter(n => n !== name)
  if (followsMe.value) {
    off.push(name)
  } else {
    next[name] = props.entry.relPath
    props.config.activeBuild = props.entry.relPath
  }
  props.config.followChars = next
  props.config.followOff = off
  saveConfig()
}

// ---- loadout: saved per build, so the campaign card, the price check and
// the filter rules see the same sets as this panel ----

const pick = computed<LoadoutPick | undefined>(() => props.config.loadouts[props.entry.relPath])
const loadout = computed(() => props.details ? loadoutOf(props.details, level.value, act.value, pick.value) : null)

function setPick (next: LoadoutPick | null) {
  const rest = Object.fromEntries(Object.entries(props.config.loadouts).filter(([rel]) => rel !== props.entry.relPath))
  props.config.loadouts = next ? { ...rest, [props.entry.relPath]: next } : rest
  saveConfig()
}

function clearPick () {
  setPick(null)
}

function pickHint (inUse: boolean, byHand: boolean, byStage?: boolean) {
  if (!inUse) return 'Use this loadout in every window'
  if (byHand) return 'Picked by hand. Click to go back to following your level'
  return byStage ? 'Picked from your level. Click to keep this one' : 'The set active in PoB. Click to keep this one'
}

// Drops one kind from the pick; nothing left means auto.
function withoutKind (kind: keyof LoadoutPick): LoadoutPick | null {
  const next: LoadoutPick = { ...pick.value, [kind]: undefined }
  return next.skillSet || next.itemSet ? next : null
}

// Clicking the set you picked by hand unpicks just that one; any other click
// pins it. A skill set takes its same-named item set and tree along.
function chooseSkillSet (title: string) {
  // Linked, a set pick is the whole loadout: unpicking goes back to Auto.
  if (linked.value && canUnlink.value) setPick(pick.value?.skillSet === title && !pick.value.itemSet ? null : { skillSet: title })
  else if (pick.value?.skillSet === title) setPick(withoutKind('skillSet'))
  else {
    // Apart, the gear stays where it is: keep its pick, and with none, hold
    // the gear showing now, as a gem set pick would take its namesake along.
    const itemSet = pick.value?.itemSet ?? (canUnlink.value ? shownItemSet.value?.title : undefined)
    setPick({ ...pick.value, skillSet: title, itemSet })
  }
}

// Item sets can differ from the skill set, so the skill set stays as it was.
function chooseItemSet (title: string) {
  setPick(pick.value?.itemSet === title ? withoutKind('itemSet') : { ...pick.value, itemSet: title })
}

// ---- your notes ----
// Kept in the app's settings by build file: PoB rewrites the whole file when
// it saves, so text written into an open build would be lost.

const myNotes = computed(() => props.config.myNotes?.[props.entry.relPath] ?? '')
let notesTimer: ReturnType<typeof setTimeout> | undefined
function editNotes (e: Event) {
  const text = (e.target as HTMLTextAreaElement).value
  const rest = Object.fromEntries(Object.entries(props.config.myNotes ?? {}).filter(([rel]) => rel !== props.entry.relPath))
  props.config.myNotes = text.trim() ? { ...rest, [props.entry.relPath]: text } : rest
  clearTimeout(notesTimer)
  notesTimer = setTimeout(saveNotes, 600)
}
function saveNotes () {
  clearTimeout(notesTimer)
  notesTimer = undefined
  saveConfig()
}
onBeforeUnmount(() => { if (notesTimer) saveNotes() })

// ---- leveling ----

const skillSets = computed(() => props.details ? skillSetsOf(props.details) : [])
const shownSet = computed(() => loadout.value?.skillSet?.item ?? null)
const shownLinks = computed(() => shownSet.value ? allLinkGroups(shownSet.value.groups) : [])

const className = computed(() => build.className.value || props.details?.ascendClassName || props.details?.className || '')
// Where the class gets each gem: PoE 1's campaign vendors only.
if (!poe2) provide(GEM_CLASS, className)
// Your character's gems on every gem name here (character-sync), when the
// Links heading's toggle is on (off to start).
provide(CHARACTER_GEMS_ON, computed(() => personalOn.value && character.value != null && props.config.characterGemMarks === true))
function toggleGemMarks () {
  props.config.characterGemMarks = props.config.characterGemMarks !== true
  saveConfig()
}
// PoE 1's campaign gem list (where each gem is sold): PoE 2 has none yet.
const gems = computed(() => props.details && !poe2
  ? nextGems(props.details, level.value, className.value, relevantGems(props.details, level.value, act.value, pick.value), 'campaign')
  : [])
// Campaign order: a divider per act, a heading per quest under it, so each
// row only says reward or buy, and from whom. Gems the campaign never hands
// out close the list.
const gemGroups = computed(() => {
  const out: Array<{ key: string, act: number | null, quest: string | null, newAct: boolean, gems: NextGem[] }> = []
  for (const g of gems.value) {
    const key = g.quest != null ? `${g.act}|${g.quest}` : '-'
    const last = out[out.length - 1]
    if (last?.key !== key) out.push({ key, act: g.act, quest: g.quest, newAct: !last || last.act !== g.act, gems: [] })
    out[out.length - 1].gems.push(g)
  }
  return out
})

// PoE 2: the build's gems by the uncut gem that cuts each.
if (poe2) usePoe2Gems()
const uncutList = computed(() => props.details && poe2 && poe2Gems.value
  ? uncutGroups(relevantGems(props.details, level.value, act.value, pick.value), poe2Gems.value)
  : [])

// Skills (each skill with its supports) or the gem list you tick off: the
// pick is kept for every build. What's new's Show me opens the list without
// keeping it.
const gemView = shallowRef<string>(props.config.levelingView === 'gems' ? 'gems' : 'skills')
// Only the switch keeps the pick.
function pickGemView (v: string) {
  gemView.value = v
  props.config.levelingView = v === 'gems' ? 'gems' : 'skills'
  saveConfig()
}
const hasGemList = computed(() => poe2 ? uncutList.value.length > 0 : gemGroups.value.length > 0)
const gemViewOptions = computed(() => [
  { value: 'skills', label: poe2 ? 'Skills' : 'Links', title: poe2 ? 'Each skill with its supports' : 'Each link with its gems' },
  { value: 'gems', label: poe2 ? 'Uncut gems' : 'Campaign order', title: poe2 ? 'Every gem by the uncut gem that cuts it: click one once you have it' : 'Every gem where the campaign hands it out: click one once you have it' }
])
// A group's active skill(s) and its supports, for the Skills view.
const chain = skillChain

const campaign = computed(() => AppConfig<CampaignWidget>(CAMPAIGN_TYPE))
// This game's campaign state: PoE 2 keeps its own (campaign-game.ts). The
// campaign widget may not have made it yet (it fills it in when it mounts).
const campaignState = computed(() => poe2 ? campaign.value?.poe2?.state : campaign.value?.state)
const got = computed(() => campaignState.value?.gemsGot ?? [])
const canTick = computed(() => Boolean(campaignState.value))

function gemNote (g: NextGem): string {
  const source = gemWhere(g.name, className.value) || 'Not sold in the campaign: buy or drop'
  if (!canTick.value) return source
  return `${source}\nClick to mark as ${got.value.includes(g.name) ? 'not got yet' : 'got'}`
}

// "3 / 14": gems of the list you have.
function gotOf (list: Array<{ name: string }>): string {
  return `${list.filter(g => got.value.includes(g.name)).length} / ${list.length}`
}

function toggleGot (name: string) {
  const state = campaignState.value
  if (!state) return
  const list = state.gemsGot ?? []
  state.gemsGot = list.includes(name) ? list.filter(n => n !== name) : [...list, name]
  saveConfig()
}

// ---- gear ----

const itemSets = computed(() => props.details ? itemSetsOf(props.details) : [])
const shownItemSet = computed(() => loadout.value?.itemSet?.item ?? null)
const mainLink = computed(() => shownSet.value ? mainGroupOf(shownSet.value.groups) : null)
// The item a link group sits on in the shown gear set, for its hover.
function linkItem (g: PobSkillGroup): PobItem | null {
  if (!g.slot) return null
  return shownItemSet.value?.slots.find(x => x.slot === g.slot)?.item ?? null
}
const layout = computed(() => gearLayout(shownItemSet.value?.slots ?? [], shownSet.value?.groups ?? []))
const hasGear = computed(() => Boolean(layout.value.main || layout.value.loose.length || layout.value.linked.length || layout.value.plain.length))

// One row of chips while skill and item sets go together, where a pick moves
// both; two when PoB's names differ or the two are showing different sets.
// Gems and gear move together unless you unlink them for this build.
const linked = computed(() => !(props.config.unlinkedSets ?? []).includes(props.entry.relPath))
// Only sets PoB names alike can move together; differently named ones are
// always picked apart.
const sameNames = computed(() => {
  const titles = (sets: Array<{ title: string }>) => sets.map(s => s.title).sort().join('\n')
  return titles(skillSets.value) === titles(itemSets.value)
})
const canUnlink = computed(() => skillSets.value.length > 1 && itemSets.value.length > 1 && sameNames.value)
function toggleLinked () {
  const rel = props.entry.relPath
  const list = props.config.unlinkedSets ?? []
  if (linked.value) {
    props.config.unlinkedSets = [...list, rel]
  } else {
    props.config.unlinkedSets = list.filter(r => r !== rel)
    // Linking again brings the gear back to the gems' stage.
    if (pick.value?.itemSet) setPick(withoutKind('itemSet'))
  }
  saveConfig()
}

type LoadoutChip = { title: string, active: boolean, hint: string, choose: () => void }
type LoadoutRow = { label: string, first: boolean, chips: LoadoutChip[], mode: 'pin' | 'level' | null, modeHint: string, unpick: () => void }

// The strip's mark: a pin when this kind was picked by hand (click it to
// follow your level again), an arrow while it follows your level.
function modeOf (kind: 'both' | keyof LoadoutPick): Pick<LoadoutRow, 'mode' | 'modeHint' | 'unpick'> {
  const p = pick.value
  // One strip for both kinds (or only one kind has sets): any pick shows,
  // a leftover half included.
  const byHand = kind === 'both' || !canUnlink.value || linked.value ? Boolean(p) : Boolean(p?.[kind])
  if (byHand) {
    // Like the old Auto chip: the whole loadout follows your level again.
    return { mode: 'pin', modeHint: 'Picked by hand. Click to follow your level again', unpick: clearPick }
  }
  const part = kind === 'itemSet' ? loadout.value?.itemSet : loadout.value?.skillSet
  return part?.byStage
    ? { mode: 'level', modeHint: 'Follows your level. Click a set to keep it', unpick: () => {} }
    : { mode: null, modeHint: '', unpick: () => {} }
}

const setChips = computed(() => {
  const skills = skillSets.value
  const items = itemSets.value
  // Linked (the default): one row, and a pick takes the same-named gear set
  // and tree along. Unlinked: gems and gear are picked apart.
  const together = canUnlink.value ? linked.value : skills.length < 2 || items.length < 2
  const skillChips = skills.map(set => ({
    title: set.title,
    active: set === shownSet.value,
    hint: pickHint(set === shownSet.value, pick.value?.skillSet === set.title, loadout.value?.skillSet?.byStage),
    choose: () => chooseSkillSet(set.title)
  }))
  const itemChips = items.map(set => ({
    title: set.title,
    active: set === shownItemSet.value,
    hint: pickHint(set === shownItemSet.value, pick.value?.itemSet === set.title, loadout.value?.itemSet?.byStage),
    choose: () => chooseItemSet(set.title)
  }))
  const rows: LoadoutRow[] = []
  if (together) {
    if (skills.length > 1 || items.length > 1) {
      const kind = skills.length > 1 && items.length > 1 ? 'both' : skills.length > 1 ? 'skillSet' : 'itemSet'
      rows.push({ label: '', first: true, chips: skills.length > 1 ? skillChips : itemChips, ...modeOf(kind) })
    }
  } else {
    if (skills.length > 1) rows.push({ label: 'Gems', first: true, chips: skillChips, ...modeOf('skillSet') })
    if (items.length > 1) rows.push({ label: 'Gear', first: !rows.length, chips: itemChips, ...modeOf('itemSet') })
  }
  // A tree named unlike the gem set in use (a build with its own tree
  // titles, or a set picked apart): its own row says which, and opens it.
  if (trees.value.length > 1 && loadout.value?.tree?.title !== shownSet.value?.title) {
    rows.push({
      label: 'Tree',
      first: !rows.length,
      mode: null,
      modeHint: '',
      unpick: () => {},
      chips: trees.value.map(t => ({
        title: t.title,
        active: t === loadout.value?.tree,
        hint: t === loadout.value?.tree ? 'The tree your passive points are on. Click to open it' : 'Open this tree',
        choose: () => emit('tree', t.title)
      }))
    })
  }
  return rows
})

const trees = computed(() => realSets(props.details?.trees ?? []))

// PoE 2: a build saved on an older tree than Woke's (0.5 before 1.0).
const oldTree = shallowRef<string | null>(null)
if (poe2) {
  watch(() => loadout.value?.tree ?? trees.value[0], async (spec, _, onCleanup) => {
    let stale = false
    onCleanup(() => { stale = true })
    if (!spec?.treeVersion) { oldTree.value = null; return }
    try {
      const [{ oldTreeNote }, { loadPoe2PassiveTreeFile }] = await Promise.all([import('./poe2/old-tree'), import('@/assets/data/poe2/passive-tree')])
      const note = oldTreeNote(spec, await loadPoe2PassiveTreeFile())
      if (!stale) oldTree.value = note
    } catch { if (!stale) oldTree.value = null }
  }, { immediate: true })
}

// ---- next step ----

const treeData = shallowRef<Map<number, TreeNode> | null>(null)
const step = computed(() => treeStep(trees.value, loadout.value))
const nextTree = computed(() => step.value.to)
// The names only come once the tree has loaded, which the count doesn't need.
watch(nextTree, (t) => {
  if (t) loadPassiveTree().then(data => { treeData.value = data }, () => {})
}, { immediate: true })
const nextTreeDiff = computed(() => treeDiff(treeData.value, passiveIds(step.value.from), passiveIds(nextTree.value), { className: props.details?.className, ascendancy: nextTree.value?.ascendancy }))

const nextGems_ = computed(() => {
  const from = shownSet.value
  const to = nextSet(skillSets.value, from)
  if (!from || !to) return null
  const change = gemChange(from, to)
  return change.add.length || change.drop.length ? { title: to.title, change } : null
})

const gearStep = computed(() => {
  const from = shownItemSet.value
  const to = nextSet(itemSets.value, from)
  if (!from || !to) return null
  const changes = gearChange(from, to)
  return changes.length ? { title: to.title, changes } : null
})

// ---- filter ----

// Until the Loot filter window has mounted once (it fills buildRules in), it
// counts as not added.
const filterWidget = computed(() => {
  const w = AppConfig().widgets.find(w => w.wmType === LOOT_FILTER_TYPE) as LootFilterWidget | undefined
  return w?.buildRules ? w : undefined
})
// PoE 2's switches, kept with its own filter settings (no gem or link rules).
const poe2Rules = computed(() => poe2 ? (filterWidget.value as (LootFilterWidget & { poe2Loot?: Poe2LootState }) | undefined)?.poe2Loot?.buildRules : undefined)
// PoE 2 has no gem or link rules: gems drop uncut, sockets have no colours.
const BUILD2_ROWS: Array<{ key: Build2Key, label: string }> = [
  { key: 'uniques', label: 'My uniques' },
  { key: 'bases', label: 'My rare bases' },
  { key: 'hideWeapons', label: 'Hide other weapon types while levelling' }
]
const FILTER_ROWS: Array<{ key: keyof BuildRuleSwitches, label: string }> = [
  { key: 'gems', label: 'Show my gems while levelling' },
  { key: 'links', label: 'Linked items in my colours while levelling' },
  { key: 'uniques', label: 'My uniques' },
  { key: 'bases', label: 'My rare bases' },
  { key: 'hideWeapons', label: 'Hide other weapon types while levelling' }
]

// Tree links come from build files, which may be shared by others:
// only web links are opened (window.open URLs go to the OS shell).
function safeUrl (url: string) {
  return /^https?:\/\//i.test(url) ? url : undefined
}

function run (p: Promise<unknown>) {
  p.catch((err: Error) => { error.value = err.message })
}
</script>

<style module>
.body {
  padding: 4px var(--w-pad) 10px;
  display: flex;
  flex-direction: column;
  gap: 1px;
}
.stats {
  display: flex;
  flex-wrap: wrap;
  gap: 2px 16px;
  padding: 2px 0 6px;
  border-bottom: 1px solid var(--w-line-soft);
}
.statsFor { flex-basis: 100%; }
.stat {
  display: flex;
  flex-direction: column;
  white-space: nowrap;
}
.myNotes {
  width: 100%;
  min-height: 5.5rem;
  padding: 6px 8px;
  resize: vertical;
  line-height: 1.4;
  font-size: var(--w-fs-md);
}
.preview {
  margin-left: 6px;
  font-size: var(--w-fs-xs);
  font-family: var(--w-caps-face);
  color: var(--w-faint);
  letter-spacing: 0.04em;
}
/* Use build while you preview another build: a soft gold glow. */
.glow { box-shadow: 0 0 0 1px var(--w-accent), 0 0 10px color-mix(in srgb, var(--w-accent) 55%, transparent); }
.errWords { margin-left: 4px; overflow-wrap: anywhere; }
.statLabel {
  font-size: var(--w-fs-caps);
  font-family: var(--w-caps-face);
  font-variant: small-caps;
  color: var(--w-faint);
}
/* A resist under the cap: underlined in warning yellow. */
.short { text-decoration: underline 2px var(--w-warn); text-underline-offset: 3px; }
.placeholder { display: flex; flex-direction: column; gap: 6px; }
.bar {
  display: block;
  height: 10px;
  border-radius: var(--w-r-sm);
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
.phStat { display: flex; flex-direction: column; gap: 4px; width: 3rem; }
.phStat .bar { height: 12px; }
.phStat .barSm { height: 7px; width: 60%; }
.phChips { display: flex; gap: 4px; }
.phChip { width: 4.5rem; height: 18px; }
/* The loadout strip: joined segments, the set in use lit gold. */
.stripRow { display: flex; align-items: center; gap: 6px; padding-top: 4px; min-width: 0; }
.stripLabel { font-size: var(--w-fs-caps); font-family: var(--w-caps-face); color: var(--w-faint); width: 2.6rem; flex: none; }
.strip {
  display: inline-flex;
  flex-wrap: wrap;
  min-width: 0;
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
  overflow: hidden;
  background: var(--w-panel-2);
}
.mode {
  display: inline-flex; align-items: center; justify-content: center;
  width: 22px; flex: none;
  font-size: var(--w-fs-xs);
  color: var(--w-dim);
  border-right: 1px solid var(--w-line-strong);
}
.pinned { color: var(--w-accent); cursor: pointer; }
.pinned:hover { background: var(--w-line-soft); }
.seg {
  padding: 2px 9px;
  font-size: var(--w-fs-sm);
  color: var(--w-dim);
  white-space: nowrap;
  border-right: 1px solid var(--w-line-soft);
}
.seg:last-child { border-right: 0; }
.seg:hover { color: var(--w-fg); background: var(--w-line-soft); }
.segOn, .segOn:hover {
  color: var(--w-accent-fg, #1a1208);
  background: var(--w-accent);
  box-shadow: inset 0 0 6px color-mix(in srgb, #fff 25%, transparent);
}
.gotCount { color: var(--w-dim); }
.tick {
  display: inline-flex; align-items: center; justify-content: center; flex: none;
  width: 12px; height: 12px;
  border: 1px solid var(--w-line-strong);
  border-radius: 2px;
  font-size: var(--w-fs-xs);
  color: var(--w-accent-fg, #1a1208);
}
.ticked { background: var(--w-up); border-color: var(--w-up); }
.ruleRow { display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 4px 0; border-bottom: 1px solid var(--w-line-soft); }
.heading {
  padding: 8px 0 2px;
  font-size: var(--w-fs-caps);
  text-transform: var(--w-caps-case);
  letter-spacing: 0.08em;
  color: var(--w-faint);
  font-family: var(--w-caps-face);
}
.linkItem {
  color: var(--w-dim);
  text-decoration: underline dotted;
  text-underline-offset: 3px;
  cursor: default;
}
.linkItem:hover { color: var(--w-fg); }
.link {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  padding: 3px 0;
}
/* Pins show on the row under the mouse, or once pinned. */
.cornerPin { position: absolute; top: 2px; right: 0; z-index: 1; }
.plainRow { position: relative; min-width: 0; }
.rowPin { flex: none; }
.cornerPin:not([aria-pressed="true"]), .rowPin:not([aria-pressed="true"]) { opacity: 0; }
.rowWrap:hover .cornerPin, .loose:hover .cornerPin, .plainRow:hover .cornerPin, .linkGroup:hover .rowPin,
.cornerPin:focus-visible, .rowPin:focus-visible { opacity: 1; }
.linkGroup {
  padding: 3px 0 5px;
  border-bottom: 1px solid var(--w-line-soft);
}
.linkGroup .link { padding: 0 0 3px; }
.gemRow {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  padding: 2px 0;
  text-align: left;
  width: 100%;
}
.gemRow:not(:disabled):hover { background: var(--w-line-soft); }
.later { opacity: 0.62; }
.lvl { width: 1.6rem; text-align: right; flex: none; }
.actRule {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 0 0;
  font-size: var(--w-fs-caps);
  font-family: var(--w-caps-face);
  color: var(--w-faint);
}
.actRule::after { content: ''; flex: 1; border-top: 1px solid var(--w-line-soft); }
.quest {
  padding: 2px 0 0;
  font-size: var(--w-fs-xs);
  color: var(--w-accent);
}
.gemName { flex: none; max-width: 62%; }
.gemSwitch { align-self: flex-start; margin-top: 6px; }
/* Skills view: the skill, its supports under it at the same size. */
.skills { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 10px; min-width: 0; font-size: var(--w-fs-lg); }
.supports { display: flex; flex-wrap: wrap; gap: 2px 10px; min-width: 0; padding: 2px 0 0 14px; font-size: var(--w-fs-lg); }
.src { min-width: 0; }
button.next:hover { border-color: var(--w-line-strong); }
.rowWrap {
  position: relative;
  padding: 4px 0 5px;
  border-bottom: 1px solid var(--w-line-soft);
  min-width: 0;
}
.main {
  margin-top: 6px;
  padding: 6px;
  background: var(--w-accent-soft);
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
}
/* Under the item's name, past its art. */
.chains {
  display: flex;
  flex-direction: column;
  gap: 5px;
  padding: 4px 0 0 52px;
  min-width: 0;
}
.loose {
  position: relative;
  padding: 4px 0 5px;
  border-bottom: 1px solid var(--w-line-soft);
}
.plain {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 2px 10px;
}
</style>
