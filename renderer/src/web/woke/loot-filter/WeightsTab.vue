<template>
  <!-- The Gear page (Guy's S5, 2026-11-30): one screen. Strictness and the
       score ruler on top, the marks as cards under it, the marks that compete
       in one "Best one counts" box, and the test drops in a side panel that
       opens over the cards from the right edge. -->
  <div :class="$style.wrap" @paste="onPaste">
    <div :class="$style.top">
      <WToggle v-model="w.on" :title="w.on ? 'Weights decide endgame gear' : 'Off: NeverSink decides'" aria-label="Weights decide endgame gear" />
      <WInfo :text="infoText" />
      <!-- One Strictness (Guy's A, 2026-11-29): the same slider as All loot; the Gear line follows it, and a dragged line is a bias over it. -->
      <span :class="$style.strict" data-gear-strictness data-goto-spot="gear-strictness">
        <StrictnessSlider :store="store" :config="config" />
        <span :class="$style.bias" data-gear-line-bias :title="`The line is ${pointsText(needPoints)} at ${LEVEL_NAMES[lineLevel]}: where Strictness puts it${lineBias ? `, ${pointsText(lineBias)} from dragging it` : ''}. Strictness still moves it.`">as Strictness{{ lineBias ? ` ${pointsText(lineBias)}` : '' }}</span>
        <button v-if="lineBias" type="button" :class="$style.ib" aria-label="Gear line back to where Strictness puts it" title="Gear line back to where Strictness puts it" @click="w.need = GEAR_NEED_DEFAULT; w.lineV = 1"><i class="fas fa-rotate-left" /></button>
      </span>
      <span class="flex-1" />
      <button type="button" :class="[$style.ib, { [$style.on]: panel === 'looks' }]" :aria-pressed="panel === 'looks'" aria-label="Looks" :title="`Looks: ${lookSummary}`" @click="panel = panel === 'looks' ? 'score' : 'looks'"><i class="fas fa-palette" /></button>
      <button type="button" :class="[$style.ib, { [$style.on]: panel === 'legend' }]" :aria-pressed="panel === 'legend'" aria-label="Legend" title="Legend: every look a rare can get, and which edge wins" data-goto-spot="rare-legend" @click="panel = panel === 'legend' ? 'score' : 'legend'"><i class="fas fa-book-open" /></button>
      <button v-if="changed" type="button" :class="$style.ib" aria-label="Defaults" title="Back to the defaults" @click="reset"><i class="fas fa-rotate-left" /></button>
    </div>

    <GearScoreRuler :starts="rulerStarts" :names="RULER_NAMES" :colours="STEP_CSS" :shares="pileShares" :titles="handleTitles" @set="setHandle" @preview="previewHandle" />

    <div :class="$style.stage">
      <div :class="$style.body">
      <!-- Looks: the first one an item has wins; size, sound and beam follow the score. -->
      <div v-if="panel === 'looks'" :class="$style.looks" data-gear-looks>
        <div v-for="ch in LOOK_CHANNELS" :key="ch.key" :class="[$style.lookLine, { [$style.lookOver]: dragOver === ch.key }]" :title="ch.job"
          @dragover.prevent="dragOver = ch.key" @dragleave="dragOver === ch.key && (dragOver = null)" @drop.prevent="dropLook(ch.key, null)">
          <b :class="$style.lookName">{{ ch.label }}</b>
          <span :class="$style.lookChips">
            <span v-for="(k, i) in w.look[ch.key]" v-show="lookInGame(k)" :key="k" :class="[$style.lookChip, { [$style.lookDead]: deadLook(ch.key, i) }]" draggable="true" :title="lookTitle(ch.key, k, i)"
              @dragstart="dragKey = k" @dragend="dragKey = null; dragOver = null" @drop.prevent.stop="dropLook(ch.key, i)">
              <span class="w-faint">{{ i + 1 }}</span><span :class="$style.lookSw" :style="{ background: LOOK_SWATCH[k] }" />{{ LOOK_LABEL[k] }}
              <button type="button" :class="$style.chipX" :aria-label="`Stop using ${LOOK_LABEL[k]} for ${ch.label.toLowerCase()}`" @click="unuseLook(k)"><i class="fas fa-xmark" /></button>
            </span>
            <span :class="$style.addWrap">
              <button v-if="lookList('unused').length" type="button" :class="[$style.lookChip, $style.lookAdd]" :aria-expanded="addTo === ch.key" :title="`Add to ${ch.label.toLowerCase()}`" @click="addTo = addTo === ch.key ? null : ch.key">+</button>
              <span v-if="addTo === ch.key" :class="$style.addMenu">
                <button v-for="k in lookList('unused')" :key="k" type="button" @click="addLook(ch.key, k)"><span :class="$style.lookSw" :style="{ background: LOOK_SWATCH[k] }" />{{ LOOK_LABEL[k] }}</button>
              </span>
            </span>
          </span>
        </div>
      </div>
      <RareLegend v-else-if="panel === 'legend'" :look="w.look" :bases="bases" :swatch="LOOK_SWATCH" />

      <!-- Guy 2026-11-30: the sections on top, every mark that competes in one box under them. -->
      <div v-else :class="$style.cards">
        <div :class="$style.top4">
          <div :class="$style.col">
            <div :class="$style.card">
              <h4 :class="$style.head" title="How good the base is. Set a base's rank in Base ranks, or on a test drop."><i class="fas fa-shield-halved" /> Base rank
                <button v-if="ownRanks.length" type="button" :class="$style.count" :title="`Ranks you set: ${ownRanks.map(r => `${r.name} ${RANK_TEXT[r.from]} → ${RANK_TEXT[r.to]}`).join(', ')}. Click to see them in Base ranks.`" data-weights-own-ranks @click="emit('open-ranks')"><i class="fas fa-user" /> {{ ownRanks.length }}</button>
              </h4>
              <ScoreRow v-for="r in rowsOf('rank')" :key="r.key" v-bind="rowProps(r)" @set="p => setPts(r.key, p)" @pin="togglePin(r.key)" @toggle="toggleOff(r.key)" @clear="clearPts(r.key)" />
            </div>
            <div :class="$style.card">
              <h4 :class="$style.head"><WIcon item="Regal Orb" size="sm" /> Rarity</h4>
              <ScoreRow v-for="r in rowsOf('rarity')" :key="r.key" v-bind="rowProps(r)" @set="p => setPts(r.key, p)" @pin="togglePin(r.key)" @toggle="toggleOff(r.key)" @clear="clearPts(r.key)" />
            </div>
          </div>
          <div :class="$style.col">
            <div :class="$style.card">
              <h4 :class="$style.head"><WIcon item="Orb of Alchemy" size="sm" /> Item level</h4>
              <ScoreRow v-for="r in rowsOf('ilvl')" :key="r.key" v-bind="rowProps(r)" @set="p => setPts(r.key, p)" @pin="togglePin(r.key)" @toggle="toggleOff(r.key)" @clear="clearPts(r.key)" />
            </div>
            <div :class="$style.card">
              <h4 :class="$style.head"><i class="fas fa-table-cells-large" /> Size and age</h4>
              <ScoreRow v-for="r in rowsOf('size')" :key="r.key" v-bind="rowProps(r)" @set="p => setPts(r.key, p)" @pin="togglePin(r.key)" @toggle="toggleOff(r.key)" @clear="clearPts(r.key)" />
            </div>
          </div>
          <div :class="$style.col">
            <div :class="$style.card">
              <h4 :class="$style.head" title="NeverSink's tier for the base and item level"><WIcon item="Chaos Orb" size="sm" /> Drop tier</h4>
              <div :class="$style.tierGrid">
                <span />
                <span v-for="n in 5" :key="n" :class="$style.tierHead" :title="n === 1 ? 'No drop tier: the label shows no tier' : `Tier ${n}`">{{ n === 1 ? 'None' : `T${n}` }}</span>
                <template v-for="tr in TIER_ROWS" :key="tr.label">
                  <span :class="$style.tierLabel" :style="{ color: tr.colour }">{{ tr.label }}</span>
                  <span v-for="k in tr.keys" :key="k" :class="[$style.tierCell, { [$style.neg]: ptsOf(k) < 0, [$style.zero]: Math.round(ptsOf(k)) === 0 }]" :title="`${tr.label}, ${WEIGHT_LABEL[k]}`">
                    <ClickNum :value="Math.round(ptsOf(k))" signed clearable :step="1" :label="`Points for ${tr.label} ${WEIGHT_LABEL[k]}`" @set="n => setPts(k, n)" @clear="clearPts(k)" />
                  </span>
                </template>
              </div>
            </div>
            <div :class="$style.card">
              <h4 :class="$style.head"><WIcon item="Vaal Orb" size="sm" /> Corruption</h4>
              <ScoreRow v-for="r in CORR_ROWS" :key="r.key" v-bind="rowProps(r)" @set="p => setPts(r.key, p)" @pin="togglePin(r.key)" @toggle="toggleOff(r.key)" @clear="clearPts(r.key)" />
            </div>
          </div>
          <div :class="$style.col">
            <div v-if="!POE2" :class="$style.card" data-goto-spot="id-mods">
              <h4 :class="$style.head" title="Mods from Price check's list of valuable mods. Great: a top 5 mod at tier 1. Good: tier 2, or another at tier 1. Fair: one tier lower." data-weights-id-note><WIcon item="Scroll of Wisdom" size="sm" /> Identified mods</h4>
              <ScoreRow v-for="r in rowsOf('idmods')" :key="r.key" v-bind="rowProps(r)" @set="p => setPts(r.key, p)" @pin="togglePin(r.key)" @toggle="toggleOff(r.key)" @clear="clearPts(r.key)" />
            </div>
            <div v-if="CASES.kinds.length" :class="$style.card" data-gear-cases="kinds">
              <h4 :class="$style.head" title="Not rare gear: their points are their whole score"><WIcon item="Thief's Trinket" size="sm" /> Item kinds</h4>
              <ScoreRow v-for="c in CASES.kinds" :key="c.name" v-bind="caseProps(c)" @set="p => setCase(c.name, p)" @pin="toggleCase('caseAlways', c.name)" @toggle="toggleCase('caseOff', c.name)"><span :title="c.name">{{ c.short }}</span></ScoreRow>
            </div>
          </div>
        </div>

        <!-- The marks compete: a drop with several scores only its biggest, and none on corrupted or mirrored gear. -->
        <div :class="$style.marks" data-gear-marks>
          <div :class="$style.marksHead" title="A drop with several of these scores only its biggest. None count on corrupted or mirrored gear."><i class="fas fa-star" /> Best one counts</div>
          <div :class="$style.col">
            <div v-if="SPECIAL_ROWS.length" :class="$style.card" data-goto-spot="gear-special">
              <h4 :class="$style.head"><WIcon item="Fracturing Orb" size="sm" /> Special</h4>
              <ScoreRow v-for="r in SPECIAL_ROWS" :key="r.key" v-bind="rowProps(r)" @set="p => setPts(r.key, p)" @pin="togglePin(r.key)" @toggle="toggleOff(r.key)" @clear="clearPts(r.key)" />
            </div>
            <div :class="$style.card" data-gear-quality>
              <h4 :class="$style.head" title="Points for each % of quality over 20: in order, each at least the one before. Empty a box for the one before's value."><WIcon item="Blacksmith's Whetstone" size="sm" /> Quality</h4>
              <div :class="[$style.tierGrid, $style.qualGrid]">
                <span v-for="k in QUAL_KEYS" :key="k" :class="$style.tierHead">{{ WEIGHT_LABEL[k].replace('%', '') }}</span>
                <span v-for="k in QUAL_KEYS" :key="k + 'v'" :class="[$style.tierCell, { [$style.neg]: ptsOf(k) < 0, [$style.zero]: Math.round(ptsOf(k)) === 0 }]" :title="`Quality ${WEIGHT_LABEL[k]}`">
                  <ClickNum :value="Math.round(ptsOf(k))" signed clearable :step="1" :label="`Points for quality ${WEIGHT_LABEL[k]}`" @set="n => setPts(k, n)" @clear="clearPts(k)" />
                </span>
              </div>
            </div>
          </div>
          <div v-if="!POE2" :class="$style.col">
            <div :class="$style.card">
              <h4 :class="$style.head"><WIcon item="Orb of Fusing" size="sm" /> Sockets</h4>
              <ScoreRow v-for="r in rowsOf('links')" :key="r.key" v-bind="rowProps(r)" @set="p => setPts(r.key, p)" @pin="togglePin(r.key)" @toggle="toggleOff(r.key)" @clear="clearPts(r.key)" />
            </div>
            <div :class="[$style.card, $style.legacy]">
              <h4 :class="$style.head" title="Marks from past leagues: still scored when one drops"><WIcon item="Simulacrum Splinter" size="sm" /> Legacy</h4>
              <ScoreRow v-for="r in LEGACY_ROWS" :key="r.key" v-bind="rowProps(r)" @set="p => setPts(r.key, p)" @pin="togglePin(r.key)" @toggle="toggleOff(r.key)" @clear="clearPts(r.key)" />
              <ScoreRow v-for="c in CASES.legacy" :key="c.name" v-bind="caseProps(c)" @set="p => setCase(c.name, p)" @pin="toggleCase('caseAlways', c.name)" @toggle="toggleCase('caseOff', c.name)"><span :title="c.name">{{ c.short }}</span></ScoreRow>
            </div>
          </div>
          <div v-if="!POE2" :class="$style.col">
            <!-- Special gear's rows, as points on this line (Guy's S5): off has no rule, the pin always shows. -->
            <!-- League mods as three cards (Guy 2026-12-01: pack tighter). -->
            <div :class="$style.card" data-gear-cases="league" data-goto-spot="loot-special">
              <h4 :class="$style.head" title="Veiled mods" style="color: #00f0be"><WIcon :src="LEAGUE_ART.veiled" size="sm" title="Veiled" /> Veiled</h4>
              <ScoreRow v-for="c in CASES.veiled" :key="c.name" v-bind="caseProps(c)" @set="p => setCase(c.name, p)" @pin="toggleCase('caseAlways', c.name)" @toggle="toggleCase('caseOff', c.name)"><span :title="c.name">{{ c.short }}</span></ScoreRow>
            </div>
            <div :class="$style.card" data-gear-cases="temple">
              <h4 :class="$style.head" title="Temple mods"><WIcon :src="LEAGUE_ART.temple" size="sm" title="Temple" /> Temple</h4>
              <ScoreRow v-for="c in CASES.temple" :key="c.name" v-bind="caseProps(c)" @set="p => setCase(c.name, p)" @pin="toggleCase('caseAlways', c.name)" @toggle="toggleCase('caseOff', c.name)"><span :title="c.name">{{ c.short }}</span></ScoreRow>
            </div>
            <div :class="$style.card" data-gear-cases="delve">
              <h4 :class="$style.head" title="Delve, beast and mercenary mods"><WIcon :src="LEAGUE_ART.delve" size="sm" title="Delve" /> Delve, beasts, mercenaries</h4>
              <ScoreRow v-for="c in CASES.league" :key="c.name" v-bind="caseProps(c)" @set="p => setCase(c.name, p)" @pin="toggleCase('caseAlways', c.name)" @toggle="toggleCase('caseOff', c.name)"><span :title="c.name">{{ c.short }}</span></ScoreRow>
            </div>
          </div>
          <div v-if="!POE2" :class="$style.col">
            <div :class="$style.card" data-gear-cases="more">
              <h4 :class="$style.head" title="Special gear's rules for fractured, corrupted, enchanted and influenced gear"><WIcon item="Vaal Orb" size="sm" /> More special gear</h4>
              <ScoreRow v-for="c in CASES.more" :key="c.name" v-bind="caseProps(c)" @set="p => setCase(c.name, p)" @pin="toggleCase('caseAlways', c.name)" @toggle="toggleCase('caseOff', c.name)"><span :title="c.name">{{ c.short }}</span></ScoreRow>
            </div>
          </div>
        </div>
      </div>
      </div>

      <!-- The drops preview: a tab on the right edge; it opens over the cards (Guy's S5). -->
      <button v-if="!previewOpen" type="button" :class="$style.ajar" :aria-expanded="false" :aria-label="`Drops preview: ${shownCount} of ${samples.length} shown`" title="Drops preview: click to slide it open. The test drops, best first, and why each one shows." data-gear-preview-tab @click="previewOpen = true">
        <span :class="$style.ajarHead"><i class="fas fa-chevron-left" /> {{ shownCount }} of {{ samples.length }}</span>
        <span :class="$style.ajarList" aria-hidden="true">
          <span v-for="d in previewRows.slice(0, 18)" :key="d.i" :class="{ [$style.ghost]: d.hidden }" :style="{ borderLeftColor: d.hidden ? 'transparent' : STEP_CSS[samples[d.i].step] }">
            <LabelPreview :text="d.text" :actions="d.actions" :visibility="d.hidden ? 'Hide' : 'Show'" :default-text="TEXT_OF[samples[d.i].it.rarity ?? 'Rare']" :extras="false" :scale="0.75" />
          </span>
        </span>
      </button>
      <aside v-if="previewOpen" :class="$style.preview" data-gear-preview>
        <div :class="$style.pHead">
          <button type="button" :class="$style.ib" aria-label="Slide the drops preview back" title="Slide it back" data-gear-preview-close @click="previewOpen = false"><i class="fas fa-chevron-right" /></button>
          <span :class="$style.seg">
            <button v-for="g in GROUND_SIDES" :key="g.key" type="button" :class="{ [$style.segOn]: side === g.key }" :aria-pressed="side === g.key" :title="g.tip" @click="side = g.key"><i :class="g.icon" /></button>
          </span>
          <span :class="$style.seg">
            <button type="button" :class="{ [$style.segOn]: source === 'set' }" aria-label="Test set" title="Test set: one of each kind of mark, and the mixes" @click="source = 'set'"><i class="fas fa-layer-group" /></button>
            <button type="button" :class="{ [$style.segOn]: source === 'random' }" aria-label="Random" title="Random map drops, with rough odds for each mark. Click again to reroll." @click="source === 'random' ? reroll() : (source = 'random')"><i class="fas fa-dice" /></button>
            <button v-if="pasted.length" type="button" :class="{ [$style.segOn]: source === 'pasted' }" :aria-label="`Pasted ${pasted.length}`" title="Only the items you pasted, newest first" @click="source = 'pasted'"><i class="fas fa-paste" /> {{ pasted.length }}</button>
          </span>
          <span class="flex-1" />
          <button type="button" :class="$style.ib" aria-label="Paste" title="Copy an item in game (Ctrl+C), then paste here (Ctrl+V)" @click="pasteFromClipboard"><i class="fas fa-paste" /></button>
          <button v-if="pasted.length" type="button" :class="$style.ib" aria-label="Clear pasted items" title="Clear pasted items" @click="pasted = []; source === 'pasted' && (source = 'set')"><i class="fas fa-xmark" /></button>
        </div>
        <div v-if="pasteNote" class="text-xs w-faint">{{ pasteNote }}</div>
        <div v-if="shown" :class="$style.why" data-no-item-tip="the item's name is in the list below, with its tooltip">
          <span v-for="t in shown.terms" :key="t.key" :class="[$style.chip, { [$style.off]: !t.counts }]" :title="t.counts ? WEIGHT_LABEL[t.key] : `${WEIGHT_LABEL[t.key]}: doesn't count here (only the biggest mark counts, and none on a corrupted or mirrored item)`">
            <i :class="KEY_ICON[t.key]?.[0] ?? ICON_OF[t.key]" :style="{ color: KEY_ICON[t.key]?.[1] }" /> {{ CHIP_LABEL[t.key] ?? WEIGHT_LABEL[t.key] }} <b :class="ptsOf(t.key) < 0 ? $style.negText : ''">{{ pointsText(shownFit[t.key] ?? ptsOf(t.key)) }}</b>
          </span>
          <span v-if="shown.it.extra" :class="$style.chip" title="Your extra score for this base and its class, on top of its rank" data-weights-extra>
            <i class="fas fa-plus-minus" /> {{ EXTRA_LABEL }} <b :class="shown.it.extra < 0 ? $style.negText : ''">{{ pointsText(shownFit.extra ?? shown.it.extra) }}</b>
          </span>
          <span :class="$style.total" :style="{ color: STEP_CSS[Math.max(1, shown.step)] }">= {{ pointsText(shown.pts) }} · {{ STEP_NAMES[shown.step] }}</span>
          <span v-if="shownOther" class="text-xs w-faint">{{ shownOther }}</span>
        </div>
        <div v-if="!samples.length" class="w-faint text-sm">Load a NeverSink filter to see the test drops.</div>
        <div :class="$style.list">
          <div v-for="d in previewRows" :key="d.i" v-item-tip="samples[d.i].tip" :data-drop="d.i" :class="[$style.drop, { [$style.ghost]: d.hidden, [$style.focus]: d.i === (pinned ?? focus) }]"
            :style="{ borderLeftColor: d.hidden ? 'transparent' : STEP_CSS[samples[d.i].step] }" @mouseenter="focus = d.i" @click="pinned = pinned === d.i ? null : d.i">
            <RankPick :name="samples[d.i].row.name" :rank="liveRow(samples[d.i].row).rank" :was="liveRow(samples[d.i].row).was" :mult="w.mult" @pick="k => pickRank(samples[d.i].row, k)" />
            <span :class="$style.dropLabel">
              <i v-for="m in d.marks" :key="m.key" :class="[m.icon, $style.mark]" :style="{ color: m.color }" :title="WEIGHT_LABEL[m.key]" aria-hidden="true" />
              <LabelPreview :text="d.text" :actions="d.actions" :visibility="d.hidden ? 'Hide' : 'Show'" :default-text="TEXT_OF[samples[d.i].it.rarity ?? 'Rare']" :extras="false" :scale="0.9" />
            </span>
            <span :class="[$style.dropPts, { [$style.negText]: samples[d.i].pts < 0 }]">{{ pointsText(samples[d.i].pts) }}</span>
          </div>
        </div>
      </aside>
    </div>
  </div>
</template>

<script setup lang="ts">
import { GEAR_STEP_CSS } from './step-css'
// Rare weights (beta, weights.ts): the switch, the line, the test rares and
// the multipliers, all for this profile.
import { computed, ref, shallowRef, watch } from 'vue'
import { WIcon, WInfo, WToggle, vItemTip } from '../ui'
import { isPoe2Loot } from './loot-game'
import LabelPreview from './LabelPreview.vue'
import RankPick from './RankPick.vue'
import RareLegend from './RareLegend.vue'
import ClickNum from './ClickNum.vue'
import ScoreRow from './ScoreRow.vue'
import GearScoreRuler from './GearScoreRuler.vue'
import { SPECIAL_ROWS as SPECIAL_ROWS_ALL, casePts } from './special-gear'
import type { SpecialRow } from './special-gear'
import StrictnessSlider from './StrictnessSlider.vue'
import { LEVEL_NAMES } from './strictness'
import { LOOK_SWATCH } from './look-swatch'
import { gearScoreAsk, rareLegendAsk } from './gear-drag'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import { matchItem, settleDoc } from './match'
import { ruleLabel } from './parse'
import type { Colour } from './edits'
import { EXTRA_LABEL, LOOK_CHANNELS, LOOK_DEFAULT, LOOK_KEYS, LOOK_LABEL, MARK_KEYS, liveMult, NEED_MAX, multRange, NEED_MIN, ORDERED_ROWS, gearRung, GEAR_NEED_DEFAULT, STEP_NAMES, WEIGHT_GROUPS, WEIGHT_LABEL, WEIGHT_TYPE, countedTerms, defaultWeights, filterBases, rowInGame, lookInGame, loudAt, setLoud, setLine, withLine, weightLook, stepper, stepOf, PIN_ROWS, termsOf, weightOf, pinnedKeys, weightLabel } from './weights'
import type { BaseRow, LookChannel, LookKey, RankKey, WeightItem, WeightKey } from './weights'
import { itemFacts } from './item-facts'
import type { ItemFacts } from './item-facts'
import { CHIP_LABEL, SAMPLES, pastedRare, sampleTip, factsOf, fitPoints, fromPoints, itemOf, points, pointsText, sampleBase, samplePile } from './weight-samples'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
}>()
const emit = defineEmits<{ 'open-ranks': [] }>()

const w = computed(() => props.config.presets.weights)
// The game's label colour for each rarity.
const TEXT_OF: Record<string, Colour> = { Rare: [255, 255, 119, 255], Magic: [136, 136, 255, 255], Normal: [200, 200, 200, 255] }
// Gear's step colours (step-css.ts): Beam purple, as in the filter.
const STEP_CSS = GEAR_STEP_CSS

const clampNeed = (p: number) => Math.min(NEED_MAX, Math.max(NEED_MIN, Number(fromPoints(p).toPrecision(4))))
// The line where Strictness puts it (store.lineLevel); drags set the saved
// line at Strict, so they stay a bias over Strictness.
const lineLevel = computed(() => props.store.lineLevel.value)
// Pins the filter writes at this level: yours, plus 6-links always and
// 5-links through Strict.
const autoPins = computed(() => pinnedKeys({ ...w.value, level: lineLevel.value }))
const wl = computed(() => ({ ...withLine(w.value, lineLevel.value), level: lineLevel.value }))
const lineBias = computed(() => Math.round(points(w.value.need) - points(GEAR_NEED_DEFAULT)))
const needPoints = computed({
  get: () => points(wl.value.need),
  set: (p: number) => { if (Number.isFinite(p)) setLine(w.value, clampNeed(p), lineLevel.value) }
})

// The bases the filter's rules were written from; while off, read from the
// filter as it is.
const bases = computed(() => {
  if (props.store.weightBases.value.length) return props.store.weightBases.value
  const doc = props.store.doc.value
  return doc ? filterBases(doc, w.value.ranks, w.value.extra) : []
})
const pile = computed(() => samplePile(bases.value))
// While a ruler mark is dragged, only the ruler previews the move; the
// settings (and the filter build) change once on release.
const drag = ref<{ key: number, p: number } | null>(null)
const view = computed(() => {
  const need = wl.value.need
  const loud = [...wl.value.loud]
  const d = drag.value
  if (!d) return { need, loud }
  // Where Small is hidden the line never goes under Normal.
  if (d.key === 0) return { need: gearRung(lineLevel.value)[0] == null ? Math.max(clampNeed(d.p), loud[0]) : clampNeed(d.p), loud }
  loud[d.key - 1] = clampLoud(d.key - 1, d.p)
  return { need, loud }
})
// At this Strictness (PoE 2's Large counts from Very strict only).
const live = computed(() => liveMult(wl.value))
const pileWeights = computed(() => pile.value.map(p => weightOf(p.it, live.value)))
const pileSteps = computed(() => {
  const out = [0, 0, 0, 0, 0]
  const { need, loud } = view.value
  if (drag.value) {
    for (const x of pileWeights.value) out[stepOf(x, need, loud)]++
  } else {
    const step = stepper(wl.value)
    for (const p of pile.value) out[step(p.it)]++
  }
  return out
})
const pct = (n: number) => pile.value.length ? `${(100 * n / pile.value.length).toFixed(n && n * 1000 < pile.value.length ? 1 : 0)}%` : ''

const sizeText = computed(() => {
  const kb = props.store.weightChars.value / 1024
  return kb >= 1024 ? `${(kb / 1024).toFixed(1)} MB` : `${Math.round(kb)} KB`
})

// What lies on the ground: the fixed test set, or a random roll, plus
// whatever was pasted.
const source = ref<'set' | 'random' | 'pasted'>('set')
const seed = ref(11)
const RANDOM_N = 40
interface Drop { row: BaseRow, it: WeightItem, label: string, facts?: ItemFacts }
const pasted = shallowRef<Drop[]>([])
const pasteNote = ref('')
function reroll () {
  source.value = 'random'
  seed.value = (seed.value * 48271) % 2147483647
}
const drops = computed<Drop[]>(() => {
  if (source.value === 'pasted') return pasted.value
  const base: Drop[] = source.value === 'set'
    ? SAMPLES.flatMap(spec => {
        const row = sampleBase(spec, bases.value)
        return row ? [{ row, it: itemOf(row, spec.item), label: spec.label }] : []
      })
    : samplePile(bases.value, RANDOM_N, seed.value).map(p => ({ ...p, label: 'Random rare' }))
  // Pasted items join the pile (first), they don't replace it.
  return [...pasted.value, ...base]
})
function addPasted (text: string) {
  previewOpen.value = true
  const facts = itemFacts(text, null)
  const got = pastedRare(facts, bases.value)
  if (!got) {
    pasteNote.value = facts.baseType ? `${facts.rarity !== 'Rare' ? 'Not a rare' : 'Base not in the table'}: ${facts.baseType}` : 'No item text on the clipboard'
    return
  }
  pasteNote.value = ''
  pasted.value = [{ ...got, label: 'Pasted', facts: { ...facts, areaLevel: 83 } }, ...pasted.value].slice(0, 40)
}
function onPaste (e: ClipboardEvent) {
  const t = (e.target as HTMLElement | null)?.tagName
  if (t === 'INPUT' || t === 'TEXTAREA') return
  const text = e.clipboardData?.getData('text/plain') ?? ''
  if (text) { e.preventDefault(); addPasted(text) }
}
async function pasteFromClipboard () {
  try { addPasted(await navigator.clipboard.readText()) } catch { pasteNote.value = 'Could not read the clipboard: press Ctrl+V here instead' }
}

// The drops' scores. Matching them against the filter (the NeverSink side,
// "decided by") is left to nsLooks and shownOther, only when needed: it ran
// on every edit for every drop, twice (Gear page perf, 2026-12-01).
const samples = computed(() => {
  if (!props.store.doc.value) return []
  const m = live.value
  const step = stepper(wl.value)
  return drops.value.flatMap(d => {
    const { row, label } = d
    // A pasted drop follows its base's rank and extra score as they are now.
    const now = bases.value.find(b => b.name === row.name) ?? row
    const it: WeightItem = d.facts ? { ...d.it, rank: now.rank, extra: now.extra, extraCls: now.extraCls } : d.it
    const spec = { label }
    const counted = new Set(countedTerms(it, m))
    const terms = termsOf(it).map(key => ({ key, counts: counted.has(key) }))
    const weight = weightOf(it, m)
    const facts = d.facts ?? factsOf(row, it)
    const tags = terms.filter(t => TAG_TEXT[t.key] != null).map(t => ({ ...t, text: TAG_TEXT[t.key] === '' ? String(it.itemLevel) : TAG_TEXT[t.key] as string }))
    return [{
      tip: sampleTip(row, it),
      tags,
      tierShort: it.tier ? `T${it.tier}` : 'T–',
      tierText: it.tier ? `Unidentified (Tier ${it.tier})` : 'No drop tier (counted as tier 1)',
      it,
      spec,
      row,
      terms,
      facts,
      pts: points(weight),
      step: step(it)
    }]
  })
})
// NeverSink as it is now (the same filter without the weights' rules): each
// drop's look there, read only while that side is picked.
const nsLooks = computed(() => {
  const doc = props.store.doc.value
  if (!doc) return []
  const ns = settleDoc({ ...doc, blocks: doc.blocks.filter(b => b.type !== WEIGHT_TYPE) })
  return samples.value.map(x => {
    const hit = matchItem(ns, x.facts)
    return hit.final ? { actions: hit.final.block.actions, visibility: hit.visibility } : null
  })
})
// Which other rule decides the drop in focus, when the weights' rule doesn't.
const shownOther = computed(() => {
  const doc = props.store.doc.value
  const x = shown.value
  if (!doc || !x || !w.value.on) return ''
  const hit = matchItem(doc, x.facts).final?.block
  return hit && hit.type !== WEIGHT_TYPE ? `decided by ${ruleLabel(hit.type, hit.tier)}` : ''
})

// ---- The drops preview: the test rares, best first (Guy's S5) ------------------

const focus = ref(0)
const pinned = ref<number | null>(null)
const shown = computed(() => samples.value[pinned.value ?? focus.value] ?? null)
// The shown drop's counted chips as whole points that add up to its total
// (Guy 2026-12-01).
const shownFit = computed<Partial<Record<WeightKey | 'extra', number>>>(() => {
  const d = shown.value
  if (!d) return {}
  const keys: Array<WeightKey | 'extra'> = [...d.terms.filter(t => t.counts).map(t => t.key), ...(d.it.extra ? ['extra' as const] : [])]
  const out = fitPoints(keys.map(k => k === 'extra' ? d.it.extra ?? 0 : points(live.value[k])), d.pts)
  return Object.fromEntries(keys.map((k, i) => [k, out[i]]))
})
const previewOpen = ref(false)
const GROUND_SIDES = [
  { key: 'weights', icon: 'fas fa-star', tip: 'Weights: how this page shows them' },
  { key: 'ns', icon: 'fas fa-filter', tip: 'NeverSink now: how the filter shows them without the weights' }
] as const
const side = ref<'weights' | 'ns'>('weights')
// '' = the item level itself.
const TAG_TEXT: Partial<Record<WeightKey, string>> = {
  wm: 'Magic',
  wn: 'White',
  w86: 'Craft 86',
  i68: '',
  i75: '',
  i83: '',
  i86: '',
  cp: 'Corr',
  ci: 'Corr imp',
  dc: 'Corr 2',
  l4: '4L',
  l5: '5L',
  l6: '6L',
  rgb: 'RGB',
  infl: 'Infl',
  eld: 'Eldritch',
  q21: 'Q 21%',
  q22: 'Q 22%',
  q23: 'Q 23%',
  q24: 'Q 24%',
  q25: 'Q 25%',
  q26: 'Q 26%',
  q27: 'Q 27%',
  q28: 'Q 28%',
  q29: 'Q 29%',
  q30: 'Q 30%',
  fract: 'Frac',
  synth: 'Synth',
  fated: 'Fated',
  ench: 'Ench',
  strand: 'Strands',
  cruc: 'Crucible',
  abyss: 'Abyss',
  mirr: 'Mirror',
  old: 'Old',
  big: 'Big',
  tiny: 'Tiny'
}
const RANK_TEXT: Partial<Record<WeightKey, string>> = { x1: 'X1', x2: 'X2', r1: 'R1', r2: 'R2', r3: 'R3', r0: 'R–', rj: 'R✕' }
// Each drop as the game draws it: "Name (Tier N)" (no tier text for tier 1),
// its marks as icons in front, best first.
const previewRows = computed(() => samples.value.map((x, i) => {
  const weights = side.value === 'weights'
  const ns = weights ? null : nsLooks.value[i]
  const actions = weights ? weightLook(x.it, w.value.look, x.step) : ns?.actions ?? []
  const hidden = weights ? x.step === 0 : ns?.visibility === 'Hide'
  const marks = x.terms.flatMap(t => { const ic = MARK_KEYS.has(t.key) ? KEY_ICON[t.key] : undefined; return ic ? [{ key: t.key, icon: ic[0], color: ic[1] }] : [] })
  return { i, actions, hidden, marks, text: x.it.tier && x.it.tier > 1 ? `${x.row.name} (Tier ${x.it.tier})` : x.row.name }
}).sort((a, b) => samples.value[b.i].pts - samples.value[a.i].pts))
const shownCount = computed(() => previewRows.value.filter(d => !d.hidden).length)

// Your own base ranks, picked from a test drop's rank chip (RankPick).
function setRank (name: string, rank: RankKey | null) {
  const rest = Object.fromEntries(Object.entries(w.value.ranks).filter(([n]) => n !== name))
  w.value.ranks = rank == null ? rest : { ...rest, [name]: rank }
}
// Picking the filter's own rank back drops yours.
// A pasted drop keeps the row it was pasted with, so read the base's rank now.
const baseByName = computed(() => new Map(bases.value.map(b => [b.name, b])))
const liveRow = (row: BaseRow) => baseByName.value.get(row.name) ?? row
function pickRank (row: BaseRow, rank: RankKey | null) {
  const now = liveRow(row)
  setRank(row.name, rank == null || rank === now.was ? null : rank)
}
const ownRanks = computed(() => {
  const was = new Map(bases.value.filter(b => b.was).map(b => [b.name, b.was as RankKey]))
  return Object.entries(w.value.ranks).map(([name, to]) => ({ name, to, from: was.get(name) ?? to })).filter(r => r.from !== r.to).sort((a, b) => a.name.localeCompare(b.name))
})

// Each chip wears its group's icon.
const ICON_OF = Object.fromEntries(WEIGHT_GROUPS.flatMap(g => g.rows.map(x => [x.key, g.icon]))) as Record<WeightKey, string>

// ---- The score ruler: the line and where Normal, Big and Beam start -----------

const LOUD_NAMES = ['Normal', 'Big', 'Beam'] as const
const RULER_NAMES = ['Hidden', 'Small', 'Normal', 'Big', 'Beam'] as const
const rulerStarts = computed(() => [points(view.value.need), ...loudAt(view.value.need, view.value.loud).map(points)].map(p => Math.round(p)))
const pileShares = computed(() => pileSteps.value.map(pct))
const handleTitles = computed(() => {
  const eff = loudAt(wl.value.need, wl.value.loud)
  return [
    'Drops under the line are hidden. Drag it to set the Gear line over Strictness; the Strictness slider still moves it.',
    ...LOUD_NAMES.map((name, i) => `Drops scoring ${pointsText(points(eff[i]))} or more show as ${name}${eff[i] > wl.value.loud[i] ? `: held at ${i ? LOUD_NAMES[i - 1] : 'the line'}, so ${i ? `there's no ${LOUD_NAMES[i - 1]}` : 'nothing shows Small'}` : ''}`)
  ]
})
function clampLoud (key: number, p: number) {
  const l = wl.value.loud
  const lo = key > 0 ? l[key - 1] : NEED_MIN
  const hi = key < 2 ? l[key + 1] : NEED_MAX * 64
  return Math.min(hi, Math.max(lo, Number(fromPoints(p).toPrecision(4))))
}
function setHandle (key: number, p: number) {
  if (key === 0) { needPoints.value = p; return }
  setLoud(w.value, key - 1, clampLoud(key - 1, p), lineLevel.value)
}
// While a handle is dragged only the ruler and its shares move.
function previewHandle (key: number | null, p: number) { drag.value = key == null ? null : { key, p } }

// ---- The cards (Guy's S5): each mark's icon, bar and points -------------------

// Each row's icon and its colour.
const KEY_ICON: Partial<Record<WeightKey, [string, string]>> = {
  x1: ['fas fa-star', '#ffd86a'],
  x2: ['fas fa-star', '#c8a45c'],
  r1: ['fas fa-shield-halved', '#e6c98a'],
  r2: ['fas fa-shield-halved', '#b89a68'],
  r3: ['fas fa-shield-halved', '#8a7650'],
  r0: ['fas fa-shield-halved', '#5a5045'],
  rj: ['fas fa-xmark', '#8a7a6a'],
  wr: ['fas fa-gem', '#ffff77'],
  wm: ['fas fa-gem', '#8888ff'],
  wn: ['fas fa-gem', '#c8c8c8'],
  wc: ['fas fa-hammer', '#b0a08a'],
  w86: ['fas fa-signal', '#9adf6a'],
  i68: ['fas fa-signal', '#6d6458'],
  i75: ['fas fa-signal', '#9a8f80'],
  i83: ['fas fa-signal', '#d8cfc2'],
  i86: ['fas fa-signal', '#9adf6a'],
  big: ['fas fa-table-cells-large', '#b0a08a'],
  tiny: ['fas fa-square', '#b0a08a'],
  old: ['fas fa-clock-rotate-left', '#b0a08a'],
  cp: ['fas fa-droplet', '#7a4a40'],
  ci: ['fas fa-droplet', '#d04a3a'],
  dc: ['fas fa-droplet', '#ff4a2a'],
  mirr: ['fas fa-clone', '#c0e0ff'],
  infl: ['fas fa-crown', '#c8a0ff'],
  eld: ['fas fa-eye', '#e07a3a'],
  ...(Object.fromEntries([21, 22, 23, 24, 25, 26, 27, 28, 29, 30].map(n => [`q${n}`, ['fas fa-arrow-up', '#e6c98a']])) as Partial<Record<WeightKey, [string, string]>>),
  fract: ['fas fa-bolt', '#c8b070'],
  synth: ['fas fa-dna', '#8ad0ff'],
  fated: ['fas fa-star', '#e6a040'],
  abyss: ['fas fa-circle-dot', '#6a9a5a'],
  strand: ['fas fa-wave-square', '#b0d0ff'],
  ench: ['fas fa-scroll', '#b8b8ff'],
  xsock: ['fas fa-circle-plus', '#f04040'],
  cruc: ['fas fa-sitemap', '#e07040'],
  l4: ['fas fa-link', '#9a8f80'],
  l5: ['fas fa-link', '#d8cfc2'],
  l6: ['fas fa-link', '#ffffff'],
  rgb: ['fas fa-link', '#d07060'],
  ig1: ['fas fa-scroll', '#e6c98a'],
  ig2: ['fas fa-scroll', '#b89a68'],
  ig3: ['fas fa-scroll', '#8a7650'],
  idr: ['fas fa-scroll', '#ffff77'],
  idm: ['fas fa-scroll', '#8888ff']
}
const GROUP_BY_KEY = new Map(WEIGHT_GROUPS.map(g => [g.key, g]))
const ROW_BY_KEY = new Map(WEIGHT_GROUPS.flatMap(g => g.rows.map(r => [r.key, r])))
// PoE 2: only the rows it has conditions for (weights.ts rowInGame), and
// its own item level bands.
const POE2 = isPoe2Loot()
const inGame = <T extends { key: WeightKey, label: string }>(r: T): T[] => !rowInGame(r.key) ? [] : POE2 && weightLabel(r.key) !== r.label ? [{ ...r, label: weightLabel(r.key) }] : [r]
const rowsOf = (group: string) => (GROUP_BY_KEY.get(group)?.rows ?? []).flatMap(inGame)
const pick = (keys: WeightKey[]) => keys.flatMap(k => ROW_BY_KEY.get(k) ?? []).flatMap(inGame)
// The marks that compete (weights.ts MARKS), as Special and Sockets; past
// leagues' marks fold under Legacy. Mirrored always counts: with Corruption.
const SPECIAL_ROWS = pick(['xsock', 'fract', 'abyss', 'strand', 'ench', 'infl', 'eld'])
// Special gear's rows as special cases (Guy's S5), by card. Names stay the
// rows' own (your edits are kept by name); a subhead shortens them.
const CASE_ICON: Record<string, [string, string]> = { sgveil: ['fas fa-wand-sparkles', '#00f0be'], sgmods: ['fas fa-crown', '#82e696'], sgvar: ['fas fa-bolt', '#96beff'], sginfl: ['fas fa-crown', '#c8a0ff'], sgclass: ['fas fa-star', '#ffaa5a'], sgshroud: ['fas fa-circle-dot', '#e6b478'], sgidol: ['fas fa-circle-dot', '#e6b478'] }
// Guy's icon picks (2026-12-01): league icons for league mods, the game's own synthesised symbol.
const LEAGUE_ART = { veiled: '/images/veiled.png', temple: '/images/incursion.png', delve: '/images/delve.png', mercenary: '/images/mercenary.png', beast: '/images/league/bestiary.png', synth: '/images/league/synthesised.png' }
const CASE_ART: Record<string, string> = { sgveil: LEAGUE_ART.veiled, sginfl: "Awakener's Orb", sgidol: 'Minor Idol', sgshroud: 'Enshrouded Quiver' }
const caseArt = (r: SpecialRow): string | undefined => /[Tt]emple/.test(r.name) ? LEAGUE_ART.temple : /Imbued/.test(r.name) ? "Gemcutter's Prism" : /Mercenary/.test(r.name) ? LEAGUE_ART.mercenary : /^Unique/.test(r.name) ? 'Tabula Rasa' : /Trinket/.test(r.name) ? "Thief's Trinket" : /Fishing/.test(r.name) ? 'Fishing Rod' : /Relic/.test(r.name) ? 'Urn Relic' : /Delve/.test(r.name) ? LEAGUE_ART.delve : /Haunted/.test(r.name) ? 'Allflame Ember of the Gilded' : /Double corrupted/.test(r.name) ? 'Tainted Chaos Orb' : /corrupt/i.test(r.name) ? 'Vaal Orb' : /Enchanted|Anointed/.test(r.name) ? 'Golden Oil' : /Fractured/.test(r.name) ? 'Fracturing Orb' : /Abyss/.test(r.name) ? 'Searching Eye Jewel' : /Synthesised/.test(r.name) ? LEAGUE_ART.synth : /Beast/.test(r.name) ? LEAGUE_ART.beast : CASE_ART[r.cat]
const shortOf = (n: string) => n.replace(/^Imbued$/, 'Imbued gem').replace(/^Temple /, '').replace(/ with a (veiled|temple) mod$/, '').replace(/^Veiled /, '').replace(/^(Beast|Mercenary) mods(: | on )/, '$1: ')
// PoE 2 has none of PoE 1's special gear (league mods, idols, trinkets).
const caseList = (f: (r: SpecialRow) => boolean) => POE2 ? [] : SPECIAL_ROWS_ALL.filter(f).map(r => ({ ...r, short: shortOf(r.name) }))
const HAUNTED = (r: SpecialRow) => /Haunted/.test(r.name)
const CASES = {
  veiled: caseList(r => r.cat === 'sgveil'),
  temple: caseList(r => r.cat === 'sgmods' && /temple|Temple/.test(r.name)),
  league: caseList(r => r.cat === 'sgmods' && !/temple|Temple/.test(r.name) && !HAUNTED(r)),
  kinds: caseList(r => r.cat === 'sgclass' || r.cat === 'sgshroud'),
  legacy: caseList(r => r.cat === 'sgidol' || HAUNTED(r)),
  more: caseList(r => r.cat === 'sgvar' || r.cat === 'sginfl')
}
const cur = computed(() => props.config.presets.currency)
const casePtsOf = (r: SpecialRow) => casePts(r, w.value.cases, cur.value.items[r.name]?.step)
function caseProps (r: SpecialRow) {
  const [icon, color] = CASE_ICON[r.cat] ?? ['fas fa-star', 'var(--w-dim)']
  return { art: caseArt(r), k: r.name, label: r.name, pts: casePtsOf(r), icon, color, pinnable: true, pinned: !!w.value.caseAlways?.includes(r.name), off: !!w.value.caseOff?.includes(r.name), mark: true, title: `${r.name}: its points on this line set its step. Off: no rule, the rest decides.` }
}
function setCase (name: string, p: number) { w.value.cases = { ...w.value.cases, [name]: Math.max(-99, Math.min(300, Math.round(p))) } }
function toggleCase (list: 'caseOff' | 'caseAlways', name: string) {
  const a = w.value[list] ?? []
  w.value[list] = a.includes(name) ? a.filter(x => x !== name) : [...a, name]
}
const QUAL_KEYS = rowsOf('quality').map(r => r.key)
const LEGACY_ROWS = pick(['synth', 'cruc', 'fated'])
const CORR_ROWS = pick(['cp', 'ci', 'dc', 'mirr'])
const TIER_ROWS: Array<{ label: string, colour: string, keys: WeightKey[] }> = [
  { label: 'Rare', colour: '#ffff77', keys: ['t1', 't2', 't3', 't4', 't5'] },
  { label: 'Magic', colour: '#8888ff', keys: ['mt1', 'mt2', 'mt3', 'mt4', 'mt5'] }
]
// This game's defaults (PoE 2 has its own for some rows): read when shown,
// not when the module loads (that's before the widget picks its game).
const dfltMult = computed(() => defaultWeights().mult)
const moved = (k: WeightKey) => w.value.mult[k] !== dfltMult.value[k]
// ×0 (never) shows as the floor; typing the floor or under sets it back to ×0.
const PTS_FLOOR = -99
const ptsOf = (k: WeightKey) => Math.max(PTS_FLOOR, points(w.value.mult[k]))
// Typed points: as a multiplier, kept inside the row's range (marks never
// under nothing, tiers and item levels in order).
function setPts (k: WeightKey, p: number) {
  const [lo, hi] = multRange(w.value.mult, k)
  const m = p <= PTS_FLOOR ? 0 : Number(fromPoints(p).toPrecision(4))
  w.value.mult[k] = Math.min(hi, Math.max(lo, m))
}
// Game art per row (Guy 2026-11-30: thematic PoE art, not font icons).
const ROW_ART: Partial<Record<string, string>> = { wr: 'Regal Orb', wm: 'Orb of Transmutation', wn: 'Orb of Scouring', wc: "Armourer's Scrap", corr: 'Vaal Orb', mirr: 'Mirror of Kalandra', fract: 'Fracturing Orb', abyss: 'Searching Eye Jewel', ench: 'Golden Oil', infl: "Awakener's Orb", eld: 'Eldritch Chaos Orb', synth: LEAGUE_ART.synth, links: 'Orb of Fusing', rgb: 'Chromatic Orb', id1: 'Scroll of Wisdom', id2: 'Scroll of Wisdom', id3: 'Scroll of Wisdom' }
function rowProps (r: { key: WeightKey, label: string, dflt: number }) {
  const [icon, color] = KEY_ICON[r.key] ?? [ICON_OF[r.key], 'var(--w-dim)']
  return { art: ROW_ART[r.key], k: r.key, label: r.label, pts: ptsOf(r.key), icon, color, moved: moved(r.key), pinnable: PIN_ROWS.has(r.key) && !(autoPins.value.includes(r.key) && !w.value.always.includes(r.key)), pinned: autoPins.value.includes(r.key), title: !w.value.always.includes(r.key) && autoPins.value.includes(r.key) ? `${r.label}: always shows at ${LEVEL_NAMES[lineLevel.value]}, set by Strictness` : moved(r.key) ? `${r.label}: default ${pointsText(points(dfltMult.value[r.key]))}` : undefined, off: isOff(r.key), mark: MARK_KEYS.has(r.key), clearable: ORDERED_ROWS.some(row => row.includes(r.key)) }
}
const isOff = (k: WeightKey) => !!w.value.off?.includes(k)
// A row's icon turns it off (it counts as nothing; a mark has no rules) and on.
function toggleOff (k: WeightKey) {
  const off = w.value.off ?? []
  w.value.off = off.includes(k) ? off.filter(x => x !== k) : [...off, k]
}
// An emptied box on an ordered row (Guy 2026-11-30): the step before's value;
// the first step, its default.
function clearPts (k: WeightKey) {
  const row = ORDERED_ROWS.find(r => r.includes(k))
  const i = row?.indexOf(k) ?? -1
  w.value.mult[k] = row && i > 0 ? w.value.mult[row[i - 1]] : dfltMult.value[k]
}
const panel = ref<'score' | 'looks' | 'legend'>(Date.now() - rareLegendAsk.value < 15_000 ? 'legend' : 'score')
watch(rareLegendAsk, () => { panel.value = 'legend' })
// The id-mods spot (What's new) shows the cards.
watch(gearScoreAsk, () => { panel.value = 'score' })
// Looks and the Legend take the page: the preview slides back.
watch(panel, p => { if (p !== 'score') previewOpen.value = false })
const infoText = computed(() => `Scores white, unidentified magic and unidentified rare gear of item level ${POE2 ? 65 : 68}+.
- Its rarity and base rank give points, plus each thing it has: drop tier, item level, corruption, size, best mark.
- Under the **line** it hides. Above it, **Normal**, **Big** and **Beam** start where you set them.

${w.value.on ? `${props.store.weightRules.value.toLocaleString()} rules · ${sizeText.value}` : (POE2 ? 'Off: our own gear rules decide' : 'Off: NeverSink decides')}. Only this profile; your own rules, build rules and presets still win.`)

function togglePin (key: WeightKey) {
  const a = w.value.always
  w.value.always = a.includes(key) ? a.filter(k => k !== key) : [...a, key]
}

const changed = computed(() => {
  const d = defaultWeights()
  return w.value.need !== d.need || w.value.always.length > 0 || (w.value.off?.length ?? 0) > 0 || Object.keys(w.value.cases ?? {}).length > 0 || (w.value.caseOff?.length ?? 0) > 0 || (w.value.caseAlways?.length ?? 0) > 0 || w.value.loud.some((v, i) => v !== d.loud[i]) || lookChanged.value || Object.keys(w.value.ranks).length > 0 || Object.keys(w.value.extra ?? {}).length > 0 || (Object.keys(d.mult) as WeightKey[]).some(k => w.value.mult[k] !== d.mult[k])
})
// Look channels: drag rows to rank them or move them between channels.
type LookCol = LookChannel | 'unused'
const dragKey = ref<LookKey | null>(null)
const dragOver = ref<LookCol | null>(null)
function lookList (ch: LookCol): LookKey[] {
  if (ch !== 'unused') return w.value.look[ch]
  const used = new Set(LOOK_CHANNELS.flatMap(c => w.value.look[c.key]))
  return LOOK_KEYS.filter(k => !used.has(k) && lookInGame(k))
}
// Rows under the score step in a channel it always paints never show.
function deadLook (ch: LookCol, i: number): boolean {
  if (ch === 'unused') return false
  const at = w.value.look[ch].indexOf('score')
  return ch === 'bg' && at >= 0 && i > at
}
function lookTitle (ch: LookCol, k: LookKey, i: number): string {
  if (ch === 'unused') return `${LOOK_LABEL[k]}: not used. Drag it onto a channel.`
  if (deadLook(ch, i)) return `${LOOK_LABEL[k]}: under the score step, which always sets the background, so it never shows`
  const at = w.value.look[ch].indexOf('score')
  const over = at > i && k !== 'score' ? ' Above the score step, it doubles the rules or more.' : ''
  return `${LOOK_LABEL[k]}: rank ${i + 1} for ${ch === 'bg' ? 'background' : ch === 'text' ? 'text colour' : 'border'}. Drag to move.${over}`
}
function setLook (next: Record<LookChannel, LookKey[]>) { w.value.look = next }
function without (k: LookKey): Record<LookChannel, LookKey[]> {
  const l = w.value.look
  return { border: l.border.filter(x => x !== k), bg: l.bg.filter(x => x !== k), text: l.text.filter(x => x !== k) }
}
function dropLook (ch: LookCol, at: number | null) {
  const k = dragKey.value
  dragKey.value = null
  dragOver.value = null
  if (!k) return
  const next = without(k)
  if (ch !== 'unused') {
    const list = next[ch]
    // Dropping on a row puts it there (after it when moving down the same list).
    const from = w.value.look[ch].indexOf(k)
    let i = at ?? list.length
    if (at != null && from >= 0 && from < at) i = at
    list.splice(Math.min(i, list.length), 0, k)
  }
  setLook(next)
}
function unuseLook (k: LookKey) { setLook(without(k)) }
const addTo = ref<LookChannel | null>(null)
function addLook (ch: LookChannel, k: LookKey) {
  const next = without(k)
  next[ch].push(k)
  setLook(next)
  addTo.value = null
}
const lookSummary = computed(() => LOOK_CHANNELS.map(c => {
  const l = w.value.look[c.key]
  return `${c.label.toLowerCase()}: ${l.length ? l.slice(0, 2).map(k => LOOK_LABEL[k].toLowerCase()).join(', ') + (l.length > 2 ? '…' : '') : 'none'}`
}).join(' · '))
const lookChanged = computed(() => LOOK_CHANNELS.some(c => w.value.look[c.key].join() !== LOOK_DEFAULT[c.key].join()))

function reset () {
  const d = defaultWeights()
  w.value.look = d.look
  w.value.ranks = {}
  w.value.extra = undefined
  w.value.need = d.need
  w.value.lineV = d.lineV
  Object.assign(w.value.mult, d.mult)
  w.value.always = []
  w.value.off = []
  w.value.cases = {}
  w.value.caseOff = []
  w.value.caseAlways = []
  w.value.loud = [...d.loud]
}
</script>

<style module>
.wrap {
  max-height: min(42rem, calc(82vh / var(--w-ui-scale, 1)));
  flex: 1 1 auto;
  min-height: 0;
  padding: 6px var(--w-pad) 8px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  container-type: inline-size;
}
:global([data-w-sized]) .wrap { max-height: none; }
.top { display: flex; align-items: center; gap: 8px; }
.strict { display: inline-flex; align-items: center; gap: 6px; font-size: var(--w-fs-xs); }
.bias { color: var(--w-dim); white-space: nowrap; }
.ib { display: inline-flex; align-items: center; justify-content: center; min-width: 22px; height: 22px; padding: 0 4px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); color: var(--w-dim); cursor: pointer; font-size: var(--w-fs-xs); }
.ib:hover, .ib:focus-visible { color: var(--w-gold-hi, #e6c98a); border-color: var(--w-accent, #c8a565); outline: none; }
.ib.on { color: var(--w-gold-hi, #e6c98a); border-color: var(--w-accent, #c8a565); background: rgba(200, 165, 101, 0.12); }

/* the cards: three columns, the competing marks in one box */
/* the preview sits on the stage, outside the scrolling cards, so it never scrolls with them */
.stage { position: relative; flex: 1 1 auto; min-height: 0; display: flex; flex-direction: column; }
.body { flex: 1 1 auto; min-height: 0; overflow-y: auto; scrollbar-gutter: stable; padding-right: 62px; }
.cards { display: flex; flex-direction: column; gap: 6px; }
/* Guy 2026-12-01: cards pack into balanced columns, no dead space under short ones. */
.top4 { columns: 4 200px; column-gap: 6px; }
.top4 .col, .marks .col { display: contents; }
.top4 .card, .marks .card { break-inside: avoid; margin-bottom: 6px; }
.sub { display: flex; align-items: center; gap: 5px; padding: 2px 8px 0; font-size: var(--w-fs-xs); font-variant: small-caps; color: #82e696; }
.col { display: flex; flex-direction: column; gap: 6px; min-width: 0; }
.card { border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: rgba(0, 0, 0, 0.22); padding-bottom: 2px; }
.head {
  display: flex; align-items: center; gap: 6px; width: 100%; margin: 0 0 2px; padding: 3px 8px;
  font: inherit; font-size: var(--w-fs-xs); color: var(--w-gold-hi, #e6c98a); text-align: left; font-variant: small-caps;
  border: 0; border-bottom: 1px solid var(--w-line); background: linear-gradient(rgba(255, 255, 255, 0.04), transparent);
}
.head > i:first-child, .sub > i { color: var(--w-accent, #c8a565); font-size: calc(11px * var(--w-text-scale, 1)); }
.chev { margin-left: auto; color: var(--w-faint); font-size: calc(11px * var(--w-text-scale, 1)); }
.count { display: inline-flex; align-items: center; gap: 3px; margin-left: 2px; padding: 0 5px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: none; color: var(--w-dim); font-size: calc(11px * var(--w-text-scale, 1)); line-height: 1.4; font-variant: normal; }
button.count { cursor: pointer; margin-left: auto; }
button.count:hover { color: var(--w-fg); }
.marks { position: relative; columns: 4 200px; column-gap: 6px; padding: 18px 5px 0; border: 1px dashed rgba(200, 165, 101, 0.55); border-radius: var(--w-r-sm); background: rgba(200, 165, 101, 0.035); }
.marksHead { position: absolute; top: 2px; left: 8px; display: flex; align-items: center; gap: 5px; font-size: calc(11px * var(--w-text-scale, 1)); font-variant: small-caps; color: var(--w-gold-hi, #e6c98a); cursor: default; }
.marksHead > i { font-size: calc(11px * var(--w-text-scale, 1)); }
.legacy { opacity: 0.8; }
.tierGrid { display: grid; grid-template-columns: auto repeat(5, minmax(0, 1fr)); gap: 3px; align-items: center; padding: 3px 8px 4px; font-size: var(--w-fs-xs); }
.qualGrid { grid-template-columns: repeat(10, minmax(0, 1fr)); gap: 2px; }
.tierHead { text-align: center; color: var(--w-faint); font-size: calc(11px * var(--w-text-scale, 1)); }
.tierLabel { white-space: nowrap; padding-right: 4px; }
.tierCell { display: flex; justify-content: center; padding: 1px 0; border: 1px solid var(--w-line); border-radius: 2px; background: rgba(0, 0, 0, 0.25); color: var(--w-gold-hi, #e6c98a); }
.tierCell.neg { color: #e09080; }
.tierCell.zero { color: var(--w-faint); }
.chipX { padding: 0 2px; border: 0; background: none; color: var(--w-faint); cursor: pointer; font-size: calc(11px * var(--w-text-scale, 1)); }
.chipX:hover { color: var(--w-fg); }

/* the drops preview: ajar on the right edge, a panel over the cards */
.ajar {
  position: absolute; top: 0; right: 0; bottom: 0; width: 58px; padding: 0; z-index: 5; overflow: hidden; cursor: pointer; text-align: left;
  display: flex; flex-direction: column; border: 1px solid rgba(200, 165, 101, 0.45); border-right: 0; border-radius: var(--w-r-sm) 0 0 var(--w-r-sm);
  background: linear-gradient(90deg, #1e1810, #14100b); box-shadow: -8px 0 16px rgba(0, 0, 0, 0.7); color: var(--w-gold-hi, #e6c98a);
}
.ajar:hover, .ajar:focus-visible { border-color: var(--w-accent, #c8a565); outline: none; }
.ajarHead { display: flex; align-items: center; gap: 4px; padding: 3px 5px; border-bottom: 1px solid var(--w-line); font-size: calc(11px * var(--w-text-scale, 1)); white-space: nowrap; }
.ajarList { display: flex; flex-direction: column; gap: 2px; padding: 4px 0 0 4px; white-space: nowrap; mask-image: linear-gradient(90deg, #000 55%, transparent); }
.ajarList > span { border-left: 3px solid transparent; padding-left: 2px; }
.ajarList > span.ghost { opacity: 0.4; }
.tab {
  position: absolute; top: 0; right: 0; bottom: 0; width: 22px; padding: 0; z-index: 5;
  display: flex; align-items: center; justify-content: center; cursor: pointer;
  border: 1px solid rgba(200, 165, 101, 0.45); border-radius: var(--w-r-sm); background: linear-gradient(90deg, #1e1810, #2a2014); color: var(--w-gold-hi, #e6c98a);
}
.tab > span { writing-mode: vertical-rl; transform: rotate(180deg); display: flex; align-items: center; gap: 6px; font-size: var(--w-fs-xs); white-space: nowrap; }
.tab:hover, .tab:focus-visible { border-color: var(--w-accent, #c8a565); outline: none; }
.preview {
  position: absolute; top: 0; right: 0; bottom: 0; z-index: 6; width: min(22rem, 75%);
  display: flex; flex-direction: column; gap: 4px; padding: 4px;
  border: 1px solid var(--w-line); border-radius: var(--w-r-sm); box-shadow: -10px 0 24px rgba(0, 0, 0, 0.7);
  background:
    radial-gradient(ellipse at 30% 30%, rgba(90, 80, 60, 0.3), transparent 60%),
    linear-gradient(160deg, #24221d, #14120f 70%);
}
.pHead { display: flex; align-items: center; gap: 4px; }
/* A fixed height: the list under it never moves as you hover from drop to drop. */
.why { flex: 0 0 auto; height: calc(50px * var(--w-text-scale, 1)); overflow: hidden; display: flex; flex-wrap: wrap; align-content: flex-start; align-items: center; gap: 3px; padding: 3px; border-bottom: 1px solid var(--w-line); }
.chip { display: inline-flex; align-items: center; gap: 4px; font-size: calc(11px * var(--w-text-scale, 1)); padding: 0 5px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: rgba(0, 0, 0, 0.35); color: var(--w-fg); white-space: nowrap; }
.chip > i { font-size: calc(11px * var(--w-text-scale, 1)); }
.chip > b { font-weight: 400; color: var(--w-gold-hi, #e6c98a); }
.chip.off { opacity: 0.45; text-decoration: line-through; }
.total { margin-left: auto; font-size: var(--w-fs-xs); font-variant-numeric: tabular-nums; white-space: nowrap; }
.negText { color: #e09080 !important; }
.list { flex: 1 1 auto; min-height: 0; overflow-y: auto; scrollbar-gutter: stable; display: flex; flex-direction: column; gap: 2px; }
.drop { display: flex; align-items: center; gap: 4px; padding: 1px 4px; border-left: 3px solid transparent; border-radius: 2px; cursor: pointer; }
.drop:hover, .drop.focus { background: rgba(255, 255, 255, 0.05); }
.drop.focus { box-shadow: inset 0 0 0 1px var(--w-accent, #c8a565); }
.drop.ghost { opacity: 0.45; }
.dropLabel { flex: 1 1 auto; min-width: 0; display: flex; align-items: center; gap: 3px; overflow: hidden; }
.mark { font-size: calc(11px * var(--w-text-scale, 1)); }
.dropPts { flex: 0 0 auto; font-size: calc(11px * var(--w-text-scale, 1)); color: var(--w-gold-hi, #e6c98a); font-variant-numeric: tabular-nums; }

/* looks */
.looks { display: flex; flex-direction: column; gap: 4px; }
.lookLine { display: grid; grid-template-columns: 6.5rem 1fr; gap: 6px; align-items: start; padding: 3px; border-radius: var(--w-r-sm); outline: 1px dashed transparent; background: rgba(0, 0, 0, 0.22); }
.lookLine.lookOver { outline-color: var(--w-accent); }
.lookName { font-size: var(--w-fs-xs); color: var(--w-fg); font-weight: 600; }
.lookChips { display: flex; flex-wrap: wrap; gap: 3px; align-items: center; }
.lookChip { position: relative; display: inline-flex; align-items: center; gap: 4px; font-size: var(--w-fs-xs); line-height: 1.5; padding: 0 6px; border-radius: var(--w-r-sm); background: var(--w-panel); border: 1px solid var(--w-line); cursor: grab; white-space: nowrap; }
.lookChip .chipX { display: none; }
.lookChip:hover .chipX, .lookChip:focus-within .chipX { display: inline; }
.lookDead { opacity: 0.45; }
.lookSw { width: 10px; height: 10px; border-radius: 2px; box-shadow: inset 0 0 0 1px #0008; }
.addWrap { position: relative; }
.lookAdd { cursor: pointer; color: var(--w-dim); border-style: dashed; }
.lookAdd:hover { color: var(--w-fg); }
.addMenu { position: absolute; left: 0; top: 100%; z-index: 5; margin-top: 2px; display: flex; flex-direction: column; min-width: 9rem; padding: 3px; border-radius: var(--w-r-sm); background: var(--w-panel); border: 1px solid var(--w-line); box-shadow: 0 4px 12px rgba(0, 0, 0, 0.5); }
.addMenu > button { display: flex; align-items: center; gap: 5px; border: 0; background: none; color: var(--w-fg); font-size: var(--w-fs-xs); padding: 1px 4px; text-align: left; border-radius: var(--w-r-sm); cursor: pointer; }
.addMenu > button:hover { background: var(--w-panel-2); }

/* segmented buttons */
.seg { display: inline-flex; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); overflow: hidden; }
.seg > button { border: 0; background: none; color: var(--w-dim); font-size: var(--w-fs-xs); padding: 1px 7px; cursor: pointer; white-space: nowrap; }
.seg > button + button { border-left: 1px solid var(--w-line); }
.seg > button:hover { color: var(--w-fg); }
.seg > button.segOn { background: var(--w-panel-2); color: var(--w-gold-hi, #e6c98a); box-shadow: inset 0 -2px 0 var(--w-accent); }

@container (max-width: 760px) {
  .top4, .marks { columns: 2; }
}
</style>
