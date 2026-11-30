<template>
  <div :class="$style.wrap" class="w-scroll" data-w-switches>
    <div class="flex items-center gap-2 text-sm">
      <span v-if="g.on" class="w-dim">Your table decides magic and rare gear.</span>
      <span v-else class="w-dim">Showing the default gear rules. Change anything to take them over.</span>
      <WInfo text="Magic and rare gear that drops with a 3.30 item tier.
- Each cell is the lowest drop tier that shows.
- Influenced, fractured, veiled and other special gear keeps its own rules, which come first." />
      <WButton size="sm" variant="ghost" icon="fas fa-magic" style="margin-left: auto;" title="One-click setups for the whole table" @click="quickMenu">Quick setups ▾</WButton>
    </div>

    <template v-if="view === 'table'">
      <!-- Equipment's rules come first: in maps they decide this gear. -->
      <p v-if="config.presets.weights.on" class="w-dim text-xs" :class="$style.over" data-gear-weights-note>
        Equipment is on: it decides white, magic and unidentified rare gear from maps (item level 68+) by its score. This table then only reaches identified rares, through its Always cells and Never bases.
      </p>

      <div :class="$style.card">
        <div :class="$style.grid">
          <span />
          <span :class="$style.groupHead" style="grid-column: span 6; color: #a8a8ff;">Magic</span>
          <span />
          <span :class="$style.groupHead" style="grid-column: span 6; color: #f3e27a;">Rare</span>
          <span class="w-faint text-xs">Shows from drop tier</span>
          <template v-for="r in RARITIES" :key="`h-${r}`">
            <span v-for="v in SHOW_FROM" :key="v" :class="$style.stepHead">{{ v === NO_TIER ? 'Always' : v || 'Off' }}</span>
            <span v-if="r === 'magic'" />
          </template>
          <template v-for="row in GEAR_ROWS" :key="row">
            <span :class="$style.rowHead">
              <span class="flex items-center gap-1">
                <button v-if="SLOT_ROWS.includes(row)" type="button" :class="$style.expand" :aria-expanded="openRows.includes(row)"
                  :title="openRows.includes(row) ? 'Hide the slots' : 'Give slots their own lines'" @click="toggle(openRows, row)"><WFoldCaret :open="openRows.includes(row)" /></button>
                <span>{{ ROW_LABEL[row] }}</span>
                <span v-if="slotCount(row)" :class="$style.slotDot" :title="`${slotCount(row)} slot(s) with their own line`">●</span>
              </span>
              <span class="w-faint text-xs">{{ rowSub(row) }}</span>
            </span>
            <template v-for="r in RARITIES" :key="r">
              <button v-for="v in SHOW_FROM" :key="v" type="button" :class="cellClass(row, r, v)"
                :aria-pressed="shown[row][r] === v" :aria-label="stepTitle(row, r, v)" :disabled="row === 'build' && !buildCount"
                :title="stepTitle(row, r, v)" @click="setShow(row, r, v)">{{ cellText(row, r, v) }}</button>
              <span v-if="r === 'magic'" />
            </template>
            <template v-if="openRows.includes(row)">
              <template v-for="sg in SLOT_GROUPS" :key="`${row}-${sg.key}`">
                <span :class="$style.slotHead">
                  <span>{{ sg.label }}</span>
                  <button v-if="slotLine(row, sg.key)" type="button" :class="$style.slotReset" title="Follow the row again" :aria-label="`${sg.label}: follow the row again`" @click="setSlot(row, sg.key, null, 0)">×</button>
                </span>
                <template v-for="r in RARITIES" :key="r">
                  <button v-for="v in SHOW_FROM" :key="v" type="button" :class="[...slotCellClass(row, sg.key, r, v)]"
                    :aria-pressed="slotValue(row, sg.key, r) === v" :disabled="row === 'build' && !buildCount"
                    :title="`${sg.label}: ${stepTitle(row, r, v).toLowerCase()}`" @click="setSlot(row, sg.key, r, v)">{{ slotCellText(row, sg.key, r, v) }}</button>
                  <span v-if="r === 'magic'" />
                </template>
              </template>
            </template>
          </template>
        </div>
        <div :class="$style.sentence">
          <span><b style="color: #f3e27a;">Rare</b> {{ sentence.rare }}</span>
          <span><b style="color: #a8a8ff;">Magic</b> {{ sentence.magic }}</span>
          <span v-if="sentence.build">{{ sentence.build }}</span>
        </div>
      </div>

      <div ref="looksEl" :class="$style.card">
        <div class="flex items-center gap-2">
          <span>Looks</span>
          <WInfo text="How the table's labels look.
- Magic and rare gear share colours by default; here each rarity can look its own way.
- Each row and drop tier keeps its default size and sound." />
          <WToggle :model-value="g.look.rarityText" style="margin-left: 8px;" @update:model-value="v => change(x => { x.look.rarityText = v })">Game's rarity colour for the text</WToggle>
        </div>
        <div :class="$style.looks">
          <div v-for="r in RARITIES" :key="r" :class="$style.lookCol">
            <div class="flex items-center gap-2">
              <b :style="{ color: r === 'magic' ? '#a8a8ff' : '#f3e27a' }">{{ r === 'magic' ? 'Magic' : 'Rare' }}</b>
              <WButton size="sm" @click="editing = editing === r ? null : r">{{ editing === r ? 'Done' : 'Change look' }}</WButton>
              <WButton v-if="Object.keys(g.look[r]).length" size="sm" variant="ghost" @click="change(x => { x.look[r] = {} })">Reset</WButton>
            </div>
            <div class="flex flex-wrap gap-2 items-end">
              <span v-for="t in [5, 3]" :key="t" v-item-tip="{ name: sampleBase(r), noPrice: true }" class="flex flex-col items-start gap-1">
                <LabelPreview :text="sampleBase(r)" :actions="sampleActions(r, t)" :extras="false" :default-text="r === 'magic' ? [136, 136, 255, 255] : [255, 255, 119, 255]" :scale="1.1" />
                <span class="w-faint text-xs">rank 1, tier {{ t }}</span>
              </span>
            </div>
            <StyleEditor v-if="editing === r" look-only :look="sampleLook(r)" visibility="Show" :preview-text="sampleBase(r)"
              @patch="p => change(x => { x.look[r] = { ...x.look[r], ...p } })" />
          </div>
        </div>
      </div>

      <div ref="qualityEl" :class="$style.card" data-goto-spot="over-quality-look">
        <div class="flex items-center gap-2">
          <WToggle :model-value="g.quality.on" @update:model-value="setQualityOn">Over-quality bases</WToggle>
          <WInfo text="White, magic or rare gear with at least this much quality, from each row's bases. Off hands it to the rules further down.
- They keep their row's Magic or Rare look, with a mark on top: a pink border and beam until you change it.
- They show even where the table hides that tier. Change mark sets the border, sound, beam and map icon." />
          <template v-if="g.quality.on">
            <WButton size="sm" @click="editing = editing === 'quality' ? null : 'quality'">{{ editing === 'quality' ? 'Done' : 'Change mark' }}</WButton>
            <WButton v-if="Object.keys(g.look.quality).length" size="sm" variant="ghost" @click="change(x => { x.look.quality = {} })">Reset</WButton>
          </template>
        </div>
        <template v-if="g.quality.on">
          <div class="flex flex-wrap gap-2 items-end">
            <span v-for="s in qualitySamples" :key="s.key" v-item-tip="{ name: s.base, noPrice: true }" class="flex flex-col items-start gap-1">
              <LabelPreview :text="s.base" :actions="s.actions" :extras="false" :default-text="s.rarity === 'magic' ? [136, 136, 255, 255] : [255, 255, 119, 255]" :scale="1.1" />
              <span class="w-faint text-xs">{{ s.note }}</span>
            </span>
          </div>
          <StyleEditor v-if="editing === 'quality'" look-only mark-only :look="qualityLook" visibility="Show" :preview-text="qualitySamples[0]?.base ?? 'Lich\'s Circlet'"
            @patch="p => change(x => { x.look.quality = cleanMark({ ...x.look.quality, ...p }) })" />
        </template>
        <div v-if="g.quality.on" :class="$style.qgrid">
          <span class="w-faint text-xs">Shows from quality</span>
          <span v-for="v in QUALITY_STEPS" :key="v" :class="$style.stepHead">{{ v ? `${v}%` : 'Off' }}</span>
          <template v-for="row in QUALITY_ROWS" :key="row">
            <span :class="$style.rowHead">{{ ROW_LABEL[row] }}</span>
            <button v-for="v in QUALITY_STEPS" :key="v" type="button" :class="qualityClass(row, v)"
              :aria-pressed="g.quality.min[row] === v" :aria-label="qualityTitle(row, v)" :title="qualityTitle(row, v)" @click="setQuality(row, v)">{{ v && g.quality.min[row] && v >= g.quality.min[row] ? '✓' : '' }}</button>
          </template>
        </div>
        <div v-else class="w-faint text-xs">Using the default over-quality lists. Switch on to pick a line per row.</div>
      </div>

      <div :class="$style.card">
        <div class="flex items-center gap-2">
          <span>How much gear this shows</span>
          <WInfo text="Every gear base in the game, run through the table for each rarity and drop tier.
- Special gear (influenced, fractured and the rest) comes first in the filter and isn't counted here." />
          <span class="w-faint text-xs">Click a cell for its bases.</span>
        </div>
        <div :class="$style.pgrid">
          <span class="w-faint text-xs">Drop tier</span>
          <span :class="$style.groupHead" style="color: #a8a8ff;">Magic</span>
          <span :class="$style.groupHead" style="color: #f3e27a;">Rare</span>
          <template v-for="t in [...DROP_TIERS, NO_TIER]" :key="t">
            <span :class="$style.rowHead">{{ t === NO_TIER ? 'No tier' : `Tier ${t}` }}</span>
            <button v-for="r in RARITIES" :key="r" type="button" :class="[$style.bar, picks?.t === t && picks?.r === r && $style.barPicked]"
              :aria-pressed="picks?.t === t && picks?.r === r" @click="picks = picks?.t === t && picks?.r === r ? null : { t, r }">
              <span :class="[$style.fill, r === 'magic' ? $style.fillMagic : $style.fillRare]" :style="{ width: `${universe.length ? Math.round(counts[t][r].n / universe.length * 100) : 0}%` }" />
              <span :class="$style.barText">{{ countText(counts[t][r]) }}</span>
            </button>
          </template>
        </div>
        <div v-if="picked2" :class="$style.baseList">
          <div class="text-sm">{{ picked2.title }}</div>
          <div v-for="part in picked2.parts" :key="part.row" class="flex flex-col gap-1">
            <span class="w-dim text-xs">{{ ROW_LABEL[part.row] }} · {{ part.bases.length }}</span>
            <div class="flex flex-wrap gap-1">
              <span v-for="b in part.bases.slice(0, part.open ? undefined : 40)" :key="b" v-item-tip="{ name: b, note: baseTitle(b, part.row) }" :class="$style.baseChip">
                <img v-if="info(b).icon" :src="info(b).icon!" alt="" :class="$style.chipIcon">{{ b }}
              </span>
              <WButton v-if="part.bases.length > 40 && !part.open" size="sm" variant="ghost" @click="openParts.push(part.row)">+{{ part.bases.length - 40 }} more</WButton>
            </div>
          </div>
        </div>
      </div>

      <div :class="$style.card">
        <div class="flex items-center gap-2 flex-wrap">
          <span>Test drops</span>
          <span class="w-faint text-xs">{{ pile.length }} random gear drops through your whole filter: {{ pileShown }} shown, {{ pile.length - pileShown }} hidden</span>
          <WButton size="sm" style="margin-left: auto;" @click="seed++">New drops</WButton>
        </div>
        <div class="flex flex-wrap items-center gap-1">
          <span class="w-dim text-xs">Mix in</span>
          <WChip v-for="d in DECORATORS" :key="d.key" clickable :active="decos.includes(d.key)" @click="toggle(decos, d.key)">{{ d.label }}</WChip>
        </div>
        <template v-for="group in pileGroups" :key="group.key">
          <div v-if="group.drops.length" :class="$style.pileHead">{{ group.label }} · {{ group.drops.length }}</div>
          <div v-if="group.drops.length" :class="$style.ground">
            <div v-for="d in group.drops" :key="d.id" v-item-tip="{ name: d.label, noPrice: true, note: d.title }" :class="[$style.drop, group.key === 'hidden' && $style.hiddenDrop]">
              <LabelPreview :text="d.label" :actions="d.actions" :visibility="'Show'" :extras="false" :default-text="d.colour" :scale="1.15" />
              <span :class="$style.dropWhat">
                <b :style="{ color: d.rarity === 'Magic' ? '#a8a8ff' : '#f3e27a' }">{{ d.rarity }}</b>
                · {{ d.tier ? `tier ${d.tier}` : 'no tier' }} · {{ ROW_LABEL[d.row as GearRow] }}
              </span>
              <span v-if="d.tags.length" :class="$style.dropTags">{{ d.tags.join(' · ') }}</span>
              <button type="button" :class="$style.dropWhy" :title="d.gear ? (d.rule?.tier?.startsWith('quality-') ? 'Change the over-quality mark of your Gear table' : `Change the ${d.rarity?.toLowerCase()} look of your Gear table`) : 'Open this rule in Rules to change its look'" @click="openDropRule(d)">
                {{ d.why }} <i class="fas fa-external-link-alt" />
              </button>
            </div>
          </div>
        </template>
      </div>
    </template>

    <template v-else>
      <p v-if="config.presets.weights.on" class="w-dim text-xs" :class="$style.over" data-gear-weights-note>
        A move here also sets the base's rank for the score (Gear › Rare gear).
      </p>
      <!-- Ranks you picked on a test drop (Gear › Rare gear), shown here with the rest of the ranks (Guy 2026-11-30). -->
      <div v-if="ownRanks.length" :class="$style.ownRanks" data-gear-own-ranks>
        <span class="w-dim text-xs" title="Ranks you set on a test drop in Rare gear"><i class="fas fa-user" /> Your ranks</span>
        <span v-for="r in ownRanks" :key="r.name" v-item-tip="{ name: r.name }" :class="$style.ownRank">{{ r.name }} <b>{{ OWN_RANK_TEXT[r.to] ?? r.to }}</b>
          <button type="button" :aria-label="`Back to the filter's rank for ${r.name}`" :title="`Back to the filter's rank for ${r.name}`" @click="dropOwnRank(r.name)"><i class="fas fa-xmark" /></button>
        </span>
        <button type="button" :class="$style.ownReset" title="Back to the filter's ranks for all of these" @click="config.presets.weights.ranks = Object.fromEntries(Object.entries(config.presets.weights.ranks).filter(([n]) => !isGearRank(n)))"><i class="fas fa-rotate-left" /> All</button>
      </div>
      <div :class="$style.card">
        <div class="flex items-center gap-2 flex-wrap">
          <span>{{ buildName ? `Build: ${buildName}` : 'No PoB build linked' }}</span>
          <WToggle v-if="buildName" :model-value="g.build.auto" @update:model-value="v => change(x => { x.build.auto = v })">Take its rare bases</WToggle>
          <span class="w-faint text-xs">{{ buildCount }} in the Build lane</span>
        </div>
        <div v-if="buildName" class="flex flex-wrap gap-1">
          <WButton size="sm" :disabled="!offBuild.length" :title="offBuild.slice(0, 12).join(', ')" @click="neverOffBuild">Move {{ offBuild.length }} bases my build can't use to Never</WButton>
        </div>
      </div>

      <div :class="$style.kinds">
        <div v-for="grp in KIND_GROUPS" :key="grp.label" :class="$style.kindGroup">
          <button type="button" :class="[$style.kindGroupHead, grp.kinds.every(k => kinds.includes(k.category)) && $style.kindOn]"
            :aria-pressed="grp.kinds.every(k => kinds.includes(k.category))" @click="toggleGroup(grp.kinds.map(k => k.category))">{{ grp.label }}</button>
          <div class="flex flex-wrap gap-1">
            <button v-for="k in grp.kinds" :key="k.category" type="button" :class="[$style.kind, kinds.includes(k.category) && $style.kindOn]"
              :aria-pressed="kinds.includes(k.category)" :title="`${k.label}: ${kindCount(k.category)} bases`" @click="toggle(kinds, k.category)">
              <img v-if="kindIcon(k.category)" :src="kindIcon(k.category)!" alt="" :class="$style.kindIcon">
              <span>{{ k.label }}</span>
            </button>
          </div>
          <div v-if="grp.label === 'Armour'" class="flex flex-wrap gap-1" data-gear-defences>
            <button v-for="d in DEFENCES" :key="d" type="button" :class="[$style.kind, defences.includes(d) && $style.kindOn]" :aria-pressed="defences.includes(d)"
              :title="`${d} armour: needs ${DEFENCE_ATTR[d]}. Weapons and jewellery stay as they are.`" @click="toggle(defences, d)">
              <span v-for="part in d.split('/')" :key="part" :class="$style.defDot" :style="{ background: DEFENCE_COLOURS[part] }" />
              <span>{{ d }}</span>
            </button>
          </div>
        </div>
      </div>
      <div class="flex flex-wrap items-center gap-1">
        <WField v-model="search" placeholder="Find a base…" style="width: 12rem;" aria-label="Find a base" />
        <span class="w-dim text-xs" style="margin-left: 6px;">Drop level</span>
        <WField v-model.number="minLevel" type="number" style="width: 4.5rem;" aria-label="Lowest base drop level" />
        <span class="w-dim text-xs">and up</span>
        <WButton v-if="kinds.length || defences.length || search || minLevel" size="sm" variant="ghost" @click="clearFilters">Clear</WButton>
      </div>

      <div v-if="picked.length" :class="$style.selBar">
        <span>{{ picked.length }} picked</span>
        <WButton v-for="l in moveButtons" :key="l.lane" size="sm" @click="moveTo(l.lane)">{{ l.label }}</WButton>
        <WButton size="sm" variant="ghost" @click="picked = []">Clear</WButton>
      </div>

      <div :class="$style.lanes" data-goto-spot="gear-ranks">
        <div v-for="lane in lanes" :key="lane.key" :class="[$style.lane, lane.key === 'build' && $style.buildLane, ...laneDragClass(lane.key)]" :data-lane="lane.key"
          @dragover="onDragOver($event, lane.key)" @dragleave="onDragLeave($event, lane.key)" @drop="onDrop($event, lane.key)">
          <div :class="$style.laneHead">
            <span>{{ lane.label }}</span>
            <span class="w-faint text-xs">{{ lane.bases.length }}</span>
          </div>
          <div :class="$style.laneBody" class="w-scroll">
            <template v-for="row in laneItems(lane).slice(0, LANE_CAP)" :key="row.kind === 'base' ? row.base : `fam:${row.family.id}`">
              <div v-if="row.kind === 'family'" role="button" tabindex="0" :class="[$style.base, $style.famRow, row.bases.every(b => drag?.bases.includes(b)) && $style.dragging]" draggable="true" :data-family="row.family.id"
                :aria-expanded="famOpen(lane.key, row.family.id)" :title="`${row.family.label}: ${row.bases.length} bases. Drag to move them all; click to open and move single ones.`"
                @click="toggleFam(lane.key, row.family.id)" @keydown.enter.prevent="toggleFam(lane.key, row.family.id)" @dragstart="onDragStartSet($event, row.bases, lane.key)" @dragend="onDragEnd">
                <WFoldCaret :open="famOpen(lane.key, row.family.id)" />
                <img v-if="info(row.bases[0]).icon" :src="info(row.bases[0]).icon!" alt="" :class="$style.icon">
                <span :class="$style.baseText"><span>{{ row.family.label }}</span><span class="w-faint" style="font-size: var(--w-fs-xs, 10px);">{{ row.bases.length }} bases</span></span>
              </div>
              <button v-else v-item-tip="{ name: row.base, note: baseTitle(row.base, lane.key) }" type="button" :class="[$style.base, row.inFam && $style.famMember, picked.includes(row.base) && $style.picked, drag?.bases.includes(row.base) && $style.dragging]"
                :aria-label="baseTitle(row.base, lane.key)" :aria-pressed="picked.includes(row.base)" draggable="true" @click="pick(row.base, $event)" @dragstart="onDragStart($event, row.base, lane.key)" @dragend="onDragEnd">
                <img v-if="info(row.base).icon" :src="info(row.base).icon!" alt="" :class="$style.icon">
                <span :class="$style.baseText">
                  <span>{{ row.base }}</span>
                  <span class="w-faint" style="font-size: var(--w-fs-xs, 10px);">{{ [info(row.base).slot, info(row.base).defence].filter(Boolean).join(' · ') }}<template v-if="wasRank(row.base, lane.key)"> · was {{ wasRank(row.base, lane.key) }}</template><template v-if="!isExoticLane(lane.key) && exotics.has(row.base)"> · <span style="color: #e0b860;">exotic</span></template></span>
                </span>
              </button>
            </template>
            <span v-if="lane.bases.length > LANE_CAP" class="w-faint text-xs">+{{ lane.bases.length - LANE_CAP }} more, narrow with search</span>
          </div>
        </div>
      </div>
      <div class="w-faint text-xs">Click to pick, shift-click for a run. Drag a base, or the picked ones, onto a column to move them. A move applies to every drop tier. "was R2" marks a base moved off its default rank. Exotic: talismans, experimented and other special bases shown by their own rules, before this table; they only reach the table when those rules pass them by. Exotic, valuable: the ones worth about a divine or more. Drag between the two exotic columns to change it; Rare gear's score and text colour follow.</div>
      <div class="flex gap-1">
        <WButton size="sm" variant="ghost" :disabled="!movedCount" @click="change(x => { x.moves = {} })">Reset ranks</WButton>
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, useCssModule } from 'vue'
import { isExoticLane, moveExotics, moveWeightRanks, valuableExotics } from './weight-rank'
import { WButton, WChip, WField, WInfo, WToggle, openMenu, vItemTip } from '../ui'
import { hideTip } from '../ui/tooltip/tooltip'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import { cleanMark, DROP_TIERS, GEAR_ROWS, GEAR_TYPE, NO_TIER, QUALITY_ROWS, exoticBases, QUALITY_STEPS, RANKS, SHOW_FROM, buildBases, gearDefaults, laneOf, magicLikeRares, magicOff, markOf, qualityLookFrom, rankLists, rankSource, shiftAll, takeOver, SLOT_GROUPS, SLOT_ROWS } from './gear'
import type { GearRarity, GearRow, GearSettings, Lane, SlotGroup } from './gear'
import { DEFENCES, DEFENCE_ATTR, DEFENCE_COLOURS, KIND_GROUPS, allGearBases, baseInfo, kindIcon } from './gear-bases'
import type { BaseInfo, Defence } from './gear-bases'
import { DECORATORS, rollPile } from './gear-pile'
import type { Decorator } from './gear-pile'
import { matchItem } from './match'
import { defaultTextColour } from './drops'
import { ruleLabel } from './parse'
import LabelPreview from './LabelPreview.vue'
import { tierLabel } from './names'
import StyleEditor from './StyleEditor.vue'
import { applyStyle as applyStyleTo, readStyle } from './edits'
import type { StylePatch } from './edits'
import type { FilterAction, FilterBlock } from './parse'
import type { ItemFacts } from './item-facts'
import { clickOf, togglePick } from '../shared/picks'
import WFoldCaret from '../ui/WFoldCaret.vue'
import { canDrop, dragSet, dropMoves } from './gear-drop'
import { familyOf, foldFamilies } from './base-families'
import type { Family } from './base-families'
import type { GearMove } from './gear-drop'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  // The editor's Drop tiers tab is the table, its Base ranks tab the ranks.
  view: 'table' | 'ranks'
}>()
const emit = defineEmits<{ (e: 'open-rule', rule: { type: string, tier: string | null, base?: string, facts?: ItemFacts, block?: FilterBlock }): void }>()

const useCss = useCssModule()
const RARITIES: GearRarity[] = ['magic', 'rare']
const ROW_LABEL: Record<GearRow, string> = { build: 'Build bases', exotic: 'Exotic bases', r1: 'Rank 1', r2: 'Rank 2', r3: 'Rank 3', any: 'Unranked (trash)' }
const LANE_CAP = 80
const MOVE_TO: Array<{ lane: GearMove, label: string }> = [
  { lane: 'build', label: 'Add to Build' },
  { lane: 'unbuild', label: 'Out of Build' },
  { lane: 'r1', label: 'Rank 1' },
  { lane: 'r2', label: 'Rank 2' },
  { lane: 'r3', label: 'Rank 3' },
  { lane: 'none', label: 'Unranked' },
  { lane: 'never', label: 'Never' },
  { lane: 'exotichi', label: 'Exotic, valuable' },
  { lane: 'exotic', label: 'Exotic' }
]

const g = computed(() => props.config.presets.gear)
// The exotic lanes only take exotic bases.
const moveButtons = computed(() => MOVE_TO.filter(l => !isExoticLane(l.lane) || (picked.value.length && picked.value.every(b => exotics.value.has(b)))))

// NeverSink's tiered gear rules as they came (with your edits): read while
// the table is off, since on it they are commented out.
const source = computed(() => {
  const doc = props.store.doc.value
  return doc ? rankSource(doc) : null
})
const defaults = computed(() => {
  const doc = props.store.doc.value
  return doc && !g.value.on ? gearDefaults(doc) : null
})
const shown = computed(() => g.value.on || !defaults.value ? g.value.show : defaults.value.show)

const buildName = computed(() => props.store.buildInput.value?.buildName ?? '')
const autoBases = computed(() => props.store.buildInput.value?.rareBases ?? [])
const build = computed(() => buildBases(g.value, autoBases.value))
const buildCount = computed(() => build.value.length)
const lists = computed(() => source.value ? rankLists(source.value, g.value) : { r1: [], r2: [], r3: [], never: [] })
const movedCount = computed(() => Object.keys(g.value.moves).length)

// Takes NeverSink's numbers first, so the first change is the only change.
function change (fn: (x: GearSettings) => void) {
  const x = g.value
  const doc = props.store.doc.value
  if (doc) takeOver(x, doc)
  else x.on = true
  fn(x)
}
const quick = (fn: (x: GearSettings) => void) => change(fn)
function quickMenu (e: MouseEvent) {
  openMenu(e, [
    { label: 'Magic off', action: () => quick(magicOff) },
    { label: 'Magic like rares', action: () => quick(magicLikeRares) },
    { label: 'Only my build\'s bases', action: () => quick(onlyBuild), disabled: !buildCount.value },
    { separator: true as const },
    { label: 'Everything one tier stricter', action: () => quick(x => shiftAll(x, 1)) },
    { label: 'Everything one tier looser', action: () => quick(x => shiftAll(x, -1)) }
  ])
}

function setShow (row: GearRow, r: GearRarity, v: number) {
  change(x => { x.show[row][r] = v })
}
function setQuality (row: GearRow, v: number) {
  change(x => { x.quality.min[row] = v })
}
function setQualityOn (v: boolean) {
  change(x => { x.quality.on = v })
}
function onlyBuild (x: GearSettings) {
  for (const row of ['r1', 'r2', 'r3', 'any'] as const) {
    x.show[row] = { magic: 0, rare: 0 }
    x.slots = { ...x.slots, [row]: {} }
  }
  if (!x.show.build.rare) x.show.build.rare = 2
}

function rowSub (row: GearRow): string {
  if (row === 'build') return buildCount.value ? `${buildCount.value} from your build` : 'link a PoB build'
  if (row === 'exotic') return `${exotics.value.size} · own rules first`
  if (row === 'any') return 'every other base'
  return `${lists.value[row].length} bases`
}
function stepTitle (row: GearRow, r: GearRarity, v: number): string {
  if (!v) {
    if (row === 'build') return `${r === 'magic' ? 'Magic' : 'Rare'} build bases follow their rank`
    if (row === 'exotic') return `Only the exotic rules decide ${r} exotic bases`
    return `Never show ${r} ${ROW_LABEL[row].toLowerCase()} for its drop tier`
  }
  if (v === NO_TIER) return `Show ${r} ${ROW_LABEL[row].toLowerCase()} at every drop tier, and with no tier`
  return `Show ${r} ${ROW_LABEL[row].toLowerCase()} from drop tier ${v}`
}

// ---- Per-slot lines (a row opened into its slots) ----
const openRows = ref<GearRow[]>([])
const slotLine = (row: GearRow, sg: SlotGroup) => g.value.slots[row]?.[sg] ?? null
const slotValue = (row: GearRow, sg: SlotGroup, r: GearRarity) => slotLine(row, sg)?.[r] ?? shown.value[row][r]
const slotCount = (row: GearRow) => Object.keys(g.value.slots[row] ?? {}).length
function setSlot (row: GearRow, sg: SlotGroup, r: GearRarity | null, v: number) {
  change(x => {
    const prev = x.slots[row] ?? {}
    const own = r == null ? null : { ...(prev[sg] ?? { ...x.show[row] }), [r]: v }
    // Back to the row's own line: nothing to remember.
    const keep = own && !(own.magic === x.show[row].magic && own.rare === x.show[row].rare)
    const rowSlots = Object.fromEntries(Object.entries(prev).filter(([k]) => k !== sg))
    if (keep) rowSlots[sg] = own
    x.slots = { ...x.slots, [row]: rowSlots }
  })
}
function slotCellClass (row: GearRow, sg: SlotGroup, r: GearRarity, v: number) {
  const line = slotValue(row, sg, r)
  const lit = v !== 0 && line !== 0 && v >= line
  return [
    useCss.cell,
    useCss.slotCell,
    !slotLine(row, sg) && useCss.inherit,
    lit && (r === 'magic' ? useCss.litMagic : useCss.litRare),
    line === v && useCss.line,
    v === 0 && line === 0 && (row === 'build' ? useCss.followRank : useCss.off)
  ]
}
function slotCellText (row: GearRow, sg: SlotGroup, r: GearRarity, v: number): string {
  const line = slotValue(row, sg, r)
  if (v === 0) return line === 0 ? (row === 'build' ? 'Rank' : 'Off') : ''
  return line !== 0 && v >= line ? '✓' : ''
}

// A cell is lit when that drop tier shows; the picked one is the line.
function cellClass (row: GearRow, r: GearRarity, v: number) {
  const line = shown.value[row][r]
  const lit = v !== 0 && line !== 0 && v >= line
  return [
    useCss.cell,
    lit && (r === 'magic' ? useCss.litMagic : useCss.litRare),
    line === v && useCss.line,
    v === 0 && line === 0 && (row === 'build' || row === 'exotic' ? useCss.followRank : useCss.off)
  ]
}
function cellText (row: GearRow, r: GearRarity, v: number): string {
  const line = shown.value[row][r]
  if (v === 0) return line === 0 ? (row === 'build' ? 'Rank' : row === 'exotic' ? 'NS' : 'Off') : ''
  return line !== 0 && v >= line ? '✓' : ''
}
function qualityClass (row: GearRow, v: number) {
  const line = g.value.quality.min[row]
  return [useCss.cell, v !== 0 && line !== 0 && v >= line && useCss.litRare, line === v && useCss.line, v === 0 && line === 0 && useCss.off]
}
function qualityTitle (row: GearRow, v: number): string {
  return v ? `Show ${ROW_LABEL[row].toLowerCase()} with ${v}% quality or more` : `No over-quality rule for ${ROW_LABEL[row].toLowerCase()}`
}

const sentence = computed(() => {
  const s = shown.value
  const part = (r: GearRarity) => {
    const rows = (['exotic', 'r1', 'r2', 'r3', 'any'] as const).map(row => s[row][r] ? `${ROW_LABEL[row].toLowerCase()} ${s[row][r] === NO_TIER ? 'always' : `from tier ${s[row][r]}`}` : null).filter(Boolean)
    return rows.length ? `shows ${rows.join(', ')}.` : 'never shows.'
  }
  const build = buildCount.value && (s.build.rare || s.build.magic)
    ? `Your build's bases: rare from ${s.build.rare ? `tier ${s.build.rare}` : 'their rank'}, magic from ${s.build.magic ? `tier ${s.build.magic}` : 'their rank'}.`
    : ''
  return { rare: part('rare'), magic: part('magic'), build }
})

// ---- How much gear this shows, base by base ----
const universe = computed(() => {
  const set = new Set(allGearBases())
  for (const r of RANKS) lists.value[r].forEach(b => set.add(b))
  return [...set]
})
const slotOf = (b: string): SlotGroup | null => {
  const cls = info(b).cls
  return cls ? SLOT_GROUPS.find(sg => sg.classes.includes(cls))?.key ?? null : null
}
interface Count { n: number, byRow: Partial<Record<GearRow, string[]>> }
const counts = computed(() => {
  const s = shown.value
  const rankOf = new Map<string, GearRow>()
  for (const r of RANKS) lists.value[r].forEach(b => rankOf.set(b, r))
  const never = new Set(lists.value.never)
  const inBuild = new Set(build.value)
  const out: Record<number, Record<GearRarity, Count>> = {}
  for (const t of [...DROP_TIERS, NO_TIER]) {
    out[t] = { magic: { n: 0, byRow: {} }, rare: { n: 0, byRow: {} } }
    for (const r of RARITIES) {
      const c = out[t][r]
      for (const b of universe.value) {
        if (never.has(b)) continue
        const row = rankOf.get(b) ?? 'any'
        const sg = slotOf(b)
        const lineOf = (rw: GearRow) => (g.value.on && sg ? g.value.slots[rw]?.[sg]?.[r] : undefined) ?? s[rw][r]
        const line = lineOf(row)
        const buildLine = inBuild.has(b) ? lineOf('build') : 0
        const exLine = exotics.value.has(b) ? s.exotic[r] : 0
        const by: GearRow | null = exLine && t >= exLine ? 'exotic' : buildLine && t >= buildLine ? 'build' : line && t >= line ? row : null
        if (!by) continue
        c.n++
        ;(c.byRow[by] ??= []).push(b)
      }
    }
  }
  return out
})
const SHORT_ROW: Record<GearRow, string> = { build: 'build', exotic: 'exotic', r1: 'rank 1', r2: 'rank 2', r3: 'rank 3', any: 'unranked' }
function countText (c: Count): string {
  if (!c.n) return 'none'
  return GEAR_ROWS.filter(r => c.byRow[r]?.length).map(r => `${c.byRow[r]!.length} ${SHORT_ROW[r]}`).join(' + ')
}
// The bases behind one cell, row by row.
const picks = ref<{ t: number, r: GearRarity } | null>(null)
const openParts = ref<GearRow[]>([])
const picked2 = computed(() => {
  const p = picks.value
  if (!p) return null
  const c = counts.value[p.t]?.[p.r]
  if (!c) return null
  return {
    title: `${p.r === 'magic' ? 'Magic' : 'Rare'}, ${p.t === NO_TIER ? 'no drop tier' : `drop tier ${p.t}`}: ${c.n} of ${universe.value.length} gear bases show`,
    parts: GEAR_ROWS.filter(r => c.byRow[r]?.length).map(r => ({ row: r, bases: [...c.byRow[r]!].sort(), open: openParts.value.includes(r) }))
  }
})

// ---- Looks: samples from NeverSink's rank 1 rules with the table's look ----
const editing = ref<GearRarity | 'quality' | null>(null)
function sampleBase (r: GearRarity): string {
  return lists.value.r1[r === 'magic' ? 1 : 0] ?? 'Twilight Regalia'
}
function sampleActions (r: GearRarity, t: number): FilterAction[] {
  const block = source.value?.cells.get(`r1:${t}`)?.block
  let acts = (block?.actions ?? []).map(a => ({ key: a.key, args: [...a.args] }))
  if (g.value.look.rarityText) acts = acts.filter(a => a.key !== 'SetTextColor')
  const patch: StylePatch = g.value.look[r]
  if (!Object.keys(patch).length) return acts
  const tmp = { actions: acts } as unknown as Parameters<typeof applyStyleTo>[0]
  applyStyleTo(tmp, patch)
  return tmp.actions
}
function sampleLook (r: GearRarity): StylePatch {
  return readStyle(sampleActions(r, 5))
}
// Over-quality: the table's look for the row and drop tier, with the mark on top.
function qualityActions (row: GearRow, r: GearRarity, t: number): FilterAction[] {
  const src = source.value
  const block = src ? qualityLookFrom(src, row, t) : null
  let acts = (block?.actions ?? []).filter(a => a.key !== 'DisableDropSound').map(a => ({ key: a.key, args: [...a.args] }))
  if (g.value.look.rarityText) acts = acts.filter(a => a.key !== 'SetTextColor')
  const tmp = { actions: acts } as unknown as Parameters<typeof applyStyleTo>[0]
  if (Object.keys(g.value.look[r]).length) applyStyleTo(tmp, g.value.look[r])
  applyStyleTo(tmp, markOf(g.value))
  return tmp.actions
}
const qualitySamples = computed(() => {
  const out: Array<{ key: string, base: string, note: string, rarity: GearRarity, actions: FilterAction[] }> = []
  // The first ranked row that shows over-quality bases, then the unranked row.
  const row = (['r1', 'r2', 'r3'] as const).find(r => g.value.quality.min[r] && lists.value[r].length)
  if (row) {
    const min = g.value.quality.min[row]
    const n = row.slice(1)
    out.push({ key: row, base: lists.value[row][0], note: `rare, rank ${n}, tier 5, ${min}%+`, rarity: 'rare', actions: qualityActions(row, 'rare', 5) })
    out.push({ key: `${row}m`, base: lists.value[row][1] ?? lists.value[row][0], note: `magic, rank ${n}, tier 3, ${min}%+`, rarity: 'magic', actions: qualityActions(row, 'magic', 3) })
  }
  const any = g.value.quality.min.any
  if (any) {
    const skip = new Set([...lists.value.r1, ...lists.value.r2, ...lists.value.r3, ...lists.value.never])
    const base = universe.value.find(b => !skip.has(b) && info(b).cls === 'Body Armours') ?? 'Plate Vest'
    out.push({ key: 'any', base, note: `rare, unranked, tier 4, ${any}%+`, rarity: 'rare', actions: qualityActions('any', 'rare', 4) })
  }
  return out
})
// The editor shows the label as a sample, and only the mark's own extras:
// a switch that's off means the mark adds none.
const qualityLook = computed<StylePatch>(() => {
  const label = readStyle(qualitySamples.value[0]?.actions ?? [])
  const mark = markOf(g.value)
  return { fontSize: label.fontSize, text: label.text, background: label.background, border: mark.border ?? null, sound: mark.sound, effect: mark.effect, icon: mark.icon }
})

// ---- Test drops: a pile of gear through the filter as built ----
const seed = ref(1)
const decos = ref<Decorator[]>(['influenced', 'fractured', 'corrupted'])
const pile = computed(() => {
  const doc = props.store.doc.value
  if (!doc) return []
  const ranked = new Set([...lists.value.r1, ...lists.value.r2, ...lists.value.r3])
  const drops = rollPile({
    rows: [
      { row: 'build', bases: build.value, weight: 2 },
      { row: 'r1', bases: lists.value.r1, weight: 3 },
      { row: 'r2', bases: lists.value.r2, weight: 3 },
      { row: 'r3', bases: lists.value.r3, weight: 2 },
      { row: 'any', bases: universe.value.filter(b => !ranked.has(b) && !lists.value.never.includes(b)), weight: 2 }
    ],
    decorators: decos.value,
    count: 36,
    seed: seed.value
  })
  return drops.map(d => {
    const m = matchItem(doc, d.facts, { brief: true })
    const rule = m.final?.block
    const hidden = m.visibility === 'Hide'
    const by = !rule
      ? 'no rule matched'
      : rule.type === GEAR_TYPE
        ? 'your Gear table'
        : ruleLabel(rule.type, rule.tier)
    return {
      id: d.id,
      label: d.facts.baseType!,
      rarity: d.facts.rarity,
      tier: d.tier,
      row: d.row,
      tags: d.tags,
      actions: m.actions,
      visibility: m.visibility,
      colour: defaultTextColour(d.facts),
      why: `${hidden ? 'Hidden' : 'Shown'} by ${by}`,
      gear: rule?.type === GEAR_TYPE,
      rule: rule?.type ? { type: rule.type, tier: rule.tier, base: d.facts.baseType, facts: d.facts, block: rule } : null,
      title: `${d.facts.rarity} ${d.facts.baseType}, item level ${d.facts.itemLevel}`
    }
  })
})
// A drop's rule: the table's own look here, anything else in Rules.
const looksEl = ref<HTMLElement | null>(null)
const qualityEl = ref<HTMLElement | null>(null)
function openDropRule (d: { gear: boolean, rarity?: string, rule: { type: string, tier: string | null, base?: string } | null }) {
  if (d.gear && d.rule?.tier?.startsWith('quality-')) {
    editing.value = 'quality'
    qualityEl.value?.scrollIntoView({ behavior: 'smooth', block: 'start' })
    return
  }
  if (d.gear) {
    editing.value = d.rarity === 'Magic' ? 'magic' : 'rare'
    looksEl.value?.scrollIntoView({ behavior: 'smooth', block: 'start' })
    return
  }
  if (d.rule) emit('open-rule', d.rule)
}
const pileShown = computed(() => pile.value.filter(d => d.visibility !== 'Hide').length)
const pileGroups = computed(() => [
  { key: 'shown', label: 'Shown', drops: pile.value.filter(d => d.visibility !== 'Hide') },
  { key: 'hidden', label: 'Hidden', drops: pile.value.filter(d => d.visibility === 'Hide') }
])

// ---- Base ranks ----
const search = ref('')
const kinds = ref<string[]>([])
function toggleGroup (cats: string[]) {
  const all = cats.every(c => kinds.value.includes(c))
  kinds.value = all ? kinds.value.filter(c => !cats.includes(c)) : [...new Set([...kinds.value, ...cats])]
}
function clearFilters () {
  kinds.value = []
  defences.value = []
  search.value = ''
  minLevel.value = 0
}
const kindCounts = computed(() => {
  const m = new Map<string, number>()
  for (const b of universe.value) { const c = info(b).category; if (c) m.set(c, (m.get(c) ?? 0) + 1) }
  return m
})
const kindCount = (cat: string) => kindCounts.value.get(cat) ?? 0
const defences = ref<Defence[]>([])
const ARMOUR_CATS = new Set(KIND_GROUPS.find(g => g.label === 'Armour')?.kinds.map(k => k.category) ?? [])
const minLevel = ref(0)
const picked = ref<string[]>([])
let lastPick: string | null = null

const info = (b: string): BaseInfo => baseInfo(b)
function toggle<T> (list: T[], v: T) {
  const i = list.indexOf(v)
  if (i >= 0) list.splice(i, 1)
  else list.push(v)
}
function visible (b: string): boolean {
  const i = info(b)
  if (search.value.trim() && !b.toLowerCase().includes(search.value.trim().toLowerCase())) return false
  if (kinds.value.length && (!i.category || !kinds.value.includes(i.category))) return false
  // Defence picks narrow armour only: weapons and jewellery keep showing.
  if (defences.value.length && ARMOUR_CATS.has(i.category ?? '') && (!i.defence || !defences.value.includes(i.defence))) return false
  if (minLevel.value > 0 && (i.dropLevel ?? 0) < minLevel.value) return false
  return true
}
const exotics = computed(() => props.store.doc.value ? exoticBases(props.store.doc.value) : new Map<string, string[]>())
const lanes = computed(() => {
  const ranked = new Set([...lists.value.r1, ...lists.value.r2, ...lists.value.r3, ...lists.value.never])
  const unranked = universe.value.filter(b => !ranked.has(b) && !exotics.value.has(b))
  const exotic = [...exotics.value.keys()].filter(b => !ranked.has(b) && info(b).slot).sort()
  const doc = props.store.doc.value
  const hi = doc ? valuableExotics(doc, props.config.presets.weights.ranks, exotic) : new Set<string>()
  const lane = (key: string, label: string, bases: string[]) => ({ key, label, bases: bases.filter(visible) })
  return [
    lane('build', 'Build', build.value),
    lane('r1', 'Rank 1', lists.value.r1),
    lane('r2', 'Rank 2', lists.value.r2),
    lane('r3', 'Rank 3', lists.value.r3),
    lane('exotichi', 'Exotic, valuable', exotic.filter(b => hi.has(b))),
    lane('exotic', 'Exotic', exotic.filter(b => !hi.has(b))),
    lane('none', 'Unranked (trash)', unranked),
    lane('never', 'Never', lists.value.never)
  ]
})
// Shift counts its run within the one lane holding both (shared/picks).
function pick (b: string, e: MouseEvent) {
  const lane = lastPick ? lanes.value.find(l => l.bases.includes(b) && l.bases.includes(lastPick!)) : undefined
  picked.value = togglePick(lane?.bases ?? [], picked.value, b, clickOf(e), lastPick)
  lastPick = b
}
function wasRank (b: string, lane: string): string {
  if (lane === 'build' || !g.value.moves[b] || !source.value) return ''
  const orig = RANKS.find(r => source.value!.ranks[r].includes(b))
  return orig ? `R${orig.slice(1)}` : ''
}
function baseTitle (b: string, lane: string): string {
  const i = info(b)
  const parts = [b, i.slot, i.defence && `${i.defence} (${DEFENCE_ATTR[i.defence]})`, i.dropLevel != null ? `drop level ${i.dropLevel}` : null]
  const was = wasRank(b, lane)
  if (was) parts.push(`Default: ${was}`)
  const ex = exotics.value.get(b)
  if (ex) parts.push(`The Exotic bases rules show it first (${ex.map(tierLabel).join(', ')}); change those under Rules`)
  return parts.filter(Boolean).join(' · ')
}
function moveTo (lane: GearMove) {
  const bases = [...picked.value]
  change(x => { applyMove(x, lane, bases) })
  picked.value = []
  lastPick = null
}
function applyMove (x: GearSettings, lane: GearMove, bases: string[]) {
  if (isExoticLane(lane)) {
    moveExotics(props.store, props.config, bases.filter(b => exotics.value.has(b)), lane)
    return
  }
  if (lane === 'build') {
    x.build.removed = x.build.removed.filter(b => !bases.includes(b))
    // Out of Never, or the build lane would drop it again.
    x.moves = Object.fromEntries(Object.entries(x.moves).filter(([b, l]) => !(l === 'never' && bases.includes(b))))
    x.build.extra = [...new Set([...x.build.extra, ...bases.filter(b => !autoBases.value.includes(b))])]
    return
  }
  if (lane === 'unbuild') {
    x.build.extra = x.build.extra.filter(b => !bases.includes(b))
    x.build.removed = [...new Set([...x.build.removed, ...bases.filter(b => autoBases.value.includes(b))])]
    return
  }
  const moves: Record<string, Lane> = Object.fromEntries(Object.entries(x.moves).filter(([b]) => !bases.includes(b)))
  for (const b of bases) {
    // Back where NeverSink had it: no move to remember.
    const orig = source.value ? laneOf(source.value, { ...x, moves: {} }, b) : 'none'
    if (orig !== lane) moves[b] = lane
  }
  x.moves = moves
  moveWeightRanks(props.store, props.config, bases, lane)
}

// Drag a base, or the picked set it's in, onto another column.
const drag = ref<{ bases: string[], from: string } | null>(null)
const dropOver = ref<string | null>(null)
// Families fold in each column (Guy, 2026-11-28); open ones per column.
const openFams = ref<Set<string>>(new Set())
const famOpen = (lane: string, fam: string) => openFams.value.has(`${lane}:${fam}`)
function toggleFam (lane: string, fam: string) {
  const k = `${lane}:${fam}`
  const next = new Set(openFams.value)
  if (!next.delete(k)) next.add(k)
  openFams.value = next
}
// A column's cards: families folded, an open one followed by its bases.
type LaneItem = { kind: 'base', base: string, inFam: boolean } | { kind: 'family', family: Family, bases: string[] }
function laneItems (lane: { key: string, bases: string[] }): LaneItem[] {
  return foldFamilies(lane.bases, b => familyOf(b, info(b).icon)).flatMap((r): LaneItem[] => r.kind === 'base'
    ? [{ kind: 'base', base: r.base, inFam: false }]
    : [r, ...(famOpen(lane.key, r.family.id) ? r.bases.map(base => ({ kind: 'base' as const, base, inFam: true })) : [])])
}
function onDragStart (e: DragEvent, b: string, from: string) {
  onDragStartSet(e, dragSet(picked.value, b), from)
}
function onDragStartSet (e: DragEvent, bases: string[], from: string) {
  hideTip()
  drag.value = { bases, from }
  if (!e.dataTransfer) return
  e.dataTransfer.effectAllowed = 'move'
  // Not text/plain: dropped on a text box it would type the names in.
  e.dataTransfer.setData('application/x-woke-bases', bases.join('\n'))
  if (bases.length > 1) {
    // A count, not the one card under the pointer.
    const ghost = document.createElement('div')
    ghost.textContent = `${bases.length} bases`
    ghost.className = useCss.dragGhost
    document.body.appendChild(ghost)
    e.dataTransfer.setDragImage(ghost, 12, 12)
    setTimeout(() => { ghost.remove() }, 0)
  }
}
function onDragEnd () {
  drag.value = null
  dropOver.value = null
}
function onDragOver (e: DragEvent, to: string) {
  if (!drag.value || !canDrop(drag.value.from, to)) return
  e.preventDefault()
  if (e.dataTransfer) e.dataTransfer.dropEffect = 'move'
  dropOver.value = to
}
function onDragLeave (e: DragEvent, to: string) {
  const into = e.relatedTarget as Node | null
  if (into && (e.currentTarget as HTMLElement).contains(into)) return
  if (dropOver.value === to) dropOver.value = null
}
function onDrop (e: DragEvent, to: string) {
  const d = drag.value
  onDragEnd()
  if (!d) return
  const moves = dropMoves(d.from, to)
  if (!moves.length) return
  e.preventDefault()
  change(x => { for (const m of moves) applyMove(x, m, d.bases) })
  picked.value = picked.value.filter(b => !d.bases.includes(b))
  lastPick = null
}
function laneDragClass (key: string): string[] {
  if (!drag.value) return []
  if (dropOver.value === key) return [useCss.laneOver]
  return canDrop(drag.value.from, key) ? [useCss.laneCan] : key === drag.value.from ? [] : [useCss.laneNo]
}

// Armour your build doesn't wear (by defence) and weapons it doesn't use.
const offBuild = computed(() => {
  const own = build.value.map(info)
  const wears = new Set(own.filter(i => i.defence).map(i => i.defence))
  const weapons = new Set(own.filter(i => i.slot && ['1H', '2H', 'Caster', 'Bow'].includes(i.slot)).map(i => i.slot))
  if (!wears.size && !weapons.size) return []
  return universe.value.filter(b => {
    if (lists.value.never.includes(b) || build.value.includes(b)) return false
    const i = info(b)
    if (wears.size && i.defence && !wears.has(i.defence)) return true
    if (weapons.size && i.slot && ['1H', '2H', 'Caster', 'Bow'].includes(i.slot) && !weapons.has(i.slot)) return true
    return false
  })
})
function neverOffBuild () {
  const bases = offBuild.value
  change(x => { for (const b of bases) x.moves[b] = 'never' })
}

// Your own base ranks from Rare gear's test drops (flasks and tinctures have their own pages).
const isGearRank = (n: string) => !/ (Flask|Tincture)$/.test(n)
const OWN_RANK_TEXT: Record<string, string> = { x1: 'X1', x2: 'X2', r1: 'Rank 1', r2: 'Rank 2', r3: 'Rank 3', r0: 'Rank –', rj: "Don't care" }
const ownRanks = computed(() => Object.entries(props.config.presets.weights.ranks ?? {}).filter(([n]) => isGearRank(n)).map(([name, to]) => ({ name, to: to as string })).sort((x, y) => x.name.localeCompare(y.name)))
function dropOwnRank (name: string) {
  props.config.presets.weights.ranks = Object.fromEntries(Object.entries(props.config.presets.weights.ranks).filter(([n]) => n !== name))
}
</script>

<style module>
.ownRanks { display: flex; flex-wrap: wrap; align-items: center; gap: 4px; margin-bottom: 6px; }
.ownRank { display: inline-flex; align-items: center; gap: 4px; font-size: calc(11px * var(--w-text-scale, 1)); background: var(--w-panel-2); border-radius: var(--w-r-sm); padding: 0 2px 0 6px; }
.ownRank button, .ownReset { padding: 0 3px; border: 0; background: none; cursor: pointer; color: var(--w-faint); font-size: calc(11px * var(--w-text-scale, 1)); }
.ownRank button:hover, .ownReset:hover { color: var(--w-text); }
.wrap {
  max-height: min(40rem, calc(76vh / var(--w-ui-scale, 1)));
  /* Fills the window once it's resized (WPanel's data-w-sized). */
  flex: 1 1 auto;
  min-height: 0;
  padding: 8px var(--w-pad) 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
:global([data-w-sized]) .wrap { max-height: none; }
.over { margin: 0; padding: 4px 8px; border-left: 2px solid var(--w-accent); }
.card {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 8px 10px;
  background: var(--w-panel-2);
  border-radius: var(--w-r-sm);
}
.grid {
  display: grid;
  grid-template-columns: minmax(9rem, 12rem) repeat(6, 2.6rem) 1.2rem repeat(6, 2.6rem);
  gap: 4px 3px;
  align-items: center;
  justify-content: start;
}
.qgrid {
  display: grid;
  grid-template-columns: minmax(9rem, 12rem) repeat(5, 2.6rem);
  gap: 4px 3px;
  align-items: center;
  justify-content: start;
}
.pgrid {
  display: grid;
  grid-template-columns: minmax(9rem, 12rem) repeat(2, minmax(10rem, 16rem));
  gap: 4px 8px;
  align-items: center;
  justify-content: start;
}
.expand {
  width: 1.1rem;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--w-text-dim);
  cursor: pointer;
}
.slotDot { color: #e0b860; font-size: 0.6em; }
.slotHead {
  display: flex;
  align-items: center;
  gap: 4px;
  padding-left: 1.4rem;
  font-size: var(--w-fs-xs, 12px);
  color: var(--w-text-dim);
}
.slotReset {
  border: 0;
  background: transparent;
  color: var(--w-text-dim);
  cursor: pointer;
}
.slotCell { height: 1.6rem; }
.inherit { opacity: 0.45; }
.groupHead {
  font-size: var(--w-fs-sm, 13px);
  font-weight: 600;
  text-align: center;
  border-bottom: 1px solid var(--w-border);
  padding-bottom: 2px;
}
.stepHead {
  font-size: var(--w-fs-xs, 11px);
  color: var(--w-text-dim);
  text-align: center;
}
.rowHead {
  display: flex;
  flex-direction: column;
  line-height: 1.15;
}
.cell {
  height: 2rem;
  font-size: var(--w-fs-xs, 12px);
  border-radius: 2px;
  border: 1px solid var(--w-border);
  background: rgb(0 0 0 / 25%);
  color: var(--w-text-dim);
  cursor: pointer;
}
.cell:hover:not(:disabled) { border-color: var(--w-text-dim); color: var(--w-text); }
.cell:disabled { opacity: 0.35; cursor: default; }
.litMagic { background: rgb(136 136 255 / 30%); border-color: rgb(136 136 255 / 50%); color: #d0d0ff; }
.litRare { background: rgb(232 210 74 / 26%); border-color: rgb(232 210 74 / 45%); color: #fff2a0; }
.line { box-shadow: inset 0 0 0 2px currentColor; }
.off { background: rgb(200 60 50 / 22%); border-color: rgb(200 60 50 / 50%); color: #f0a090; }
.followRank { background: rgb(255 255 255 / 8%); color: var(--w-text); }
.sentence {
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-size: var(--w-fs-xs, 12px);
  color: var(--w-text-dim);
}
.bar {
  position: relative;
  display: block;
  width: 100%;
  padding: 0;
  text-align: left;
  color: var(--w-text);
  cursor: pointer;
  background: transparent;
  height: 1.5rem;
  border-radius: var(--w-r-sm);
  border: 1px solid var(--w-border);
  overflow: hidden;
  font-size: var(--w-fs-xs, 12px);
}
.fill {
  position: absolute;
  inset: 0 auto 0 0;
}
.barPicked { outline: 2px solid var(--w-text-dim); }
.baseList {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 8px;
  border-radius: var(--w-r-sm);
  background: rgb(0 0 0 / 25%);
  max-height: 22rem;
  overflow-y: auto;
}
.baseChip {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  padding: 2px 6px 2px 2px;
  font-size: var(--w-fs-xs, 11px);
  border-radius: var(--w-r-sm);
  background: var(--w-panel);
}
.chipIcon { width: 18px; height: 18px; object-fit: contain; }
.fillMagic { background: rgb(136 136 255 / 28%); }
.fillRare { background: rgb(232 210 74 / 24%); }
.barText {
  position: relative;
  padding: 0 6px;
  line-height: calc(1.5rem * var(--w-text-user, 1));
}
.looks {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}
.lookCol {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}
.pileHead {
  font-size: var(--w-fs-xs, 12px);
  color: var(--w-text-dim);
  text-transform: uppercase;
  letter-spacing: 0.06em;
}
.ground {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(11rem, 1fr));
  gap: 6px;
  padding: 8px;
  border-radius: var(--w-r-sm);
  background: #0c0b09;
}
.drop {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 2px;
  padding: 6px;
  border-radius: var(--w-r-sm);
  background: rgb(255 255 255 / 3%);
  min-width: 0;
}
.hiddenDrop > :first-child { opacity: 0.4; }
.dropWhat { font-size: var(--w-fs-xs, 12px); }
.dropTags { font-size: var(--w-fs-xs, 11px); color: #e0b860; }
.dropWhy {
  font-size: var(--w-fs-xs, 11px);
  color: var(--w-text-dim);
  text-align: left;
  background: transparent;
  border: 0;
  padding: 0;
  cursor: pointer;
}
.dropWhy:hover { color: #f3d48a; text-decoration: underline; }
.dropWhy i { font-size: 0.8em; opacity: 0.7; }
.kinds {
  display: flex;
  flex-wrap: wrap;
  gap: 6px 14px;
}
.kindGroup {
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.kindGroupHead {
  align-self: flex-start;
  font-size: var(--w-fs-xs, 11px);
  text-transform: uppercase;
  letter-spacing: 0.06em;
  color: var(--w-text-dim);
  background: transparent;
  border: 0;
  padding: 0;
  cursor: pointer;
}
.kind {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  height: 1.9rem;
  padding: 0 7px 0 3px;
  font-size: var(--w-fs-xs, 12px);
  border-radius: var(--w-r-sm);
  border: 1px solid var(--w-border);
  background: rgb(0 0 0 / 20%);
  color: var(--w-text-dim);
  cursor: pointer;
}
.kind:hover { color: var(--w-text); border-color: var(--w-text-dim); }
.kindOn { border-color: #e0b860; background: rgb(224 184 96 / 16%); color: #f3d48a; }
.kindIcon { width: 22px; height: 22px; object-fit: contain; }
.defDot { width: 9px; height: 9px; border-radius: 50%; margin-left: 3px; }
.selBar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px;
  padding: 6px 8px;
  border-radius: var(--w-r-sm);
  background: var(--w-panel-2);
  border: 1px solid var(--w-accent, #e0b860);
}
.lanes {
  display: grid;
  grid-template-columns: repeat(8, minmax(0, 1fr));
  gap: 6px;
}
.lane {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
  padding: 6px;
  border-radius: var(--w-r-sm);
  background: var(--w-panel-2);
}
.buildLane { outline: 1px solid var(--w-accent, #e0b860); }
.laneHead {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  font-size: var(--w-fs-xs, 12px);
  font-weight: 600;
}
.laneBody {
  display: flex;
  flex-direction: column;
  gap: 3px;
  max-height: 22rem;
}
.base {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 3px 4px;
  text-align: left;
  font-size: var(--w-fs-xs, 11px);
  border-radius: var(--w-r-sm);
  border: 1px solid transparent;
  background: var(--w-panel);
  color: var(--w-text);
  cursor: pointer;
}
.base:hover { border-color: var(--w-border); }
.picked { border-color: var(--w-accent, #e0b860); background: rgb(224 184 96 / 14%); }
.dragging { opacity: 0.45; }
.famRow { border-color: var(--w-line); background: var(--w-panel-2); }
.famRow:focus-visible { outline: 2px solid var(--w-accent, #e0b860); }
.famMember { margin-left: 10px; }
.laneCan { outline: 1px dashed rgb(224 184 96 / 55%); }
.laneOver { outline: 2px solid var(--w-accent, #e0b860); background: rgb(224 184 96 / 12%); }
.laneNo { opacity: 0.5; }
.dragGhost {
  position: fixed;
  top: -100px;
  left: 0;
  padding: 3px 8px;
  border: 1px solid var(--w-accent, #e0b860);
  border-radius: var(--w-r-sm);
  background: var(--w-panel, #1a1714);
  color: var(--w-text, #e8dcc0);
  font-size: var(--w-fs-xs);
}
.icon {
  width: 22px;
  height: 22px;
  object-fit: contain;
  flex: none;
}
.baseText {
  display: flex;
  flex-direction: column;
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}
</style>
