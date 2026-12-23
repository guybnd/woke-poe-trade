<template>
  <div ref="root" :class="$style.root" data-base-ranks data-goto-spot="gear-ranks" @pointerdown="active = true">
    <p v-if="config.presets.weights.on" class="w-dim text-xs" :class="$style.over" data-gear-weights-note>
      A move here also sets the base's rank for the score (Gear › Rare gear).
    </p>
    <!-- Ranks you picked on a test drop (Gear › Rare gear), shown here with the rest of the ranks (Guy 2026-11-30). -->
    <div v-if="ownRanks.length || ownExtra.length" :class="$style.ownRanks" data-gear-own-ranks>
      <span class="w-dim text-xs" title="Ranks you set on a test drop in Rare gear, and your extra scores"><i class="fas fa-user" /> Your ranks</span>
      <span v-for="r in ownRanks" :key="r.name" v-item-tip="{ name: r.name }" :class="$style.ownRank">{{ r.name }} <b>{{ OWN_RANK_TEXT[r.to] ?? r.to }}</b>
        <button type="button" :aria-label="`Back to the filter's rank for ${r.name}`" :title="`Back to the filter's rank for ${r.name}`" @click="dropOwnRank(r.name)"><i class="fas fa-xmark" /></button>
      </span>
      <span v-for="r in ownExtra" :key="`x:${r.name}`" v-item-tip="r.cls ? null : { name: r.name }" :class="$style.ownRank" data-own-extra>{{ r.cls ? `All ${r.name}` : r.name }} <b :class="r.pts > 0 ? $style.up : $style.down">{{ signed(r.pts) }}</b>
        <button type="button" :aria-label="`No extra score for ${r.name}`" :title="`No extra score for ${r.name}`" @click="setExtra(config, [r.name], 0)"><i class="fas fa-xmark" /></button>
      </span>
      <button type="button" :class="$style.ownReset" title="Back to the filter's ranks, no extra scores" @click="resetOwn"><i class="fas fa-rotate-left" /> All</button>
    </div>

    <div :class="$style.bar" data-layout-ok-rules="row-wrap" data-layout-ok="with bases picked, the bulk buttons wrap under the search in a narrow editor (flex-wrap)">
      <WField v-model="search" placeholder="Find a base…" style="width: 10rem;" aria-label="Find a base" />
      <span class="w-seg" data-gear-defences>
        <button type="button" :aria-pressed="!def" title="Every armour" @click="def = null">All</button>
        <button v-for="d in DEFENCES" :key="d" type="button" :aria-pressed="def === d" :title="`${d} armour: needs ${DEFENCE_ATTR[d]}. Weapons and jewellery stay as they are.`" @click="def = def === d ? null : d">
          <span v-for="part in d.split('/')" :key="part" :class="$style.dot" :style="{ background: DEFENCE_COLOURS[part] }" />{{ d }}
        </button>
      </span>
      <span style="flex: 1;" />
      <span v-if="picked.length" :class="$style.bulk" data-base-bulk>
        <span>{{ picked.length }} picked</span>
        <span class="w-seg">
          <button v-for="k in bulkChoices" :key="k" type="button" :title="`${LANE_BY_KEY[k].label} · ${LANE_BY_KEY[k].key1}`" :aria-label="`Picked to ${LANE_BY_KEY[k].label}`" @click="moveBases([...picked], k)"><RankGlyph :glyph="LANE_BY_KEY[k].glyph" :colour="LANE_BY_KEY[k].colour" /></button>
        </span>
        <ExtraScore v-if="scored" :value="pickedExtra ?? 0" :mixed="pickedExtra == null" label="Extra score for the picked" :title="pickedExtra == null ? 'Extra score: the picked have different ones' : 'Extra score, on top of the rank'" data-bulk-extra @set="n => setExtra(config, picked, n)" @step="n => stepExtra(config, picked, n)" />
        <button type="button" :class="$style.ib" title="Add the picked to Build" aria-label="Add the picked to Build" @click="buildMove([...picked], true)"><RankGlyph glyph="pob" colour="#7fd6a4" /></button>
        <button type="button" :class="$style.ib" title="Clear the picks · Esc" aria-label="Clear the picks" @click="clearPicks"><i class="fas fa-xmark" /></button>
      </span>
      <template v-else>
        <span :class="$style.build" :title="buildName ? `${buildCount} rare bases from ${buildName}` : 'Link a PoB build to fill Build'">
          <RankGlyph glyph="pob" colour="#7fd6a4" />{{ buildName ? buildName : 'No build' }}
        </span>
        <WToggle v-if="buildName" :model-value="g.build.auto" @update:model-value="v => change(x => { x.build.auto = v })">Take its rare bases</WToggle>
        <WButton v-if="buildName && offBuild.length" size="sm" :title="offBuild.slice(0, 12).join(', ')" @click="neverOffBuild">{{ offBuild.length }} off-build to Never</WButton>
      </template>
      <button type="button" :class="$style.ib" :disabled="!movedCount" title="Reset ranks" aria-label="Reset ranks" @click="change(x => { x.moves = {} })"><i class="fas fa-rotate-left" /></button>
    </div>

    <div :class="$style.body">
      <div :class="$style.left">
        <div :class="$style.doll">
          <button type="button" :class="[$style.slot, $style.all, !slot && !kind && $style.on]" :aria-pressed="!slot && !kind" :title="`All gear · ${universe.length}`" data-doll-slot="all" @click="slot = null; kind = null">All</button>
          <button v-for="d in DOLL" :key="d.key" type="button" :class="[$style.slot, slotOn(d) && $style.on]" :aria-pressed="slotOn(d)" :data-doll-slot="slotKey(d.key)"
            :title="`${d.label} · ${inCats(d.cats).length}`" :style="{ left: `${6 + d.x * U}px`, top: `${6 + d.y * U}px`, width: `${d.w * U - 2}px`, height: `${d.h * U - 2}px` }" @click="pickSlot(d)">
            <img v-if="slotArt(d)" :src="slotArt(d)!" alt="" :style="{ maxWidth: `${d.w * U - 8}px`, maxHeight: `${d.h * U - 8}px` }">
            <span :class="$style.mix"><i v-for="m in mixOf(inCats(d.cats))" :key="m.key" :style="{ width: `${m.pct}%`, background: m.colour }" /></span>
          </button>
        </div>
        <div :class="$style.kinds">
          <button v-for="k in KIND_ROW" :key="k" type="button" :class="[$style.kind, kind === k && $style.on]" :aria-pressed="kind === k" :title="`${kindLabel(k)} · ${inCats([k]).length}`" :data-kind="k" @click="pickKind(k)">
            <img v-if="kindIcon(k)" :src="kindIcon(k)!" alt="">
          </button>
        </div>
        <div :class="$style.legend">
          <div v-for="l in LANES" :key="l.key" role="button" tabindex="0" :class="[$style.lane, rf === l.key && $style.laneOn, brush === l.key && $style.brushOn, dropOver === l.key && $style.dropOver]" :style="{ '--c': l.colour }"
            :data-lane="l.key" :aria-pressed="rf === l.key" :title="rf === l.key ? 'Show every rank' : `Show only ${l.label}`"
            @click="rf = rf === l.key ? null : l.key" @keydown.enter.prevent="rf = rf === l.key ? null : l.key"
            @dragover="onDragOver($event, l.key)" @dragleave="dropOver = null" @drop="onDrop($event, l.key)">
            <RankGlyph :glyph="l.glyph" :colour="l.colour" />
            <span>{{ l.label }}</span>
            <b>{{ laneCount(l.key) }}</b>
            <button v-if="l.key !== 'build'" type="button" :class="$style.brush" :aria-pressed="brush === l.key"
              :title="picked.length ? `Rank the ${picked.length} picked ${l.label}` : `Paint ${l.label}: click or sweep bases · key ${l.key1}`" :aria-label="`Paint ${l.label}`" @click.stop="onBrush(l.key as RankLane)">
              <i class="fas fa-paintbrush" />
            </button>
            <span v-else :class="$style.brush" />
          </div>
        </div>
      </div>

      <div :class="$style.ladder">
        <div :class="$style.head">
          <img v-if="headArt" :src="headArt" alt="" :class="$style.headArt">
          <span :class="$style.title">{{ title }}</span>
          <span class="w-faint text-xs">{{ viewBases.length }} bases</span>
          <span style="flex: 1;" />
          <span v-if="!scored && extraAsked" class="w-dim text-xs" data-goto-spot="base-extra">Extra scores need Rare gear's score on</span>
          <span v-if="scored && scopeCls.length" :class="$style.clsExtra" data-class-extra data-goto-spot="base-extra">
            <span class="w-dim text-xs">Extra score for all</span>
            <ExtraScore :value="clsExtra ?? 0" :mixed="clsExtra == null" :label="`Extra score for all ${title}`" :title="clsExtra == null ? 'These classes have different extra scores' : `Extra score for every base in ${scopeCls.join(', ')}. A base's own adds to it.`" @set="n => setExtra(config, scopeCls, n)" @step="n => stepExtra(config, scopeCls, n)" />
          </span>
          <button type="button" :class="$style.ib" title="Pick every base shown · Ctrl+A" aria-label="Pick every base shown" @click="pickAll"><i class="fas fa-layer-group" /></button>
          <span class="w-seg">
            <button v-for="v in LEVELS" :key="v" type="button" :aria-pressed="lvl === v" title="Drop level" @click="lvl = v">{{ v ? `${v}+` : 'All' }}</button>
          </span>
        </div>
        <div ref="rowsEl" :class="[$style.rows, brush && $style.painting]" class="w-scroll" :style="{ '--ranks': rankCols, ...(brush ? { '--bc': LANE_BY_KEY[brush].colour } : {}) }" data-base-rows
          @mousedown="onBoxStart">
          <div v-if="shownRows.some(r => r.kind === 'base')" :class="[$style.row, $style.colHead]" data-base-columns>
            <span /><span>Base</span>
            <span :class="$style.lvl" title="Drop level: the lowest area level it drops in">Level</span>
            <span />
            <span style="text-align: center;" title="In your Build">Build</span>
            <span style="text-align: right;"><span v-if="scored" title="Extra score in points, on top of the rank">Extra</span></span>
            <span :class="$style.rankHead" title="Its rank in the filter">Rank</span>
          </div>
          <template v-for="r in shownRows" :key="r.id">
            <div v-if="r.kind === 'group'" role="button" tabindex="0" :class="[$style.row, $style.group]" :aria-expanded="openGroups.has(r.key)" :data-group="r.key"
              @click="toggleSet(openGroups, r.key)" @keydown.enter.prevent="toggleSet(openGroups, r.key)">
              <img v-if="r.art" :src="r.art" alt="" :class="$style.art">
              <span :class="$style.famName"><WFoldCaret :open="openGroups.has(r.key)" />{{ r.label }}<span class="w-faint text-xs">{{ r.count }}</span></span>
              <span :class="$style.mixBar"><i v-for="m in mixOf(r.all)" :key="m.key" :style="{ width: `${m.pct}%`, background: m.colour }" /></span>
            </div>
            <div v-else-if="r.kind === 'family'" role="button" tabindex="0" :class="[$style.row, $style.fam, r.bases.every(b => picked.includes(b)) && $style.picked]" :style="{ '--c': LANE_BY_KEY[laneOfB(r.bases[0])].colour }"
              :data-family="r.family.id" :aria-expanded="openFams.has(r.key)" :draggable="!brush" :title="`${r.family.label}: ${r.bases.length} bases. Click to open; its ranks set them all.`"
              @click="onFamily(r)" @keydown.enter.prevent="toggleSet(openFams, r.key)" @dragstart="onDragStart($event, r.bases)" @dragend="onDragEnd">
              <img v-if="info(r.bases[0]).icon" :src="info(r.bases[0]).icon!" alt="" :class="$style.art">
              <span :class="$style.famName"><WFoldCaret :open="openFams.has(r.key)" />{{ r.family.label }}<span class="w-faint text-xs">{{ r.bases.length }}</span></span>
              <span class="w-seg" :class="$style.choices" @click.stop>
                <button v-for="k in choicesFor(r.bases.every(b => exotics.has(b)))" :key="k" type="button" :aria-pressed="r.bases.every(b => laneOfB(b) === k)" :style="{ '--c': LANE_BY_KEY[k].colour }"
                  :title="`${LANE_BY_KEY[k].label}: all ${r.bases.length}`" :aria-label="`${r.family.label} to ${LANE_BY_KEY[k].label}`" @click="moveBases(r.bases, k)">
                  <RankGlyph :glyph="LANE_BY_KEY[k].glyph" :colour="r.bases.every(b => laneOfB(b) === k) ? LANE_BY_KEY[k].colour : '#8a7a60'" />
                </button>
              </span>
            </div>
            <div v-else v-item-tip="{ name: r.base, note: baseNote(r.base) }" role="button" tabindex="0" :class="[$style.row, r.inFam && $style.kid, picked.includes(r.base) && $style.picked]" :style="{ '--c': LANE_BY_KEY[laneOfB(r.base)].colour }"
              :data-base="r.base" :data-lane-now="laneOfB(r.base)" :aria-pressed="picked.includes(r.base)" :draggable="!brush"
              @click="onRow(r.base, $event)" @mouseenter="onSweep(r.base, $event)" @dragstart="onDragStart($event, picked.includes(r.base) ? [...picked] : [r.base])" @dragend="onDragEnd">
              <img v-if="info(r.base).icon" :src="info(r.base).icon!" alt="" :class="$style.art">
              <span :class="$style.name">{{ r.base }}</span>
              <span :class="$style.lvl">{{ info(r.base).dropLevel ?? '' }}</span>
              <span :class="$style.defs"><span v-for="part in defParts(r.base)" :key="part" :class="$style.dot" :style="{ background: DEFENCE_COLOURS[part] }" /></span>
              <button type="button" :class="[$style.pob, inBuild.has(r.base) && $style.pobOn]" :aria-pressed="inBuild.has(r.base)" :title="inBuild.has(r.base) ? 'Take out of Build' : 'Add to Build'" :aria-label="`${r.base}: ${inBuild.has(r.base) ? 'out of' : 'into'} Build`" @click.stop="buildMove(picked.includes(r.base) ? [...picked] : [r.base], !inBuild.has(r.base))">
                <RankGlyph glyph="pob" :colour="inBuild.has(r.base) ? '#7fd6a4' : '#5a5040'" />
              </button>
              <span v-if="scored" :class="[$style.extra, extraOf(r.base) > 0 && $style.up, extraOf(r.base) < 0 && $style.down, !extraOf(r.base) && $style.noExtra]" data-row-extra @click.stop @mousedown.stop>
                <ClickNum :value="extraOf(r.base)" signed clearable :always="picked.length > 1 && picked.includes(r.base)" :step="1" :label="`Extra score for ${r.base}`" title="Extra score, on top of the rank" :style="{ width: `${String(extraOf(r.base)).length + 0.3}ch` }" @set="n => setExtra(config, picked.includes(r.base) ? picked : [r.base], n)" @clear="setExtra(config, picked.includes(r.base) ? picked : [r.base], 0)" />
              </span>
              <span v-else />
              <span class="w-seg" :class="$style.choices" @click.stop>
                <button v-for="k in choicesFor(exotics.has(r.base))" :key="k" type="button" :aria-pressed="laneOfB(r.base) === k" :style="{ '--c': LANE_BY_KEY[k].colour }" :title="LANE_BY_KEY[k].label" :aria-label="`${r.base} to ${LANE_BY_KEY[k].label}`"
                  @click="moveBases(picked.includes(r.base) ? [...picked] : [r.base], k)">
                  <RankGlyph :glyph="LANE_BY_KEY[k].glyph" :colour="laneOfB(r.base) === k ? LANE_BY_KEY[k].colour : '#8a7a60'" />
                </button>
              </span>
            </div>
          </template>
          <button v-if="rows.length > cap" type="button" :class="$style.more" @click="cap += 300">+{{ rows.length - cap }}</button>
          <div v-if="!rows.length" class="w-faint text-xs" style="padding: 8px;">No bases here.</div>
        </div>
      </div>
    </div>
    <div v-if="box" :class="$style.marq" :style="box.style" />
  </div>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, useCssModule, watch } from 'vue'
import { isExoticLane, moveExotics, moveWeightRanks, setExtra, stepExtra, valuableExotics } from './weight-rank'
import { WButton, WField, WToggle, vItemTip } from '../ui'
import { hideTip } from '../ui/tooltip/tooltip'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import { RANKS, buildBases, exoticBases, laneOf, rankLists, rankSource, takeOver } from './gear'
import type { GearSettings, Lane } from './gear'
import { DEFENCES, DEFENCE_ATTR, DEFENCE_COLOURS, UNIQUE_ONLY, allGearBases, baseInfo, kindIcon } from './gear-bases'
import type { BaseInfo, Defence } from './gear-bases'
import { familyOf, foldFamilies } from './base-families'
import type { Family } from './base-families'
import { tierLabel } from './names'
import type { GearMove } from './gear-drop'
import { baseExtraAsk } from './gear-drag'
import { gearClasses } from './weights'
import WFoldCaret from '../ui/WFoldCaret.vue'
import RankGlyph from './RankGlyph.vue'
import ClickNum from './ClickNum.vue'
import ExtraScore from './ExtraScore.vue'
import { LANES, LANE_BY_KEY, catsOf, gearView, kindLabel, choicesFor, laneOfKey, movesFor, slotKey, sortBases } from './base-ranks-view'
import type { DollSlot, RankLane } from './base-ranks-view'

const props = defineProps<{ store: LootFilterStore, config: LootFilterWidget }>()
const useCss = useCssModule()
const U = 30
const LEVELS = [0, 60, 68]
// Per game (gearView): PoE 2's weapon categories differ.
const view = computed(() => gearView())
const DOLL = computed(() => view.value.doll)
const KIND_ROW = computed(() => view.value.kindRow)

const g = computed(() => props.config.presets.gear)
const info = (b: string): BaseInfo => baseInfo(b)
const source = computed(() => props.store.doc.value ? rankSource(props.store.doc.value) : null)
const lists = computed(() => source.value ? rankLists(source.value, g.value) : { r1: [], r2: [], r3: [], never: [] })
const buildName = computed(() => props.store.buildInput.value?.buildName ?? '')
const autoBases = computed(() => props.store.buildInput.value?.rareBases ?? [])
const build = computed(() => buildBases(g.value, autoBases.value))
const inBuild = computed(() => new Set(build.value))
const buildCount = computed(() => build.value.length)
const movedCount = computed(() => Object.keys(g.value.moves).length)
const exotics = computed(() => props.store.doc.value ? exoticBases(props.store.doc.value) : new Map<string, string[]>())
const universe = computed(() => {
  const set = new Set(allGearBases())
  for (const r of RANKS) lists.value[r].forEach(b => set.add(b))
  return [...set].filter(b => info(b).slot)
})

// Every base's lane, as the old columns had them.
const laneMap = computed(() => {
  const out = new Map<string, RankLane>()
  for (const r of RANKS) for (const b of lists.value[r]) out.set(b, r)
  for (const b of lists.value.never) out.set(b, 'never')
  const exotic = [...exotics.value.keys()].filter(b => !out.has(b))
  const doc = props.store.doc.value
  const hi = doc ? valuableExotics(doc, props.config.presets.weights.ranks, exotic) : new Set<string>()
  for (const b of exotic) out.set(b, hi.has(b) ? 'exotichi' : 'exotic')
  return out
})
const laneOfB = (b: string): RankLane => laneMap.value.get(b) ?? 'none'

// Takes the filter's numbers first, so the first change is the only change.
function change (fn: (x: GearSettings) => void) {
  const x = g.value
  const doc = props.store.doc.value
  if (doc) takeOver(x, doc)
  else x.on = true
  fn(x)
}
function applyMove (x: GearSettings, lane: GearMove, bases: string[]) {
  if (isExoticLane(lane)) {
    moveExotics(props.store, props.config, bases.filter(b => exotics.value.has(b)), lane)
    return
  }
  if (lane === 'build') {
    x.build.removed = x.build.removed.filter(b => !bases.includes(b))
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
    // Back where the filter had it: no move to remember.
    const orig = source.value ? laneOf(source.value, { ...x, moves: {} }, b) : 'none'
    if (orig !== lane) moves[b] = lane
  }
  x.moves = moves
  moveWeightRanks(props.store, props.config, bases, lane)
}
// A rank for these bases: each takes the moves from its own lane.
function moveBases (bases: string[], to: RankLane, keepPicks = false) {
  const plan = new Map<string, string[]>()
  for (const b of bases) {
    const ms = movesFor(laneOfB(b), to, exotics.value.has(b))
    if (ms.length) plan.set(ms.join(','), [...(plan.get(ms.join(',')) ?? []), b])
  }
  if (plan.size) change(x => { for (const [ms, bs] of plan) for (const m of ms.split(',')) applyMove(x, m as GearMove, bs) })
  if (!keepPicks) clearPicks()
}
function buildMove (bases: string[], into: boolean) {
  change(x => { applyMove(x, into ? 'build' : 'unbuild', bases) })
}

// ---- What the ladder shows ----
const search = ref('')
const def = ref<Defence | null>(null)
const lvl = ref(0)
const slot = ref<string | null>(null)
const kind = ref<string | null>(null)
const rf = ref<RankLane | 'build' | null>(null)
const ARMOUR = new Set(['Helmet', 'Body Armour', 'Gloves', 'Boots', 'Shield'])
const inCats = (cats: string[]) => universe.value.filter(b => cats.includes(info(b).category ?? ''))
function passes (b: string): boolean {
  const i = info(b)
  if (search.value.trim() && !b.toLowerCase().includes(search.value.trim().toLowerCase())) return false
  // The armour pick narrows armour only: weapons and jewellery keep showing.
  if (def.value && ARMOUR.has(i.category ?? '') && i.defence !== def.value) return false
  if (lvl.value && (i.dropLevel ?? 0) < lvl.value) return false
  return true
}
const scope = computed(() => { const cats = catsOf(slot.value, kind.value); return cats ? inCats(cats) : universe.value })
const viewBases = computed(() => {
  const list = scope.value.filter(passes)
  if (rf.value === 'build') return list.filter(b => inBuild.value.has(b))
  return rf.value ? list.filter(b => laneOfB(b) === rf.value) : list
})
const laneCount = (k: RankLane | 'build') => k === 'build' ? scope.value.filter(b => inBuild.value.has(b)).length : scope.value.filter(b => laneOfB(b) === k).length
const title = computed(() => kind.value ? kindLabel(kind.value) : slot.value === 'weapon' ? 'Weapons' : slot.value ? DOLL.value.find(d => slotKey(d.key) === slot.value)?.label ?? '' : 'All gear')
const headArt = computed(() => slot.value || kind.value ? topArt(scope.value) : null)
const slotOn = (d: DollSlot) => d.key === 'weapon' ? slot.value === 'weapon' || WEAPON_SET.value.has(kind.value ?? '') : !kind.value && slot.value === slotKey(d.key)
const WEAPON_SET = computed(() => new Set(view.value.weapons))
function pickSlot (d: DollSlot) {
  const k = slotKey(d.key)
  slot.value = slot.value === k && !kind.value ? null : k
  kind.value = null
}
function pickKind (k: string) {
  kind.value = kind.value === k ? null : k
  slot.value = WEAPON_SET.value.has(k) ? 'weapon' : kind.value ? null : slot.value
}
// A slot's picture: its best ranked base with art.
function topArt (list: string[]): string | null {
  const order = ['exotichi', 'exotic', 'r1', 'r2', 'r3', 'none', 'never']
  const best = [...list].filter(b => info(b).icon).sort((a, b) => order.indexOf(laneOfB(a)) - order.indexOf(laneOfB(b)) || (info(b).dropLevel ?? 0) - (info(a).dropLevel ?? 0))[0]
  return best ? info(best).icon : null
}
const slotArt = (d: DollSlot) => d.key === 'weapon' ? kindIcon(view.value.weaponArt) : topArt(inCats(d.cats))
function mixOf (list: string[]) {
  const n = list.length || 1
  return LANES.filter(l => l.key !== 'build').map(l => ({ key: l.key, colour: l.colour, pct: list.filter(b => laneOfB(b) === l.key).length / n * 100 })).filter(m => m.pct)
}
const defParts = (b: string) => { const d = info(b).defence; return !d ? [] : d === 'All' ? ['AR', 'EV', 'ES'] : d.split('/') }

// While painting, rows keep the places they had when the brush was picked.
const frozen = ref<Map<string, RankLane> | null>(null)
const sortLane = (b: string) => frozen.value?.get(b) ?? laneOfB(b)
const level = (b: string) => info(b).dropLevel ?? 0

type Row = { kind: 'base', id: string, base: string, inFam: boolean }
  | { kind: 'family', id: string, key: string, family: Family, bases: string[] }
  | { kind: 'group', id: string, key: string, label: string, art: string | null, count: number, all: string[] }
const openGroups = ref(new Set<string>(['helm']))
const openFams = ref(new Set<string>())
function toggleSet (s: Set<string>, k: string) { if (!s.delete(k)) s.add(k) }
// Families of 3 or more in one rank fold into one row (Guy, 2026-11-28).
function folded (bases: string[], where: string): Row[] {
  const sorted = sortBases(bases, sortLane, level)
  const byLane = new Map<string, string[]>()
  for (const b of sorted) byLane.set(sortLane(b), [...(byLane.get(sortLane(b)) ?? []), b])
  return [...byLane.entries()].flatMap(([lane, bs]) => foldFamilies(bs, b => familyOf(b, info(b).icon)).flatMap((r): Row[] => {
    if (r.kind === 'base') return [{ kind: 'base', id: `${where}:${r.base}`, base: r.base, inFam: false }]
    const key = `${where}:${lane}:${r.family.id}`
    return [{ kind: 'family', id: key, key, family: r.family, bases: r.bases }, ...(openFams.value.has(key) ? r.bases.map(base => ({ kind: 'base' as const, id: `${key}:${base}`, base, inFam: true })) : [])]
  }))
}
const rows = computed<Row[]>(() => {
  const list = viewBases.value
  // A slot, a kind, a rank or a search shows one list; All gear folds by category.
  if (slot.value || kind.value || rf.value || search.value.trim()) return folded(list, 'one')
  return view.value.groups.flatMap((grp): Row[] => {
    const mine = list.filter(b => grp.cats.includes(info(b).category ?? ''))
    if (!mine.length) return []
    const all = inCats(grp.cats)
    const head: Row = { kind: 'group', id: `g:${grp.key}`, key: grp.key, label: grp.label, art: topArt(all), count: mine.length, all }
    return [head, ...(openGroups.value.has(grp.key) ? folded(mine, grp.key) : [])]
  })
})
const cap = ref(300)
watch([slot, kind, rf, search, def, lvl], () => { cap.value = 300 })
const shownRows = computed(() => rows.value.slice(0, cap.value))
// The most rank buttons a listed base has (exotic ones have more), so every
// row's columns line up (Guy 2026-12-24) and stay put as groups unfold.
const rankCols = computed(() => viewBases.value.some(b => exotics.value.has(b)) ? choicesFor(true).length : choicesFor(false).length)
// The bases on screen, in order (for shift runs, Ctrl+A and the box).
const onScreen = computed(() => shownRows.value.flatMap(r => r.kind === 'base' ? [r.base] : r.kind === 'family' && !openFams.value.has(r.key) ? r.bases : []))

function baseNote (b: string): string {
  const lane = LANE_BY_KEY[laneOfB(b)]
  const parts = [lane.label]
  if (scored.value && extraOf(b)) parts.push(`extra score ${signed(extraOf(b))}`)
  const cls = baseInfo(b).cls
  if (scored.value && cls && extraOf(cls)) parts.push(`all ${cls} ${signed(extraOf(cls))}`)
  // Ring, Ruby Amulet: only ever their unique (poewiki), so a rank changes nothing.
  if (UNIQUE_ONLY[b]) parts.push(`only exists as ${UNIQUE_ONLY[b]}, never drops as a base`)
  if (inBuild.value.has(b)) parts.push('in Build')
  if (g.value.moves[b] && source.value) {
    const orig = RANKS.find(r => source.value!.ranks[r].includes(b))
    parts.push(`was ${orig ? LANE_BY_KEY[orig].label : 'Unranked'}`)
  }
  const fam = familyOf(b, info(b).icon)
  if (fam) parts.push(fam.label)
  const ex = exotics.value.get(b)
  if (ex) parts.push(`the Exotic bases rules show it first (${ex.map(tierLabel).join(', ')})`)
  return parts.join(' · ')
}

// ---- Picks: click, shift-click a run, Ctrl+A, a box ----
const picked = ref<string[]>([])
let anchor: string | null = null
function clearPicks () { picked.value = []; anchor = null }
// ---- A base's own extra score, on top of its rank's (Rare gear on only) ----
const scored = computed(() => props.config.presets.weights.on)
const extraOf = (b: string) => props.config.presets.weights.extra?.[b] ?? 0
const signed = (p: number) => p > 0 ? `+${p}` : String(p)
// The picked bases' extra score, null when they differ.
const pickedExtra = computed(() => { const all = new Set(picked.value.map(extraOf)); return all.size === 1 ? [...all][0] : null })
const ownExtra = computed(() => scored.value ? Object.entries(props.config.presets.weights.extra ?? {}).map(([name, pts]) => ({ name, pts, cls: gearClasses().includes(name) })).sort((x, y) => Number(y.cls) - Number(x.cls) || x.name.localeCompare(y.name)) : [])
// The classes the list is on (a slot or a kind), and their extra score: null when they differ.
const scopeCls = computed(() => slot.value || kind.value ? [...new Set(scope.value.map(b => baseInfo(b).cls).filter((c): c is string => !!c && gearClasses().includes(c)))] : [])
const clsExtra = computed(() => { const all = new Set(scopeCls.value.map(extraOf)); return all.size === 1 ? [...all][0] : null })
// What's new's Show me: a class, where the number for all of it shows.
const extraAsked = ref(false)
watch(baseExtraAsk, at => {
  if (Date.now() - at > 15_000) return
  extraAsked.value = true
  slot.value = 'weapon'
  kind.value = 'Bow'
}, { immediate: true })
const bulkChoices = computed(() => choicesFor(picked.value.length > 0 && picked.value.every(b => exotics.value.has(b))))
function onRow (b: string, e: MouseEvent) {
  if (brush.value) { moveBases([b], brush.value, true); return }
  const list = onScreen.value
  if (e.shiftKey && anchor && list.includes(anchor)) {
    const [a, z] = [list.indexOf(anchor), list.indexOf(b)].sort((x, y) => x - y)
    picked.value = [...new Set([...picked.value, ...list.slice(a, z + 1)])]
  } else picked.value = picked.value.includes(b) ? picked.value.filter(x => x !== b) : [...picked.value, b]
  anchor = b
}
function onFamily (r: { key: string, bases: string[] }) {
  if (brush.value) { moveBases(r.bases, brush.value, true); return }
  toggleSet(openFams.value, r.key)
}
function pickAll () { picked.value = [...new Set([...picked.value, ...onScreen.value])] }

// ---- The brush: paint a rank by clicking or sweeping rows ----
const brush = ref<RankLane | null>(null)
let sweeping = false
function onBrush (k: RankLane) {
  if (picked.value.length) { moveBases([...picked.value], k); return }
  brush.value = brush.value === k ? null : k
  frozen.value = brush.value ? new Map(universe.value.map(b => [b, laneOfB(b)])) : null
}
function onSweep (b: string, e: MouseEvent) {
  // Let go somewhere that never told us (Alt+Tab, the game taking over).
  if (!(e.buttons & 1)) sweeping = false
  if (sweeping && brush.value && laneOfB(b) !== brush.value) moveBases([b], brush.value, true)
}

// ---- Box pick over empty ground ----
const rowsEl = ref<HTMLElement | null>(null)
const box = ref<{ x: number, y: number, x2: number, y2: number, style: Record<string, string> } | null>(null)
function onBoxStart (e: MouseEvent) {
  if (e.button !== 0) return
  if (brush.value) { if ((e.target as HTMLElement).closest('[data-base]')) sweeping = true; return }
  if ((e.target as HTMLElement).closest('[data-base],[data-family],[data-group],button')) return
  box.value = { x: e.clientX, y: e.clientY, x2: e.clientX, y2: e.clientY, style: {} }
  e.preventDefault()
}
function onMove (e: MouseEvent) {
  const b = box.value
  if (!b) return
  if (!(e.buttons & 1)) { box.value = null; return }
  b.x2 = e.clientX
  b.y2 = e.clientY
  b.style = { left: `${Math.min(b.x, b.x2)}px`, top: `${Math.min(b.y, b.y2)}px`, width: `${Math.abs(b.x2 - b.x)}px`, height: `${Math.abs(b.y2 - b.y)}px` }
}
function onUp (e: MouseEvent) {
  sweeping = false
  const b = box.value
  if (!b) return
  box.value = null
  const l = Math.min(b.x, b.x2); const r = Math.max(b.x, b.x2); const t = Math.min(b.y, b.y2); const bt = Math.max(b.y, b.y2)
  if (r - l < 4 && bt - t < 4) return
  const hit: string[] = []
  for (const el of rowsEl.value?.querySelectorAll<HTMLElement>('[data-base]') ?? []) {
    const q = el.getBoundingClientRect()
    if (q.right > l && q.left < r && q.bottom > t && q.top < bt) hit.push(el.dataset.base!)
  }
  picked.value = e.shiftKey ? [...new Set([...picked.value, ...hit])] : hit
}

// ---- Keys, while you're on the page ----
const root = ref<HTMLElement | null>(null)
const active = ref(false)
function onKey (e: KeyboardEvent) {
  if (!active.value || !root.value?.isConnected) return
  if ((e.target as HTMLElement | null)?.closest('input,textarea,select,[contenteditable]')) return
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'a') { e.preventDefault(); pickAll(); return }
  if (e.key === 'Escape') { if (picked.value.length || brush.value) { e.preventDefault(); e.stopPropagation() } clearPicks(); brush.value = null; frozen.value = null; return }
  const k = laneOfKey(e.code, e.shiftKey)
  if (!k || !picked.value.length) return
  e.preventDefault()
  moveBases([...picked.value], k)
}
function onDocDown (e: PointerEvent) { active.value = !!root.value?.contains(e.target as Node) }
onMounted(() => {
  window.addEventListener('keydown', onKey, true)
  window.addEventListener('mousemove', onMove)
  window.addEventListener('mouseup', onUp)
  document.addEventListener('pointerdown', onDocDown, true)
})
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKey, true)
  window.removeEventListener('mousemove', onMove)
  window.removeEventListener('mouseup', onUp)
  document.removeEventListener('pointerdown', onDocDown, true)
})

// ---- Drag rows onto a rank in the legend ----
const drag = ref<string[] | null>(null)
const dropOver = ref<string | null>(null)
function onDragStart (e: DragEvent, bases: string[]) {
  hideTip()
  drag.value = bases
  if (!e.dataTransfer) return
  e.dataTransfer.effectAllowed = 'move'
  // Not text/plain: dropped on a text box it would type the names in.
  e.dataTransfer.setData('application/x-woke-bases', bases.join('\n'))
  if (bases.length > 1) {
    const ghost = document.createElement('div')
    ghost.textContent = `${bases.length} bases`
    ghost.className = useCss.dragGhost
    document.body.appendChild(ghost)
    e.dataTransfer.setDragImage(ghost, 12, 12)
    setTimeout(() => { ghost.remove() }, 0)
  }
}
function onDragEnd () { drag.value = null; dropOver.value = null }
function onDragOver (e: DragEvent, k: string) {
  if (!drag.value) return
  e.preventDefault()
  if (e.dataTransfer) e.dataTransfer.dropEffect = 'move'
  dropOver.value = k
}
function onDrop (e: DragEvent, k: string) {
  const bases = drag.value
  onDragEnd()
  if (!bases) return
  e.preventDefault()
  if (k === 'build') buildMove(bases, true)
  else moveBases(bases, k as RankLane)
}

// Armour your build doesn't wear (by defence) and weapons it doesn't use.
const offBuild = computed(() => {
  const own = build.value.map(info)
  const wears = new Set(own.filter(i => i.defence).map(i => i.defence))
  const weapons = new Set(own.filter(i => i.slot && ['1H', '2H', 'Caster', 'Bow'].includes(i.slot)).map(i => i.slot))
  if (!wears.size && !weapons.size) return []
  return universe.value.filter(b => {
    if (lists.value.never.includes(b) || inBuild.value.has(b)) return false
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
function resetOwn () {
  const w = props.config.presets.weights
  w.ranks = Object.fromEntries(Object.entries(w.ranks).filter(([n]) => !isGearRank(n)))
  if (scored.value) w.extra = undefined
}
function dropOwnRank (name: string) {
  props.config.presets.weights.ranks = Object.fromEntries(Object.entries(props.config.presets.weights.ranks).filter(([n]) => n !== name))
}
</script>

<style module>
.root { display: flex; flex-direction: column; gap: 6px; min-height: 0; }
.over { margin: 0; padding: 4px 8px; border-left: 2px solid var(--w-accent); }
.ownRanks { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 6px; }
.ownRank { display: inline-flex; align-items: center; gap: 4px; font-size: var(--w-fs-xs); padding: 1px 2px 1px 6px; border-radius: var(--w-r-sm); background: var(--w-panel-2); }
.ownRank b { font-weight: 400; color: var(--w-gold-hi, #e6c98a); }
.ownRank button, .ownReset { border: 0; background: none; color: var(--w-dim); cursor: pointer; font-size: var(--w-fs-xs); }
.ownRank button:hover, .ownReset:hover { color: var(--w-fg); }
.bar { display: flex; align-items: center; gap: 6px; flex-wrap: wrap; }
.dot { display: inline-block; width: 7px; height: 7px; border-radius: 50%; margin-right: 2px; }
.ib { display: inline-flex; align-items: center; justify-content: center; min-width: 24px; height: 24px; padding: 0 4px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); color: var(--w-dim); cursor: pointer; }
.ib:hover:not(:disabled) { color: var(--w-gold-hi, #e6c98a); border-color: var(--w-accent); }
.ib:disabled { opacity: 0.4; cursor: default; }
.bulk { display: inline-flex; align-items: center; gap: 6px; padding: 1px 4px 1px 8px; border: 1px solid var(--w-gold, #c8a45c); background: rgb(200 164 92 / 10%); font-variant: small-caps; color: var(--w-gold-hi, #e6c98a); white-space: nowrap; }
.build { display: inline-flex; align-items: center; gap: 5px; font-size: var(--w-fs-xs); color: var(--w-dim); white-space: nowrap; }
.body { display: grid; grid-template-columns: 258px minmax(0, 1fr); gap: 8px; min-height: 0; flex: 1 1 auto; }
.left { display: flex; flex-direction: column; gap: 6px; }
.doll { position: relative; width: 252px; height: 224px; border: 1px solid var(--w-frame, #4a3a26); background: radial-gradient(ellipse at 50% 40%, #231d15, #0b0907 75%); }
.slot { position: absolute; display: flex; align-items: center; justify-content: center; padding: 0; border: 1px solid #3a3026; background: rgb(8 10 24 / 70%); cursor: pointer; }
.slot:hover { border-color: #c8c8c8; }
.slot img { object-fit: contain; }
.all { left: 6px; top: 6px; width: 56px; height: 26px; font-variant: small-caps; color: var(--w-gold-hi, #e6c98a); }
.on { border-color: var(--w-gold-hi, #e6c98a) !important; box-shadow: 0 0 10px rgb(230 200 138 / 45%), inset 0 0 10px rgb(230 200 138 / 25%); }
.mix { position: absolute; left: 0; right: 0; bottom: 0; height: 3px; display: flex; }
.mix i, .mixBar i { height: 100%; }
.kinds { display: grid; grid-template-columns: repeat(8, minmax(0, 1fr)); gap: 3px; width: 252px; }
.kind { height: 30px; display: flex; align-items: center; justify-content: center; padding: 0; border: 1px solid #2e261c; background: rgb(8 10 24 / 60%); cursor: pointer; }
.kind:hover { border-color: var(--w-accent); }
.kind img { max-width: 24px; max-height: 26px; object-fit: contain; }
.legend { display: flex; flex-direction: column; gap: 2px; width: 252px; }
.lane { display: flex; align-items: center; gap: 6px; padding: 1px 2px 1px 7px; border: 1px solid #241d15; border-left: 3px solid var(--c); font-variant: small-caps; color: var(--c); background: #100d0a; cursor: pointer; }
.lane:hover { background: #18130d; }
.lane b { margin-left: auto; font-weight: 400; font-size: var(--w-fs-xs); color: var(--w-dim); font-variant: normal; }
.laneOn { background: color-mix(in srgb, var(--c) 14%, #100d0a); box-shadow: inset 0 0 0 1px var(--c); }
.dropOver { outline: 2px solid var(--w-gold-hi, #e6c98a); }
.brush { display: inline-flex; align-items: center; justify-content: center; width: 22px; height: 20px; padding: 0; border: 1px solid transparent; background: none; color: #6d6458; cursor: pointer; font-size: var(--w-fs-xs); }
.brush:hover { color: var(--c); border-color: #3a3026; }
.brushOn .brush { color: var(--c); border-color: var(--c); }
.ladder { display: flex; flex-direction: column; min-height: 0; border: 1px solid var(--w-frame, #4a3a26); background: #0d0b08; }
.head { display: flex; align-items: center; gap: 8px; padding: 4px 8px; border-bottom: 1px solid #2a2218; background: linear-gradient(#1c1710, #120e0a); }
.headArt { width: 30px; height: 30px; object-fit: contain; }
.title { font-variant: small-caps; font-size: var(--w-fs-md); color: var(--w-gold-hi, #e6c98a); }
.rows { flex: 1 1 auto; min-height: 12rem; max-height: min(28rem, calc(62vh / var(--w-ui-scale, 1))); overflow-y: auto; }
:global([data-w-sized]) .rows { max-height: none; }
.painting { box-shadow: inset 0 0 0 1px var(--bc); }
.painting .row { cursor: crosshair; }
.row { display: grid; grid-template-columns: 30px minmax(0, 1fr) 34px 30px 30px 38px calc(var(--ranks, 5) * 24px + 2px); gap: 6px; align-items: center; min-height: 30px; padding: 1px 8px 1px 5px; border-left: 3px solid var(--c, transparent); border-bottom: 1px solid #17130e; cursor: pointer; user-select: none; }
.row:hover { background: rgb(255 255 255 / 4%); }
.picked { background: rgb(230 200 138 / 12%) !important; box-shadow: inset 0 0 0 1px var(--w-gold-hi, #e6c98a); }
.row.colHead { position: sticky; top: 0; z-index: 1; min-height: 22px; border-left-color: transparent; background: #14100c; color: var(--w-dim); font-size: var(--w-fs-xs); white-space: nowrap; cursor: default; }
.colHead .lvl { color: inherit; }
.rankHead { justify-self: center; }
.kid { padding-left: 19px; }
.kid { background: rgb(200 164 92 / 4%); }
.extra { justify-self: end; font-size: var(--w-fs-sm); color: var(--w-faint); }
.up, .ownRank b.up { color: #8fd18a; }
.down, .ownRank b.down { color: #e08a8a; }
/* None yet: there when you're on the row. */
.extra input:focus { min-width: 3.3ch; }
.clsExtra { display: inline-flex; align-items: center; gap: 6px; white-space: nowrap; }
.noExtra { opacity: 0; }
.row:hover .noExtra, .picked .noExtra, .noExtra:focus-within { opacity: 1; }
.fam, .group { grid-template-columns: 30px minmax(0, 1fr) auto; }
.group { border-left-color: #5a4630; background: linear-gradient(90deg, rgb(200 164 92 / 8%), transparent 60%); }
.famName { display: flex; align-items: center; gap: 6px; font-variant: small-caps; color: var(--w-gold-hi, #e6c98a); }
.mixBar { display: flex; width: 160px; height: 5px; box-shadow: 0 0 0 1px #000; }
.art { width: 28px; height: 28px; object-fit: contain; }
/* A base's name in its rarity's colour: a white base. */
.name { color: #c8c8c8; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.lvl { text-align: right; font-size: var(--w-fs-xs); color: var(--w-faint); }
.defs { display: flex; gap: 1px; }
.pob { justify-self: center; display: inline-flex; align-items: center; justify-content: center; width: 22px; height: 22px; padding: 0; border: 1px solid transparent; background: none; cursor: pointer; }
.pob:hover { border-color: #3a3026; }
.pobOn { border-color: #3a5a44; }
.choices { justify-self: end; }
.choices > button { min-width: 24px; justify-content: center; padding: 0 4px !important; }
.choices > button[aria-pressed="true"] { box-shadow: inset 0 -2px 0 var(--c) !important; }
/* The picked switch's glow bar takes the lane colour (controls.css). */
.choices > button[aria-pressed="true"]::after { background: linear-gradient(90deg, transparent, var(--c) 20%, var(--c) 80%, transparent) !important; box-shadow: 0 0 6px var(--c) !important; }
.more { margin: 4px 8px; padding: 2px 10px; border: 1px dashed #3a3026; background: none; color: var(--w-gold-hi, #e6c98a); cursor: pointer; }
.marq { position: fixed; z-index: 50; border: 1px solid var(--w-gold-hi, #e6c98a); background: rgb(230 200 138 / 12%); pointer-events: none; }
.dragGhost { position: fixed; top: -100px; left: 0; padding: 3px 8px; border: 1px solid var(--w-accent, #e0b860); border-radius: var(--w-r-sm); background: var(--w-panel, #1a1714); color: var(--w-text, #e8dcc0); font-size: var(--w-fs-xs); }
</style>
