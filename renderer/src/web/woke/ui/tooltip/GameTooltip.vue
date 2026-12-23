<template>
  <Teleport to="body">
    <div v-if="tip && shown" ref="el" :class="[$style.tip, frame, { [$style.wide]: listing || swap || itemCompare, [$style.pinned]: tipPinned, [$style.parked]: parked, [$style.dragging]: dragging, [$style.overGame]: overGameNow }]" :data-tip-over-game="parked?.overGame || undefined" :data-tip-pair="parked?.pair ?? undefined" :data-tip-parked="parked ? parked.id : undefined" :style="[pos, sepArt ? { '--sep': sepArt, '--sep-line': '0' } : {}, parkedZ]" role="tooltip" :data-tip-pinned="tipPinned || undefined" :data-tip-game="poe2 ? 'poe2' : 'poe1'" :data-tip-gem="frameName.startsWith('gem-') || undefined" :data-tip-frame="frameName">
      <img v-if="poe2 && lookup?.model.skillArt" :src="lookup.model.skillArt" alt="" :class="$style.skillArt" data-tip-art>
      <!-- A kept one can stay up over the game: click-through, Alt to move it (Guy's pick). -->
      <button v-if="parked" type="button" :class="[$style.close, $style.keep, { [$style.keepOn]: parked.overGame }]" data-tip-over-game-btn
        :title="parked.overGame ? 'Stays over the game. Click to let it close with the overlay' : 'Keep it over the game while you play (Alt to move or close it there)'"
        :aria-pressed="!!parked.overGame" @click="setParkedOverGame(parked.id, !parked.overGame)"><i class="fas fa-thumbtack" /></button>
      <button v-if="tipPinned" type="button" :class="$style.close" title="Close" aria-label="Close" data-tip-close @click="parked ? unparkTip(parked.id) : closeTip()">×</button>
      <!-- Pinned, its header drags it: it then stays where it's dropped (parkTip). -->
      <header :title="tipPinned && !parked ? 'Drag to keep it on screen' : undefined" @mousedown="onHeadDown" :class="[$style.head, { [$style.double]: lines.length > 1, [$style.art]: headArt, [$style.gemHead]: skillHead }]" :style="headArt" :data-skill-head="skillHead || undefined">
        <img v-for="(src, i) in influenceArt" :key="i" :src="src" alt="" :class="[$style.influence, i ? $style.right : $style.left]">
        <img v-if="lookup?.model.icon" :src="lookup.model.icon" alt="" :class="$style.headIcon" :data-skill-icon="skillHead || undefined">
        <span v-if="poe2 && lookup?.model.sockets" :class="[$style.gemSockets, { [$style.besideBadge]: hasBadge(lookup.model.source) }]" :style="{ '--socket-art': `url(${SUPPORT_SOCKET_ART})` }" data-gem-sockets><i v-for="n in lookup.model.sockets" :key="n" /></span>
        <div v-for="(l, i) in lines" :key="i" :class="{ [$style.sub]: i > 0 }" :data-skill-kind="skillHead && i > 0 || undefined"><KwText v-if="skillHead && i > 0" :text="l" /><template v-else>{{ l }}</template></div>
        <TipSourceBadge v-if="lookup && hasBadge(lookup.model.source)" :source="lookup.model.source" />
      </header>

      <SwapCard v-if="swap" :swap="swap" />
      <template v-else-if="modTip">
        <section :class="$style.block">
          <div :class="$style.label">{{ modTip.sub }}</div>
        </section>
        <section :class="$style.block">
          <TierLadder :steps="modTip.steps" :mine="modTip.mine" :item-level="modTip.itemLevel" />
        </section>
        <section v-if="modReach || modTip.raised || modTip.note" :class="$style.block">
          <div v-if="modTip.raised" :class="$style.note">{{ modTip.raised }}</div>
          <div v-if="modTip.note" :class="$style.note">{{ modTip.note }}</div>
          <div v-if="modReach" :class="$style.note">{{ modReach }}</div>
        </section>
        <section v-if="modTip.bench" :class="$style.block">
          <div :class="$style.crafted">Bench: {{ modTip.bench.text }}</div>
          <div :class="$style.note">{{ modTip.bench.cost }} · {{ modTip.bench.where }}</div>
        </section>
      </template>
      <template v-else-if="passive">
        <section v-if="passive.stats.length" :class="$style.block">
          <div v-for="(line, i) in passive.stats" :key="i" :class="$style.mod"><KwText :text="line" /></div>
        </section>
        <section v-if="passive.note" :class="$style.block">
          <div :class="$style.label">{{ passive.note }}</div>
        </section>
      </template>
      <template v-else-if="item && listing">
        <section v-if="listing.props.length" :class="$style.block">
          <div v-for="(line, l) in listing.props" :key="l" :class="{ [$style.canBreak]: tipPinned && !!breakdownOf(line) }" @mouseenter="hoverProp = l" @mouseleave="hoverProp = -1"><span v-for="(p, i) in line" :key="i" :class="$style[`p-${p.tone}`]"><KwText v-if="p.tone === 'label'" :text="p.text" /><template v-else>{{ p.text }}</template></span>
            <!-- With Alt held, how the number is made (Guy's pick, 20 Dec). -->
            <div v-if="tipPinned && hoverProp === l && breakdownOf(line)" :class="$style.breakdown" data-tip-breakdown>
              <div v-for="s in breakdownOf(line)" :key="s.label" :class="{ [$style.bdTotal]: s.total }"><span>{{ s.label }}</span><span>{{ s.value }}</span></div>
            </div>
          </div>
        </section>
        <section v-if="listing.requires.length" :class="$style.block">
          <div><span v-for="(p, i) in listing.requires" :key="i" :class="$style[`p-${p.tone}`]">{{ p.text }}</span></div>
        </section>
        <section v-if="sockets.length" :class="$style.block">
          <div :class="$style.sockets">
            <span :class="$style.label">Sockets:</span>
            <span class="w-num" :class="[$style.links, { [$style.links6]: maxLink >= 6 }]">{{ linkText }}</span>
            <SocketDots v-for="(g, i) in sockets" :key="i" :colours="g" ring />
          </div>
        </section>
        <section v-if="item.itemLevel" :class="$style.block">
          <div><span :class="$style.label">Item Level: </span><span :class="$style.value">{{ item.itemLevel }}</span></div>
        </section>
        <section v-if="item.grantedSkills?.length" :class="$style.block" data-granted-skills>
          <div v-for="g in item.grantedSkills" :key="g"><span :class="$style.label">Grants Skill: </span><span :class="$style.value">{{ g }}</span></div>
        </section>
        <!-- Enchants above implicits, each in its own block, as in the game. -->
        <section v-if="enchantLines.length" :class="$style.block">
          <ListingModGroup :group="{ heading: '', lines: enchantLines }" />
        </section>
        <section v-if="implicitLines.length" :class="$style.block">
          <ListingModGroup :group="{ heading: '', lines: implicitLines }" />
        </section>
        <section v-if="listing.groups.length" :class="$style.block">
          <template v-for="(group, g) in listing.groups" :key="g">
            <div v-if="g && !(group.heading && listing.groups[g - 1].heading)" :class="$style.modGap" />
            <ListingModGroup :group="group" />
          </template>
        </section>
        <section v-if="listing.tail.length || item.corrupted || item.mirrored" :class="$style.block">
          <div v-for="t in listing.tail" :key="t.text" :class="t.kind === 'fractured' ? $style.fractured : $style.label">{{ t.text }}</div>
          <div v-if="item.mirrored" :class="$style.mod">Mirrored</div>
          <div v-if="item.corrupted" :class="$style.corrupted">{{ item.twiceCorrupted ? 'Twice Corrupted' : 'Corrupted' }}</div>
        </section>
        <footer v-if="listing.foot.length" :class="$style.strip" class="w-num">
          <span v-for="s in listing.foot" :key="s.label"><span :class="$style.label">{{ `${s.label} ` }}</span><span :class="$style.value">{{ s.value }}</span></span>
          <span v-if="listing.footNote" class="w-faint" :class="$style.span">{{ listing.footNote }}</span>
        </footer>
      </template>

      <template v-else-if="item">
        <section v-if="weapon" :class="$style.block">
          <div v-if="item.quality"><span :class="$style['p-label']">Quality: </span><span :class="$style['p-aug']">+{{ item.quality }}%</span></div>
          <div v-if="weapon.damage.physical"><span :class="$style['p-label']">Physical Damage: </span><span :class="weapon.aug.physical ? $style['p-aug'] : $style['p-value']">{{ hit(weapon.damage.physical) }}</span></div>
          <div v-if="elemental.length"><span :class="$style['p-label']">Elemental Damage: </span><template v-for="(e, i) in elemental" :key="e.type"><span v-if="i" :class="$style['p-label']">, </span><span :class="$style[`p-${e.type}`]">{{ hit(e.hit) }}</span></template></div>
          <div v-if="weapon.damage.chaos"><span :class="$style['p-label']">Chaos Damage: </span><span :class="$style['p-chaos']">{{ hit(weapon.damage.chaos) }}</span></div>
          <div><span :class="$style['p-label']">Critical Strike Chance: </span><span :class="weapon.aug.crit ? $style['p-aug'] : $style['p-value']">{{ weapon.crit.toFixed(2) }}%</span></div>
          <div><span :class="$style['p-label']">Attacks per Second: </span><span :class="weapon.aug.aps ? $style['p-aug'] : $style['p-value']">{{ weapon.aps.toFixed(2) }}</span></div>
        </section>
        <section v-else-if="itemProps.length" :class="$style.block">
          <div v-for="p in itemProps" :key="p.label"><span :class="$style.label">{{ p.label }}: </span><span :class="$style.value">{{ p.value }}</span></div>
        </section>
        <section v-if="item.levelReq" :class="$style.block">
          <div><span :class="$style.label">Requires Level </span><span :class="$style.value">{{ item.levelReq }}</span></div>
        </section>
        <section v-if="sockets.length" :class="$style.block">
          <div :class="$style.sockets">
            <span :class="$style.label">Sockets:</span>
            <span class="w-num" :class="[$style.links, { [$style.links6]: maxLink >= 6 }]">{{ linkText }}</span>
            <SocketDots v-for="(g, i) in sockets" :key="i" :colours="g" ring />
          </div>
        </section>
        <section v-if="item.itemLevel" :class="$style.block">
          <div><span :class="$style.label">Item Level: </span><span :class="$style.value">{{ item.itemLevel }}</span></div>
        </section>
        <section v-if="item.implicits.length" :class="$style.block">
          <div v-for="(m, i) in item.implicits" :key="i" :class="item.implicitKinds?.[i] === 'vestigial' ? $style.vestigial : $style.mod"><KwText :text="m" /></div>
        </section>
        <section v-if="tieredMods" :class="$style.block">
          <ListingModGroup :group="{ heading: '', lines: tieredMods }" />
        </section>
        <section v-else-if="item.mods.length" :class="$style.block">
          <div v-for="(m, i) in item.mods" :key="i" :class="[$style.mod, kindClass(i)]"><KwText :text="m" /></div>
        </section>
        <section v-if="item.corrupted || item.mirrored || item.sanctified" :class="$style.block">
          <div v-if="item.sanctified" :class="$style.mod">Sanctified</div>
          <div v-if="item.mirrored" :class="$style.mod">Mirrored</div>
          <div v-if="item.corrupted" :class="$style.corrupted">{{ item.twiceCorrupted ? 'Twice Corrupted' : 'Corrupted' }}</div>
        </section>
        <footer v-if="weapon" :class="$style.strip" class="w-num">
          <span><span :class="$style.label">DPS </span><span :class="$style.value">{{ weapon.dps.toFixed(1) }}</span></span>
          <span v-if="weapon.pdps"><span :class="$style.label">Phys </span><span :class="$style.value">{{ weapon.pdps.toFixed(1) }}</span></span>
          <span v-if="weapon.edps"><span :class="$style.label">Ele </span><span :class="$style.value">{{ weapon.edps.toFixed(1) }}</span></span>
          <span v-if="weapon.cdps"><span :class="$style.label">Chaos </span><span :class="$style.value">{{ weapon.cdps.toFixed(1) }}</span></span>
        </footer>
        <template v-if="itemCompare">
          <div :class="$style.compareHead">{{ itemCompare.title }}</div>
          <SwapCard :swap="itemCompare" />
        </template>
      </template>

      <template v-else-if="gem">
        <section v-if="gemRole" :class="$style.block">
          <div :class="`w-gem-${data?.colour ?? 'w'}`">{{ gemRole }}</div>
        </section>
        <section v-if="gem.level != null || gem.quality" :class="$style.block">
          <div v-if="gem.level != null"><span :class="$style.label">Level: </span><span :class="$style.value">{{ gem.level }}</span></div>
          <div v-if="gem.quality"><span :class="$style.label">Quality: </span><span :class="$style.value">+{{ gem.quality }}%</span></div>
        </section>
        <section v-if="data" :class="$style.block">
          <div><span :class="$style.label">Requires Level </span><span :class="$style.value">{{ data.requiredLevel }}</span></div>
        </section>
        <section v-if="gem.note" :class="$style.block">
          <div :class="$style.note">{{ gem.note }}</div>
        </section>
      </template>

      <template v-else-if="lookup">
        <TipLevelBar v-if="lookup.model.level && !poe2" :level="lookup.model.level" />
        <TipSections v-model:tab="tab" :model="lookup.model" :block-class="$style.block" />
        <img v-if="lookup.model.art" :src="lookup.model.art" alt="" :class="$style.lookupArt">
        <footer v-if="lookup.uniques" :class="$style.uniques">
          <!-- Guy 2026-12-12: the base's row showed 0.28 ex and this list 2 ex with nothing saying these are the uniques' prices. -->
          <div class="w-faint" data-uniques-head>Uniques that drop on this base</div>
          <div v-for="u in shownUniques" :key="u.name" :class="[$style.uniqueRow, { [$style.restrictedRow]: u.drop }]">
            <span :class="$style.uniqueCell">
              <!-- An item name, so v-item-tip as everywhere else. The tooltip
                   takes no pointer (pointer-events: none), so it never opens
                   a tooltip over itself. -->
              <span v-item-tip="{ name: u.name }" :class="[$style.uniqueName, 'w-trunc']">{{ u.name }}</span>
              <span v-if="u.drop" :class="$style.noDrop" :title="u.drop.title">{{ u.drop.label }}</span>
            </span>
            <WPrice bulk :chaos="u.chaos" :divine="xchgRate ?? null" :thin="u.thin" />
            <span :class="$style[`g-${u.grade}`]">{{ u.label }}</span>
          </div>
          <div v-if="moreUniques" class="w-faint">and {{ moreUniques }} more</div>
          <!-- Guy (tooltip audit I7): a boss-only unique can't be chanced, and must say so. -->
          <div v-if="shownUniques.some(u => u.drop)" class="w-faint" data-no-chance>Marked ones never drop at random, so a Chance Orb can't make them.</div>
        </footer>
        <footer v-if="lookup.effects?.length" :class="$style.uniques">
          <div v-for="(e, i) in shownEffects" :key="i" :class="[$style.effectRow, { [$style.effectOn]: e.hovered }]">
            <span>{{ e.text }}</span>
            <WPrice bulk :chaos="e.chaos" :divine="xchgRate ?? null" />
          </div>
          <div v-if="moreEffects" class="w-faint">and {{ moreEffects }} more</div>
        </footer>
        <footer v-if="lookup.market?.range" :class="$style.strip">
          <template v-if="lookup.market.range.low !== lookup.market.range.high"><WPrice :bulk="lookup.market.range.high < 1" :chaos="lookup.market.range.low" :divine="xchgRate ?? null" /> to </template><WPrice :bulk="lookup.market.range.high < 1" :chaos="lookup.market.range.high" :divine="xchgRate ?? null" />
          <span class="w-dim" :class="$style.span">{{ lookup.market.range.count }} prices</span>
        </footer>
        <footer v-else-if="lookup.market?.varies" :class="$style.strip" data-tip="varies" title="Its price depends on a roll hidden until identified. A price check of it can look up unidentified copies on trade.">
          <span class="w-dim">Price depends on the hidden roll</span>
        </footer>
        <footer v-else-if="lookup.market && !lookup.market.unidOnly" :class="$style.strip">
          <!-- One's price from poe.ninja; with a count, what they're worth together. -->
          <WPrice bulk :chaos="lookup.market.chaos" :divine="xchgRate ?? null" />
          <span v-if="bulkPerDivine(small(lookup.market.chaos), small(xchgRate)) != null" class="w-dim">({{ formatAmount(small(lookup.market.chaos)) }}{{ smallUnit }} each)</span>
          <template v-else>
            <span class="w-dim">each</span>
            <span v-if="small(lookup.market.chaos) > 0 && small(lookup.market.chaos) < 1" class="w-dim">({{ perChaos(small(lookup.market.chaos)) }} per {{ smallUnit.trim() }})</span>
          </template>
          <template v-if="lookup.market.count"><span class="w-faint">·</span><WPrice :chaos="lookup.market.chaos * lookup.market.count" :divine="xchgRate ?? null" /><span class="w-dim">for {{ lookup.market.count }}</span></template>
          <span v-if="lookup.market.variant" class="w-dim">{{ lookup.market.variant }}</span>
          <span :class="$style.span" title="poe.ninja's price over the last 7 days"><WDelta :value="lookup.market.change" title="Change over 7 days" /> <span class="w-dim">7d</span></span>
          <WSpark :values="lookup.market.graph" :width="72" :height="20" />
        </footer>
        <footer v-if="lookup.market?.doubt" :class="$style.strip" data-tip="doubt" style="color: var(--w-warn);">
          <i class="fas fa-pause-circle" /><span>{{ lookup.market.doubt }}</span>
        </footer>
        <footer v-if="lookup.market?.unid" :class="$style.strip" :title="`Middle of the cheapest 10 of ${lookup.market.unid.listings} unidentified instant buyouts on trade.`">
          <WPrice :chaos="lookup.market.unid.chaos" :divine="xchgRate ?? null" />
          <span class="w-dim">unidentified<template v-if="lookup.market.unid.at"> · {{ agoPhrase(lookup.market.unid.at) }}</template></span>
        </footer>
      </template>
      <!-- Alt pins it, as the game's Alt "Inspect": then its keywords open and its tabs click. -->
      <footer v-if="parked && overGameNow" :class="[$style.keyLine, $style.altChip]" data-tip="pin-hint">
        <WKbd keys="Alt" /><span>Hold to move or close · clicks go to the game</span>
      </footer>
      <footer v-else-if="parked" :class="$style.keyLine" data-tip="pin-hint">
        <span>{{ parked.pair ? 'Lines the other lacks are lit · drag apart to split' : 'Drag the name to move, or onto another kept one to compare' }}</span>
      </footer>
      <footer v-else-if="hasKeywords || tipPinned || lookup?.model.tabs" :class="$style.keyLine" data-tip="pin-hint">
        <WKbd keys="Alt" /><span>{{ tipPinned ? 'Let go to close · drag the name to keep it' : 'Hold to Inspect' }}</span>
      </footer>
      <!-- The right-click menu, until it's been used (shared/hints.ts). -->
      <footer v-if="menuHint.show.value && !parked" :class="$style.keyLine" data-tip="menu-hint">
        <WKbd keys="Right-click" /><span>wiki, trade, copy, price check</span>
      </footer>
    </div>
    <KeywordTips v-if="!parked && keywordStack.length" :zoom="tip ? scale() : 1" />
  </Teleport>
</template>

<script setup lang="ts">
// Item and gem tooltips in the game's style, beside what's hovered. Sits on
// the page rather than in the panel, so the panel's edges don't clip it.
// Mounted once in the overlay.
import { computed, defineAsyncComponent, inject, nextTick, provide, onMounted, onUnmounted, ref, shallowRef, useCssModule, watch } from 'vue'
import { usePoeninja } from '@/web/background/Prices'
import type { WidgetManager } from '@/web/overlay/interfaces'
import SocketDots from '../../pob-builds/SocketDots.vue'
import { socketGroups } from '../../pob-builds/build-model'
import { gemData } from '../../pob-builds/gems'
import type { GemColour } from '../../pob-builds/gems'
import type { PobItem } from '../../pob-builds/widget'
import SwapCard from '../../pob-builds/SwapCard.vue'
// Only a trade listing's tooltip draws mod groups: loaded on first use.
const ListingModGroup = defineAsyncComponent(() => import('./ListingModGroup.vue'))
import WDelta from '../WDelta.vue'
import WPrice from '../WPrice.vue'
import { agoPhrase, bulkPerDivine, formatAmount } from '../format'
import { exaltChaos } from '../small-unit'
import WSpark from '../WSpark.vue'
import { altHeld, closeTip, hideTip, hideTipOnScroll, moveParked, parkTip, parkedTips, pinTip, raiseParked, keptResized, setParkedOverGame, pairParked, linesNotIn, tip as liveTip, tipPinned as livePinned, unparkTip } from './tooltip'
import type { ParkedTip } from './tooltip'
import KwText from './KwText.vue'
import KeywordTips from './KeywordTips.vue'
import { keywords, loadKeywords } from './keywords'
import { closeUnheld, keywordStack } from './keyword-stack'
import TipSections from './TipSections.vue'
import { SUPPORT_SOCKET_ART, headerArt, separatorArt } from './tip-art'
import { isPoe2Data } from '@/assets/data'
import './tip-tones.css'
import './skill-tip.css'
import { useHint } from '../../shared/hints'
import { hoverZonesMoved, useHoverZone } from '../../shared/hover'
import { Host } from '@/web/background/IPC'
import { ITEM_MENU_HINT, loadTipBases, vItemTip } from './item-tip'
import WKbd from '../WKbd.vue'
import TipLevelBar from './TipLevelBar.vue'
import TipSourceBadge from './TipSourceBadge.vue'
import { hasBadge } from './tip-content'
import TierLadder from './TierLadder.vue'
import type { TipPack } from './tip-content'
import { weaponBaseIn, weaponStats } from './weapon-stats'
import { BREAKDOWN_LABELS, breakdown } from './number-breakdown'
import { ESSENCE_TAG, essenceOnlyLines, tiersOfMods } from './mod-tiers'
import { loadTipTiers, tipTierKey } from './tip-tiers'
import { onSharedDataChange } from '../../app/live-data'
import type { TierData } from './mod-tiers'
import type { ModLine } from '../../price-insight/listing-tip-detail'
import { ITEM_BY_REF } from '@/assets/data'
import type { GemTip, LookupTip, ModTip, PassiveTip, SwapTip } from './tooltip'

const props = defineProps<{
  // A tooltip dragged off its row (tooltip.ts parkTip): drawn where it was
  // dropped. Without it, this is the overlay's one live tooltip.
  parked?: ParkedTip
}>()
const tip = computed(() => props.parked ? props.parked.entry : liveTip.value)
const tipPinned = computed(() => !!props.parked || livePinned.value)
// A kept one's keywords open with Alt as a pinned one's do (KwText.vue).
provide('tipKept', !!props.parked)
// The newest-raised kept one on top, all under the live tooltip.
const parkedZ = computed(() => {
  const id = props.parked?.id
  if (id == null) return {}
  return { zIndex: String(900 + parkedTips.value.findIndex(p => p.id === id)) }
})

const $style = useCssModule()
const el = ref<HTMLElement | null>(null)
const placed = shallowRef<{ left: number, top: number } | null>(props.parked?.at ?? null)

// The key line: 20 overlay opens, or until an item's been right-clicked.
const menuHint = useHint(ITEM_MENU_HINT, { shows: 20, slot: false, when: () => tip.value?.menu === true })
const item = computed<PobItem | null>(() => tip.value?.content.kind === 'item' ? tip.value.content.item : null)
const listing = computed(() => tip.value?.content.kind === 'item' ? tip.value.content.listing ?? null : null)
const itemCompare = computed(() => tip.value?.content.kind === 'item' ? tip.value.content.compare ?? null : null)

// A weapon's damage block, worked out from its base (the tooltip's base file)
// for items with no game numbers: a build's items, your character's. At once: a
// kept copy's item is there from the start and never changes.
const tipBases = shallowRef<TipPack['bases'] | null>(null)
watch(item, (i) => { if (i && !tipBases.value) loadTipBases().then((b) => { tipBases.value = b }, () => {}) }, { immediate: true })
const weapon = computed(() => {
  const i = item.value
  if (!i || listing.value) return null
  const baseName = (i.base || i.name).replace(/\s+\([^()]*\)\s*$/, '')
  // Magic and "Superior" items carry the base inside their name.
  const key = tipBases.value?.[baseName] ? baseName : weaponBaseIn(i.name, tipBases.value)
  return key ? weaponStats(tipBases.value?.[key], [...i.implicits, ...i.mods], i.quality ?? 0) : null
})
// ---- number breakdown: Armour, Evasion, Energy Shield, Ward, Physical Damage ----
const hoverProp = ref(-1)
watch(tip, () => { hoverProp.value = -1 })
// The listing's mod lines as the game words them, rolls without their ranges.
const listingMods = computed(() => {
  const l = listing.value
  if (!l) return []
  const text = (m: ModLine) => m.parts.filter(p => !p.range && !p.raw).map(p => p.text).join('').trim()
  return [...l.implicits.map(text), ...l.groups.flatMap(g => g.lines.map(text))]
})
function breakdownOf (line: Array<{ text: string, tone: string }>) {
  const label = line[0]?.tone === 'label' ? line[0].text.replace(/:\s*$/, '') : ''
  const key = BREAKDOWN_LABELS[label]
  const i = item.value
  if (!key || !i) return null
  const shown = line.slice(1).map(p => p.text).join('')
  const base = (i.base || i.name).replace(/\s+\([^()]*\)\s*$/, '')
  const range = key === 'ph'
    ? tipBases.value?.[base]?.ph
    : (ITEM_BY_REF('ITEM', base)?.[0] as { armour?: Partial<Record<string, [number, number]>> } | undefined)?.armour?.[key === 'wd' ? 'ward' : key]
  return breakdown(key, shown, listingMods.value, i.quality ?? 0, range)
}

const elemental = computed(() => (['fire', 'cold', 'lightning'] as const)
  .filter(t => weapon.value?.damage[t]).map(t => ({ type: t, hit: weapon.value!.damage[t]! })))
const hit = (h: [number, number]) => `${h[0]}-${h[1]}`

// A rare or magic item's mods with their tier and roll, as a listing shows
// them (mod-tiers.ts). Uniques' mods have no tiers.
const tierData = shallowRef<TierData | null>(null)
let tierReads = 0
function readTiers () {
  const i = item.value
  if (!i || tierData.value || i.rarity === 'UNIQUE' || i.rarity === 'RELIC') return
  const mine = tierReads
  loadTipTiers().then((d) => { if (mine === tierReads) tierData.value = d }, () => {})
}
watch(item, readTiers, { immediate: true })
// New data downloaded: read again once every loader has dropped its old file,
// as a kept copy's item never changes. A read from before is dropped.
onUnmounted(onSharedDataChange(() => {
  tierReads++
  tierData.value = null
  nextTick(readTiers).catch(() => {})
}))
const tierKey = computed(() => {
  const i = item.value
  if (!i || listing.value || i.rarity === 'UNIQUE' || i.rarity === 'RELIC' || !i.mods.length) return null
  const bases = tipBases.value
  let base = (i.base || '').replace(/\s+\([^()]*\)\s*$/, '')
  if (!base || !bases?.[base]) {
    // A magic item keeps its base inside its name.
    let best = ''
    for (const key of Object.keys(bases ?? {})) if (i.name.includes(key) && key.length > best.length) best = key
    base = best || base
  }
  return tipTierKey(tierData.value, base, bases?.[base], i.name)
})
const NUMBER_RE = /\d+(?:\.\d+)?/g
const tieredMods = computed<ModLine[] | null>(() => {
  const i = item.value
  const data = tierData.value
  const key = tierKey.value
  if (!i || !data || !key) return null
  // Catalyst quality raises jewellery's rolls past their tiers: none then.
  if (i.catalystQuality) return null
  const found = tiersOfMods(data, key, i.mods)
  // A line only an Essence adds: an "Essence" tag in place of a tier (pick A, 2026-12-20).
  const essence = essenceOnlyLines(data, key, i.mods)
  const lines = i.mods.map((text, n): ModLine => {
    const kind = (i.modKinds?.[n] ?? '') as ModLine['kind']
    const t = kind === 'crafted' ? null : found[n]
    const tags = t ? [`${t.gen === 'prefix' ? 'P' : t.gen === 'suffix' ? 'S' : 'T'}${t.tier}`] : kind !== 'crafted' && essence[n] ? [ESSENCE_TAG] : []
    const parts: ModLine['parts'] = []
    let last = 0
    let r = 0
    for (const m of text.matchAll(NUMBER_RE)) {
      parts.push({ text: text.slice(last, m.index) }, { text: m[0], number: true })
      const range = t?.ranges[r++]
      if (range && range[0] !== range[1]) parts.push({ text: `(${range[0]}-${range[1]})`, range: true })
      last = (m.index ?? 0) + m[0].length
    }
    parts.push({ text: text.slice(last) })
    return { parts: parts.filter(p => p.text), tags, kind, quality: t?.roll ?? null }
  })
  // Nothing matched: the plain lines say as much.
  return lines.some(l => l.tags.length) ? lines : null
})
const enchantLines = computed(() => listing.value?.implicits.filter(l => l.kind === 'enchant') ?? [])
const implicitLines = computed(() => listing.value?.implicits.filter(l => l.kind !== 'enchant') ?? [])
const gem = computed<GemTip | null>(() => tip.value?.content.kind === 'gem' ? tip.value.content : null)
const swap = computed<SwapTip | null>(() => tip.value?.content.kind === 'swap' ? tip.value.content : null)
const passive = computed<PassiveTip | null>(() => tip.value?.content.kind === 'passive' ? tip.value.content : null)
const modTip = computed<ModTip | null>(() => tip.value?.content.kind === 'mod' ? tip.value.content : null)
// What the item's level lets it roll, when that's not every tier.
const modReach = computed(() => {
  const m = modTip.value
  if (!m || m.itemLevel == null) return ''
  const best = m.steps.find(s => s.level != null && s.level <= m.itemLevel!)
  if (!best) return ''
  if (best.tier === 1) return `Item level ${m.itemLevel}: can roll every tier`
  return `Item level ${m.itemLevel}: T${best.tier} is the best it can roll (T1 needs ${m.steps[0].level})`
})
// PoE 2 counts in Exalted Orbs (small-unit.ts), like WPrice beside it: the
// "each" and "per" notes use the same unit, never chaos.
function small (chaos: number): number
function small (chaos: number | undefined | null): number | null
function small (chaos: number | undefined | null): number | null {
  if (chaos == null) return null
  const ex = exaltChaos.value
  return ex && ex > 0 ? chaos / ex : chaos
}
const smallUnit = computed(() => exaltChaos.value && exaltChaos.value > 0 ? ' ex' : 'c')
// Cheap currency the way traders say it: 1 / price, "5.4 per c".
const perChaos = (chaos: number) => { const n = 1 / chaos; return n >= 10 ? Math.round(n).toString() : n.toFixed(1) }
const lookup = computed<LookupTip | null>(() => tip.value?.content.kind === 'lookup' ? tip.value.content : null)
// A skill's open tab: a kept copy opens on the one it was kept on.
const tab = ref(props.parked?.tab ?? 0)
watch(() => lookup.value?.model.name, () => { tab.value = 0 })
// Live: the divine rate can arrive after the tooltip opens.
const { xchgRate } = usePoeninja()
const MAX_UNIQUES = 12
const shownUniques = computed(() => lookup.value?.uniques?.slice(0, MAX_UNIQUES) ?? [])
const moreUniques = computed(() => Math.max(0, (lookup.value?.uniques?.length ?? 0) - MAX_UNIQUES))
const shownEffects = computed(() => lookup.value?.effects?.slice(0, MAX_UNIQUES) ?? [])
const moreEffects = computed(() => Math.max(0, (lookup.value?.effects?.length ?? 0) - MAX_UNIQUES))
const data = computed(() => gem.value ? gemData(gem.value.name) : null)

const FRAMES: Record<string, string> = { UNIQUE: 'unique', RELIC: 'unique', RARE: 'rare', MAGIC: 'magic' }
const frameName = computed<string>(() => passive.value ? passive.value.frame : lookup.value ? lookup.value.model.frame : gem.value ? `gem-${data.value?.colour ?? 'w'}` : FRAMES[item.value?.rarity ?? ''] ?? 'normal')
const frame = computed(() => $style[frameName.value])

const lines = computed<string[]>(() => {
  if (swap.value) return [swap.value.title]
  if (modTip.value) return [modTip.value.title]
  if (passive.value) return [passive.value.name]
  if (lookup.value) return [lookup.value.model.name, lookup.value.model.base ?? ''].filter(Boolean)
  if (gem.value) return [data.value?.name ?? gem.value.name]
  if (!item.value) return []
  return [item.value.name, item.value.base].filter(Boolean)
})

// The game's own header art and separators, per game (tip-art.ts). Frames
// with none keep the plain colour band and fading line.
const poe2 = isPoe2Data()
// A PoE 2 gem: the game's skill tooltip header (skill-tip.css).
const skillHead = computed(() => poe2 && !!lookup.value?.model.icon && frameName.value.startsWith('gem-'))
const relic = computed(() => item.value?.rarity === 'RELIC')
const headArt = computed(() => headerArt(frameName.value, lines.value.length > 1, { relic: relic.value }))
const sepArt = computed(() => separatorArt(frameName.value, { relic: relic.value }))

const influenceArt = computed(() => (item.value?.influences ?? []).slice(0, 2).map(i => `/images/influence-${i}.png`))

const itemProps = computed(() => {
  const i = item.value
  if (!i) return []
  const out: Array<{ label: string, value: string }> = []
  if (i.quality) out.push({ label: 'Quality', value: `+${i.quality}%` })
  if (i.armour) out.push({ label: 'Armour', value: String(i.armour) })
  if (i.evasion) out.push({ label: 'Evasion Rating', value: String(i.evasion) })
  if (i.energyShield) out.push({ label: 'Energy Shield', value: String(i.energyShield) })
  if (i.ward) out.push({ label: poe2 ? 'Runic Ward' : 'Ward', value: String(i.ward) })
  if (i.spirit) out.push({ label: 'Spirit', value: String(i.spirit) })
  return out
})

const sockets = computed<GemColour[][]>(() => socketGroups(item.value?.sockets ?? '')
  .map(g => g.filter((c): c is GemColour => ['r', 'g', 'b', 'w'].includes(c)))
  .filter(g => g.length))

// "5L · 6S" before the sockets (Guy's pick "count first, then clusters"); "6L" when all are linked.
const maxLink = computed(() => Math.max(0, ...sockets.value.map(g => g.length)))
const linkText = computed(() => {
  const total = sockets.value.reduce((n, g) => n + g.length, 0)
  if (maxLink.value >= 2 && maxLink.value === total) return `${total}L`
  return maxLink.value >= 2 ? `${maxLink.value}L · ${total}S` : `${total}S`
})

const ATTRIBUTE: Record<GemColour, string> = { r: 'Strength', g: 'Dexterity', b: 'Intelligence', w: 'Colourless' }
const gemRole = computed(() => {
  const d = data.value
  if (!d) return ''
  return `${ATTRIBUTE[d.colour]} ${d.name.endsWith(' Support') ? 'support' : 'skill'} gem`
})

function kindClass (i: number) {
  const kind = item.value?.modKinds?.[i]
  return kind === 'crafted' ? $style.crafted : kind === 'fractured' ? $style.fractured : undefined
}

// ---- placing it ----

const GAP = 8
const EDGE = 8

// A tooltip from a window at a big Size (the instant card at 150% is 2.1x) can
// be taller than the screen: it shrinks to fit, never below 100%, so it can't
// run off the bottom where nothing scrolls it.
const fit = shallowRef(props.parked?.fit ?? 1)
// Re-fits in a row: text can wrap differently at another zoom, so the sizes
// may never settle. A few is enough (one, and one more after its content
// loads); each new tip starts again.
let fitPasses = 0
function scale () {
  return (tip.value?.zoom ?? 1) * fit.value
}

function fitScreen (t: { zoom: number }, r: DOMRect): boolean {
  const room = Math.min((window.innerHeight - 2 * EDGE) / (r.height / fit.value), (window.innerWidth - 2 * EDGE) / (r.width / fit.value))
  const floor = Math.min(1, 1 / t.zoom)
  const next = Math.max(floor, Math.min(1, room))
  if (Math.abs(next - fit.value) < 0.001 || fitPasses >= 4) return false
  fitPasses++
  fit.value = next
  return true
}

// Items follow the cursor, below and to its right, flipping at the screen's
// edges. Gems open above the name, as in the game.
const CURSOR_GAP = 16
const pointer = shallowRef<{ x: number, y: number } | null>(null)

function nearCursor (at: { x: number, y: number }, w: number, h: number) {
  const vw = window.innerWidth
  const vh = window.innerHeight
  // Flip only if the other side has room; a tip too big for both slides along
  // the edge instead of jumping across the cursor.
  const axis = (cursor: number, size: number, screen: number) => {
    const after = cursor + CURSOR_GAP
    const before = cursor - CURSOR_GAP - size
    const at = after + size <= screen - EDGE || before < EDGE ? after : before
    return Math.max(EDGE, Math.min(at, screen - size - EDGE))
  }
  return { left: axis(at.x, w, vw), top: axis(at.y, h, vh) }
}

// Falls back to whichever side fits.
function place (anchor: DOMRect, w: number, h: number, beside: boolean) {
  const vw = window.innerWidth
  const vh = window.innerHeight
  const clampX = (x: number) => Math.max(EDGE, Math.min(x, vw - w - EDGE))
  const clampY = (y: number) => Math.max(EDGE, Math.min(y, vh - h - EDGE))
  const sideways = () => {
    const y = clampY(anchor.top)
    if (anchor.right + GAP + w <= vw - EDGE) return { left: anchor.right + GAP, top: y }
    if (anchor.left - GAP - w >= EDGE) return { left: anchor.left - GAP - w, top: y }
    return null
  }
  const upright = () => {
    const x = clampX(anchor.left + anchor.width / 2 - w / 2)
    if (anchor.top - GAP - h >= EDGE) return { left: x, top: anchor.top - GAP - h }
    if (anchor.bottom + GAP + h <= vh - EDGE) return { left: x, top: anchor.bottom + GAP }
    return null
  }
  return (beside ? sideways() ?? upright() : upright() ?? sideways()) ?? { left: clampX(anchor.right + GAP), top: clampY(anchor.top) }
}

function reposition () {
  const t = tip.value
  if (!t || !el.value) return
  const r = el.value.getBoundingClientRect()
  // Its new zoom resizes it: measure and place it again once that's drawn.
  if (fitScreen(t, r)) { nextTick(reposition).catch(() => {}); return }
  const s = scale()
  const p = t.content.kind !== 'gem' && pointer.value
    ? nearCursor(pointer.value, r.width, r.height)
    : place(t.anchor, r.width, r.height, t.content.kind !== 'gem')
  placed.value = { left: p.left / s, top: p.top / s }
}

function onPointer (e: MouseEvent) {
  pointer.value = { x: e.clientX, y: e.clientY }
  if (tip.value && !tipPinned.value && tip.value.content.kind !== 'gem') reposition()
}

watch(tip, async (t) => {
  if (props.parked) return
  if (t) loadKeywords()
  placed.value = null
  fit.value = 1
  fitPasses = 0
  if (!t) return
  await nextTick()
  if (!el.value) return
  reposition()
})

// Its content can grow after the first measure (async parts such as the
// listing's mod groups load on first use): place it again whenever its size
// changes, or a tall tooltip placed while short runs off the screen's bottom.
const sized = new ResizeObserver(() => {
  if (tip.value && !tipPinned.value) reposition()
  // A paired kept one that grew (mod groups loading late) has new lines to compare.
  if (props.parked?.pair != null) keptResized.value++
})
watch(el, (now, was) => {
  if (was) sized.unobserve(was)
  if (now) sized.observe(now)
})

// Hidden until measured, so it never flashes in the wrong spot.
const pos = computed(() => {
  const zoom = String(scale())
  return placed.value
    ? { zoom, left: `${placed.value.left}px`, top: `${placed.value.top}px` }
    : { zoom, left: '0', top: '0', visibility: 'hidden' as const }
})

// It sits outside the panel, so nothing hides it with the panel, and the
// overlay gets no mouse events once the game has focus: without this, closing
// the overlay mid-hover would leave it over the game. A scroll moves the row
// away from under it.
const wm = inject<WidgetManager | undefined>('wm', undefined)
watch(() => wm?.active.value, () => { if (!props.parked) closeTip() })
// A kept one hides with the overlay and is back when it opens again.
const shown = computed(() => !props.parked || wm?.active.value !== false || !!props.parked.overGame)
// Over the game right now: the overlay is closed and it stays anyway.
const overGameNow = computed(() => !!props.parked?.overGame && wm?.active.value === false)
// Over the game it takes the mouse only while Alt is held (main watches Alt),
// so play clicks go through it.
if (props.parked) {
  useHoverZone(el, { enabled: () => overGameNow.value, activate: () => true, altOnly: true })
}

// ---- comparing two kept ones ----

// A kept one's lines, for comparing: its innermost blocks below the name.
function lineEls (root: Element | null): HTMLElement[] {
  if (!root) return []
  return [...root.querySelectorAll<HTMLElement>('section div, section > span')]
    .filter(d => !d.closest('header, footer, [data-tip-breakdown]') && [...d.querySelectorAll('div')].every(x => x.closest('[data-tip-breakdown]')) && lineText(d).trim())
}
// A line's own text, without the breakdown open under it.
const lineText = (d: Element) => (d.textContent ?? '').slice(0, -(d.querySelector('[data-tip-breakdown]')?.textContent ?? '').length || undefined)
function markDiff () {
  const own = el.value
  if (!own) return
  for (const d of own.querySelectorAll('[data-tip-diff]')) d.removeAttribute('data-tip-diff')
  const pair = props.parked?.pair
  if (pair == null) return
  const other = document.querySelector(`[data-tip-parked="${pair}"]`)
  const mine = lineEls(own)
  const theirs = lineEls(other).map(lineText)
  if (!theirs.length) return
  for (const i of linesNotIn(mine.map(lineText), theirs)) mine[i].setAttribute('data-tip-diff', '')
}
// Either of a pair changing size marks both again.
watch(keptResized, () => { if (props.parked?.pair != null) nextTick(markDiff).catch(() => {}) })
let diffTimer: ReturnType<typeof setTimeout> | null = null
watch(() => props.parked?.pair, () => {
  nextTick(markDiff).catch(() => {})
  // Parts that load late (a listing's mod groups) get another look.
  if (diffTimer) clearTimeout(diffTimer)
  diffTimer = setTimeout(markDiff, 400)
}, { immediate: true })

// Dropped with the pointer over another kept one: snap beside it and pair.
function dropOn (x: number, y: number, id: number): boolean {
  const target = document.elementsFromPoint(x, y)
    .map(n => n.closest?.('[data-tip-parked]'))
    .find(n => n && n.getAttribute('data-tip-parked') !== String(id))
  if (!target || !el.value) return false
  const other = Number(target.getAttribute('data-tip-parked'))
  const t = target.getBoundingClientRect()
  const mine = el.value.getBoundingClientRect()
  const s = scale()
  // Beside it on the right, else on the left; tops lined up.
  const left = t.right + mine.width <= window.innerWidth - EDGE ? t.right : Math.max(EDGE, t.left - mine.width)
  const at = { left: left / s, top: t.top / s }
  placed.value = at
  pairParked(id, other, at)
  return true
}

// ---- dragging a pinned one ----

// A press on a pinned tooltip's name: past a few pixels, the live one leaves
// a kept copy there (parkTip) that goes on following the pointer; a kept one
// just moves.
const DRAG_PX = 4
const dragging = shallowRef(false)
let stopDrag: (() => void) | null = null
function clampAt (at: { left: number, top: number }) {
  const r = el.value?.getBoundingClientRect()
  const s = scale()
  if (!r) return at
  return {
    left: Math.max(EDGE / s, Math.min(at.left, (window.innerWidth - Math.min(r.width, 80)) / s)),
    top: Math.max(EDGE / s, Math.min(at.top, (window.innerHeight - 30) / s))
  }
}
function follow (x0: number, y0: number, from: { left: number, top: number }) {
  stopDrag?.()
  const s = scale()
  const id = props.parked?.id
  dragging.value = true
  const move = (e: MouseEvent) => {
    // The button came up where we never heard it (the overlay lost focus).
    if (!(e.buttons & 1)) { up(); return }
    placed.value = clampAt({ left: from.left + (e.clientX - x0) / s, top: from.top + (e.clientY - y0) / s })
  }
  const up = (e?: MouseEvent) => {
    stopDrag?.()
    if (id == null || !placed.value) return
    if (e && dropOn(e.clientX, e.clientY, id)) { hoverZonesMoved(); return }
    // A click on the name (to bring it to the front) isn't a move: a pair stays.
    const was = props.parked?.at
    if (was && Math.abs(was.left - placed.value.left) < 3 && Math.abs(was.top - placed.value.top) < 3) return
    moveParked(id, placed.value)
    // Over the game the zone must follow at once, or the old spot takes the mouse.
    hoverZonesMoved()
  }
  window.addEventListener('mousemove', move, true)
  window.addEventListener('mouseup', up, true)
  stopDrag = () => {
    window.removeEventListener('mousemove', move, true)
    window.removeEventListener('mouseup', up, true)
    dragging.value = false
    stopDrag = null
  }
}
function onHeadDown (e: MouseEvent) {
  if (e.button !== 0 || !tipPinned.value || !placed.value) return
  if ((e.target as Element | null)?.closest?.('button, a, [data-item-tip]')) return
  e.preventDefault()
  const from = { ...placed.value }
  if (props.parked) {
    raiseParked(props.parked.id)
    follow(e.clientX, e.clientY, from)
    return
  }
  const entry = tip.value
  if (!entry) return
  stopDrag?.()
  const x0 = e.clientX
  const y0 = e.clientY
  const move = (ev: MouseEvent) => {
    // Alt let go first (it closed, nothing to keep), or the button came up unheard.
    if (!livePinned.value || !(ev.buttons & 1)) { stopDrag?.(); return }
    if (Math.hypot(ev.clientX - x0, ev.clientY - y0) < DRAG_PX) return
    stopDrag?.()
    parkTip(entry, from, fit.value, { x: x0, y: y0 }, tab.value)
    closeTip()
  }
  const up = () => stopDrag?.()
  window.addEventListener('mousemove', move, true)
  window.addEventListener('mouseup', up, true)
  stopDrag = () => {
    window.removeEventListener('mousemove', move, true)
    window.removeEventListener('mouseup', up, true)
    stopDrag = null
  }
}
// Let go: the keyword tooltips go too, but for those Alt+click kept.
watch(tipPinned, (on) => { if (!on) closeUnheld() })

// Its lines name a keyword: the key line says Alt opens them.
const hasKeywords = computed(() => {
  const k = keywords.value
  const has = (t: string) => k.split(t).some(p => p.kw)
  const p = passive.value
  if (p) return p.stats.some(has)
  const i = item.value
  if (i && !listing.value) return [...i.implicits, ...i.mods].some(has)
  const d = listing.value
  if (d) return [...d.implicits, ...d.groups.flatMap(g => g.lines)].some(line => line.parts.some(part => !part.number && !part.range && has(part.text)))
  const l = lookup.value
  if (l) return l.model.sections.some(s => s.some(line => line.some(part => part.tone !== 'label' && part.tone !== 'value' && has(part.text))))
  return false
})

// Held Alt inspects, as in the game: the tooltip pins while it's down and goes
// when it's let go (the hover tooltip stays if the pointer is still on its
// row). Esc lets go too.
function onKey (e: KeyboardEvent) {
  if (e.key === 'Alt' && !e.ctrlKey && !e.shiftKey && !e.metaKey) {
    e.preventDefault()
    altHeld.value = true
    if (!e.repeat && tip.value && !tipPinned.value) pinTip(true)
  } else if (e.key === 'Escape' && livePinned.value) {
    e.preventDefault()
    e.stopPropagation()
    closeTip()
  } else if (e.key === 'Escape' && parkedTips.value.length) {
    // Only the kept one under the pointer: Esc elsewhere stays the app's.
    const p = pointer.value
    const over = p ? document.elementFromPoint(p.x, p.y)?.closest?.('[data-tip-parked]') : null
    if (!over) return
    e.preventDefault()
    e.stopPropagation()
    unparkTip(Number(over.getAttribute('data-tip-parked')))
  }
}
function onKeyUp (e: KeyboardEvent) {
  if (e.key !== 'Alt') return
  altHeld.value = false
  // Keywords opened from a kept tooltip go with Alt too (but for Alt+clicked ones).
  if (!tipPinned.value) { closeUnheld(); return }
  pinTip(false)
  const t = tip.value
  const p = pointer.value
  // Where the row is now: it can have moved or gone meanwhile (prices landing in Search).
  const r = t?.el?.getBoundingClientRect()
  const onRow = r && p && t?.el?.isConnected && p.x >= r.left && p.x <= r.right && p.y >= r.top && p.y <= r.bottom
  if (!onRow) hideTip()
}
function onBlurAll () {
  altHeld.value = false
  stopDrag?.()
  closeTip()
}
// A press outside it and its keyword tooltips lets a pinned one go.
function onPress (e: MouseEvent) {
  if (!tipPinned.value) return
  const t = e.target as Element | null
  if (t?.closest?.('[data-tip-pinned], [data-keyword-tip]')) return
  closeTip()
}
onMounted(() => {
  if (props.parked) {
    // Just dragged off its row: it goes on following the pointer.
    const d = props.parked.drag
    if (d) follow(d.x, d.y, props.parked.at)
    window.addEventListener('blur', onKeptBlur)
    return
  }
  // The game has the keyboard while a tooltip is kept over it: main says when Alt moves.
  // With the overlay open the page sees the keys itself.
  altFromMain = Host.onEvent('MAIN->OVERLAY::woke-alt', (e) => {
    if (wm?.active.value !== false) return
    altHeld.value = e.down
    if (!e.down && !tipPinned.value) closeUnheld()
  })
  window.addEventListener('keydown', onKey, true)
  window.addEventListener('keyup', onKeyUp, true)
  window.addEventListener('mousedown', onPress, true)
  window.addEventListener('mousemove', onPointer, true)
  window.addEventListener('mouseover', onPointer, true)
  // A drag sends no mouse events, so the tooltip would freeze over the targets.
  window.addEventListener('dragstart', closeTip, true)
  window.addEventListener('blur', onBlurAll)
  window.addEventListener('scroll', hideTipOnScroll, true)
})
let altFromMain: { abort: () => void } | null = null
function onKeptBlur () { stopDrag?.() }
onUnmounted(() => {
  window.removeEventListener('blur', onKeptBlur)
  if (diffTimer) clearTimeout(diffTimer)
  stopDrag?.()
  sized.disconnect()
  if (props.parked) return
  altFromMain?.abort()
  window.removeEventListener('keydown', onKey, true)
  window.removeEventListener('keyup', onKeyUp, true)
  window.removeEventListener('mousedown', onPress, true)
  window.removeEventListener('mousemove', onPointer, true)
  window.removeEventListener('mouseover', onPointer, true)
  window.removeEventListener('dragstart', closeTip, true)
  window.removeEventListener('blur', onBlurAll)
  window.removeEventListener('scroll', hideTipOnScroll, true)
  sized.disconnect()
  closeTip()
})
</script>

<style module>
.tip {
  --tip: var(--w-r-normal);
  --tip-rgb: 200, 200, 200;
  position: fixed;
  z-index: 1000;
  /* Its zoom is the window's it came from (tooltip.ts tipZoom). Widths in px,
   * not rem: the root font size is the price check's Size, which the zoom
   * already holds. */
  width: max-content;
  max-width: 432px;
  min-width: 240px;
  pointer-events: none;
  text-align: center;
  font-family: var(--w-head);
  font-size: var(--w-fs-lg);
  line-height: 1.25;
  background: var(--w-tip-bg);
  border: 1px solid rgba(var(--tip-rgb), 0.55);
  box-shadow: 0 6px 24px rgba(0, 0, 0, 0.7);
}
/* Pinned (Alt): takes the mouse so its keywords open, and says so with a brighter edge. */
.pinned { pointer-events: auto; border-color: rgba(var(--tip-rgb), 0.95); }
/* Its name drags it (onHeadDown). */
.pinned .head { cursor: grab; }
/* Kept: the pin and the X sit top right; long names stay clear of both. */
.parked .head { padding-left: 52px; padding-right: 52px; }
.dragging, .dragging .head { cursor: grabbing; user-select: none; }
/* Kept on screen: under the live tooltip, which opens over it. */
/* Over the game: a little see-through, and the Alt chip says how to reach it. */
.overGame { opacity: 0.9; }
.altChip { color: var(--w-gold, #d9c08a); }
/* Its pin button, left of the X; lit while it stays over the game. */
.close.keep { right: 28px; font-size: var(--w-fs-xs); }
.close.keepOn { color: #0b0b0b; background: var(--w-gold, #d9c08a); border-color: var(--w-gold, #d9c08a); }
.close.keepOn:hover { color: #0b0b0b; background: #f0d9a4; }
/* Two kept ones compared: the lines the other lacks are lit blue. */
.parked :global([data-tip-diff]) { background: rgba(111, 168, 255, 0.18); box-shadow: inset 2px 0 0 rgba(111, 168, 255, 0.8); }
.parked[data-tip-pair] { border-color: rgba(111, 168, 255, 0.85); }
.parked { z-index: 999; box-shadow: 0 6px 24px rgba(0, 0, 0, 0.7), 0 0 0 1px rgba(var(--tip-rgb), 0.25); }
/* Closes a kept tooltip: a small round button in its top right corner. */
.close {
  position: absolute;
  top: 4px;
  right: 4px;
  z-index: 2;
  display: grid;
  place-items: center;
  width: 20px;
  height: 20px;
  padding: 0;
  font-family: var(--w-body);
  font-size: var(--w-fs-md);
  line-height: 1;
  color: #d8cfc0;
  cursor: pointer;
  background: #1a1612;
  border: 1px solid rgba(200, 200, 200, 0.55);
  border-radius: 50%;
}
.close:hover { color: #fff; background: #3a2c18; }
.normal { --tip: var(--w-r-normal); --tip-rgb: 200, 200, 200; }
.magic { --tip: var(--w-r-magic); --tip-rgb: 136, 136, 255; }
.rare { --tip: var(--w-r-rare); --tip-rgb: 255, 255, 119; }
.unique { --tip: var(--w-r-unique); --tip-rgb: 175, 96, 37; }
.currency { --tip: var(--w-r-currency); --tip-rgb: 170, 158, 130; }
.card { --tip: var(--w-r-divination); --tip-rgb: 127, 181, 214; }
.quest { --tip: var(--w-r-quest); --tip-rgb: 74, 230, 58; }
.lookupArt { display: block; margin: 0 auto var(--w-s2); max-height: 96px; }
.gem-r { --tip: var(--w-gem-r); --tip-rgb: 234, 111, 95; }
.gem-g { --tip: var(--w-gem-g); --tip-rgb: 114, 207, 100; }
.gem-b { --tip: var(--w-gem-b); --tip-rgb: 127, 168, 242; }
.gem-w { --tip: var(--w-gem-w); --tip-rgb: 230, 226, 216; }

.head {
  position: relative;
  padding: 5px 34px;
  color: var(--tip);
  font-size: var(--w-fs-xl);
  background: linear-gradient(90deg, rgba(var(--tip-rgb), 0.08), rgba(var(--tip-rgb), 0.26) 22%, rgba(var(--tip-rgb), 0.26) 78%, rgba(var(--tip-rgb), 0.08));
  border-bottom: 1px solid rgba(var(--tip-rgb), 0.7);
}
.double { padding-top: 7px; padding-bottom: 7px; }
/* Ends fixed, the middle repeats. Sized to the header, which grows with text scale. */
.art {
  display: flex;
  flex-direction: column;
  justify-content: center;
  min-height: 34px;
  padding: 2px 34px;
  background-position: left center, right center, center;
  background-size: auto 100%;
  background-repeat: no-repeat, no-repeat, repeat-x;
  border-bottom: 0;
}
.art.double { min-height: 54px; padding: 2px 46px; }
.sub { color: var(--tt-sub, inherit); font-size: var(--w-fs-lg); }
/* A PoE 2 skill's picture, as the game's skill tooltip: top right, behind the
 * text, fading out to the left (the fade is in the art). */
.skillArt { position: absolute; top: 0; right: 0; z-index: -1; width: 72%; height: auto; opacity: .6; pointer-events: none; }
/* A PoE 2 gem's icon, over the header's left end as the game draws it. */
.headIcon { position: absolute; left: 6px; top: 50%; width: 40px; height: 40px; transform: translateY(-50%); object-fit: contain; }
/* A PoE 2 gem, as the game's skill tooltip: its icon framed on the left, the
 * name and kind beside it, left-aligned. */
.gemHead {
  display: grid;
  grid-template-columns: auto 1fr;
  grid-template-rows: auto auto;
  column-gap: 10px;
  align-items: center;
  padding: 8px 14px 4px;
  text-align: left;
  background: none;
  border-bottom: 0;
}
.gemHead > .headIcon { position: static; grid-row: 1 / 3; width: 52px; height: 52px; transform: none; border: 1px solid #616161; background: #000; }
.gemHead > .sub { align-self: start; }
.gemHead > :not(.headIcon):not(.sub):not(.gemSockets) { align-self: end; }

/* A listed PoE 2 gem's support sockets: the game's rings in the header's top right. */
.gemSockets { position: absolute; top: 8px; right: 10px; display: flex; gap: 2px; }
.besideBadge { right: 46px; }

/* The badge and rings sit in the header's corner, not in the icon's grid cell
 * (an absolute grid child is placed in its own cell otherwise). */
.gemHead > :global([data-tip="gem-source"]), .gemHead > .gemSockets { grid-column: 1 / -1; grid-row: 1 / -1; }
.gemHead > :global([data-tip="gem-source"]) { top: 8px; transform: none; }
/* Pinned, the X takes the corner: the badge and rings move left of it. */
.pinned .head > :global([data-tip="gem-source"]) { right: 30px; }
.pinned .gemSockets { right: 30px; }
.pinned .besideBadge { right: 72px; }
.gemSockets > i { width: 24px; height: 24px; background: var(--socket-art) center / contain no-repeat; }
.influence { position: absolute; top: 50%; width: 24px; height: 24px; transform: translateY(-50%); object-fit: contain; }
.left { left: 5px; }
.right { right: 5px; }

.block { padding: 5px 14px; }
/* A line that fades out at both ends, as between the game's tooltip sections. */
.block + .block {
  background: var(--sep, none) center top / var(--sep-size, auto 8px) no-repeat, linear-gradient(90deg, transparent, var(--tt-sep, rgba(var(--tip-rgb), var(--sep-line, 0.6))), transparent) top / 80% 1px no-repeat;
}
.label { color: var(--tt-label, var(--w-faint)); }
.value { color: var(--tt-value, #fff); }
.mod { color: var(--tt-mod, var(--w-r-magic)); }
.crafted { color: var(--w-mod-crafted); }
.fractured { color: var(--w-mod-fractured); }
.vestigial { color: var(--w-mod-vestigial); }
.corrupted { color: var(--tt-corrupted, var(--w-down)); }
.note { color: var(--w-dim); font-family: var(--w-body); font-size: var(--w-fs-sm); white-space: pre-line; }
.sockets { display: flex; align-items: center; justify-content: center; gap: 8px; }
/* Unlinked groups stand further apart. */
:global(:root[data-woke-art]) .sockets { gap: 14px; }
.links { padding: 0 6px; color: #e8dcc0; font-weight: 600; font-size: var(--w-fs-sm); line-height: 1.5; border: 1px solid #3a2c18; background: #0f0b07; }
.links6 { color: #1a1209; background: linear-gradient(#e8c470, #a8792a); border-color: #7a5518; }

/* A listing's headings and tags need the room. */
.compareHead {
  padding: 6px 10px 0;
  border-top: 1px solid var(--tip-sep, rgba(200, 164, 106, 0.35));
  color: var(--w-accent);
  font-family: var(--w-caps-face);
  text-align: center;
}
.wide { max-width: 736px; --tip-range: #d9c48f; }
.modGap { height: 8px; }
.p-label { color: var(--tt-label, var(--w-faint)); }
/* A number that breaks down with Alt held: dotted, like a link. */
.canBreak > .p-aug, .canBreak > .p-value { text-decoration: underline dotted rgba(255, 255, 255, 0.35); text-underline-offset: 2px; cursor: help; }
.breakdown {
  margin: 3px auto 4px; padding: 4px 8px; max-width: 260px;
  background: rgba(0, 0, 0, 0.55); border: 1px solid rgba(136, 136, 255, 0.35); border-radius: 3px;
  font-size: 0.86em; text-align: left;
}
.breakdown > div { display: flex; justify-content: space-between; gap: 12px; color: var(--tt-label, var(--w-faint)); }
.breakdown > div > span:last-child { color: var(--tt-value, #fff); font-variant-numeric: tabular-nums; }
.breakdown > .bdTotal { border-top: 1px solid rgba(255, 255, 255, 0.15); margin-top: 2px; padding-top: 2px; }
.breakdown > .bdTotal > span:last-child { color: #8888ff; }
.p-value { color: var(--tt-value, #fff); }
.p-aug { color: var(--tt-mod, var(--w-r-magic)); }
/* The game's damage colours, cold and fire lifted to read on the dark tooltip. */
.p-fire { color: #d9543f; }
.p-cold { color: #6a9fd8; }
.p-lightning { color: #ffd700; }
.p-chaos { color: #d02090; }

/* What a base in a unique tier can drop as, most valuable first. */
.uniques {
  padding: 6px 12px;
  font-family: var(--w-body);
  font-size: var(--w-fs-sm);
  text-align: left;
  background: rgba(255, 255, 255, 0.03);
  border-top: 1px solid rgba(var(--tip-rgb), 0.4);
}
.uniqueRow {
  display: grid;
  grid-template-columns: minmax(128px, 1fr) minmax(72px, max-content) 104px;
  gap: var(--w-s2);
  align-items: center;
  min-height: 20px;
}
.uniqueName { color: var(--w-r-unique); }
/* A Viscera's effects: magic-mod blue, as the game shows them; the hovered one lit. */
.effectRow {
  display: grid;
  grid-template-columns: minmax(192px, 1fr) max-content;
  gap: var(--w-s3);
  align-items: baseline;
  padding: 1px 0;
  color: var(--w-r-magic);
}
.effectOn { color: var(--w-accent); }
.uniqueCell { display: flex; align-items: baseline; gap: var(--w-s2); min-width: 0; }
.noDrop { flex: none; color: var(--w-down); font-size: max(var(--w-fs-xs), 0.85em); }
/* Not a random drop: listed after the ones that are, faded. */
.restrictedRow { opacity: 0.6; }
.g-high { color: var(--w-accent); }
.g-mid { color: var(--w-dim); }
.g-trash { color: var(--w-down); }
.g-unknown { color: var(--w-faint); }

/* The price at the foot of a looked-up item. */
.strip {
  flex-wrap: wrap;
  row-gap: 2px;
  display: flex;
  align-items: center;
  gap: var(--w-s2);
  padding: 6px 12px;
  font-family: var(--w-body);
  font-size: var(--w-fs-sm);
  text-align: left;
  background: rgba(255, 255, 255, 0.03);
  border-top: 1px solid rgba(var(--tip-rgb), 0.4);
}
.span { margin-left: auto; }
.keyLine {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  padding: 3px 8px 4px;
  border-top: 1px solid var(--w-line);
  font-size: var(--w-fs-xs);
  color: var(--w-dim);
}
</style>
