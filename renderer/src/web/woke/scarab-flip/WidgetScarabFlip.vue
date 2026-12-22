<template>
  <Widget :config="config" move-handles="corners" :inline-edit="false">
    <!-- The best flip on hover, so a quick check doesn't open the panel. -->
    <DockItem :menu="dockMenu" id="scarab-flip" title="Flips" :show="dockShow" :wm-id="config.wmId" :game-click="poe2 ? undefined : runOutlines">
      <template #card>
        <div v-if="best" class="flex flex-col gap-0.5" style="padding: 2px var(--w-pad) 6px;">
          <span class="w-num">Best supply: <span v-item-tip="{ name: best.item, type: best.family.ninjaType }">{{ shortName(best.name) }}</span></span>
          <span class="w-dim w-num">{{ best.family.label }}, {{ best.method.label.toLowerCase() }}, +{{ fmt(best.profitEach) }} each<template v-if="best.profitPerDay != null">, up to {{ fmt(best.profitPerDay) }} a day</template></span>
        </div>
        <div v-else-if="poe2" class="w-dim" style="padding: 2px var(--w-pad) 6px;">Sell for: divines or {{ unitWord(sellSmall) }}, per currency</div>
        <div v-else class="w-dim" style="padding: 2px var(--w-pad) 6px;">Nothing worth flipping right now</div>
        <div v-if="clickHint" class="w-dim flex items-center gap-1" style="padding: 0 var(--w-pad) 6px;"><span aria-hidden="true" v-html="CLICK_GLYPH" />Outline the open stash tab</div>
      </template>
    </DockItem>
    <WPanel :title="config.wmTitle || 'Flips'" :icon="panelIcon" :updated="snapshot?.ts ?? null" :fresh-min="40" :stale-min="180" width="34rem">
      <!-- PoE 2 has one tab only (Sell for): no lone tab strip there (fl-poe2). -->
      <template v-if="!poe2" #tabs>
        <WTabs :model-value="tab" :options="tabOptions"
          @update:model-value="config.family = $event" />
      </template>
      <template v-if="tab !== SELL_FOR" #toolbar>
        <WSegmented v-if="family.methods.length > 1" :model-value="method.id"
          :options="family.methods.map(m => ({ value: m.id, label: m.label }))"
          @update:model-value="pickMethod($event)" />
        <WSegmented v-if="views.length > 1" :model-value="view" :options="views"
          @update:model-value="pickView($event)" />
      </template>

      <SellForList v-if="tab === SELL_FOR" :game="game" :league="league" :small="sellSmall" :sort="config.sellSort"
        :active="onScreen" :league-start="leagues.startedAt.value"
        @update:sort="config.sellSort = $event" @menu="rowMenu" @pick-league="openSettingsPage(wm, 'Game & league')" />
      <template v-else>
      <!-- The verdict as a recipe strip (fl-verdict): what goes in -> what comes
           out, and how many are worth it; the sentence is the strip's hover.
           The notes fold into chips at its end (fl-notes). -->
      <div v-if="recipe" :class="$style.recipe" class="w-num w-verdict" :title="verdictLine" data-flip-recipe>
        <span :class="$style.side" data-recipe-in>
          <span :class="$style.stack">
            <img v-item-tip="{ name: recipe.inItem, type: family.ninjaType }" :src="art(recipe.inItem)" alt="" :class="$style.art" draggable="false">
            <img v-for="i in Math.min(recipe.inCount, 3) - 1" :key="i" :src="art(recipe.inItem)" alt="" :class="[$style.art, $style.stacked]" draggable="false" aria-hidden="true">
          </span>
          <span class="w-faint">×{{ recipe.inCount }}</span>
          <template v-if="method.lifeforce && flip?.kind === 'pool'">
            <span class="w-faint">+</span>
            <img v-item-tip="{ name: lifeforceItem, type: 'Currency' }" :src="art(lifeforceItem)" alt="" :class="$style.art" draggable="false">
            <WPriceText :text="fmt(flip.cost)" data-recipe-cost />
          </template>
        </span>
        <i class="fas fa-long-arrow-alt-right" :class="$style.arrow" aria-hidden="true" />
        <span :class="$style.side" data-recipe-out>
          <img v-if="recipe.outItem" v-item-tip="{ name: recipe.outItem, type: family.ninjaType }" :src="art(recipe.outItem)" alt="" :class="$style.art" draggable="false">
          <i v-if="!recipe.outItem && recipe.avg != null" class="fas fa-dice" :class="$style.die" title="A random item from the pool" aria-label="random item" />
          <template v-if="recipe.avg != null"><span class="w-dim">avg</span> <b><WPriceText :text="fmt(recipe.avg)" /></b></template>
          <span v-else class="w-faint">×1</span>
        </span>
        <span :class="$style.grow" />
        <NoteChips :notes="notes" />
        <span class="w-chip" :class="{ on: buy.length > 0 }" :title="verdict" data-flip-worth><span :class="[$style.count, buy.length ? 'w-up' : 'w-faint']">{{ buy.length }}</span> worth it</span>
      </div>
      <div v-if="flip?.kind === 'range' && rangeSpan" :class="$style.verdict" class="w-num w-verdict" data-flip-range>
        <b>No odds measured</b>
        <span class="w-dim">{{ method.inputs }} {{ family.noun }}s give back 1 other: from <span v-item-tip="{ name: rangeSpan.low.name, type: family.ninjaType }">{{ shortName(rangeSpan.low.name) }}</span> at {{ fmt(rangeSpan.low.chaos) }} to <span v-item-tip="{ name: rangeSpan.high.name, type: family.ninjaType }">{{ shortName(rangeSpan.high.name) }}</span> at {{ fmt(rangeSpan.high.chaos) }}</span>
        <NoteChips :notes="notes" />
      </div>
      <div v-if="flip?.kind === 'tribes' && bestTribe" :class="$style.verdict" class="w-num w-verdict" data-flip-tribes>
        <b>Best 3 for 1: {{ bestTribe.tribe }}</b>
        <span class="w-dim"><WPriceText :text="`+${amount(bestTribe.profitEach!)}`" /> each, putting in <span v-item-tip="{ name: bestTribe.cheapest!.name, type: family.ninjaType }">{{ shortName(bestTribe.cheapest!.name) }}</span> at <WPriceText :text="fmt(bestTribe.cheapest!.chaos)" /></span>
        <NoteChips :notes="notes" />
      </div>
      <div v-if="flip?.kind === 'tribes' && flip.rows.length && !bestTribe" :class="$style.verdict" class="w-num w-verdict" data-flip-tribes>
        <b>No tribe is worth 3 for 1 right now</b>
        <span class="w-dim">3 Tattoos of one tribe give 1 random Tattoo of that tribe</span>
        <NoteChips :notes="notes" />
      </div>
      <div v-if="notes.length && !recipe && !(flip?.kind === 'range' && rangeSpan) && !(flip?.kind === 'tribes' && flip.rows.length)" :class="$style.noteLine">
        <NoteChips :notes="notes" />
      </div>

      <!-- x-states: art, a short line (the old sentence in its hover) and the fix. -->
      <WEmpty v-if="!league" :art="{ src: panelIcon }" icon="fas fa-recycle" data-flip-empty="league">
        No league picked
        <template #actions><WButton size="sm" icon="fas fa-cog" @click="openSettingsPage(wm, 'Game & league')">Pick a league</WButton></template>
      </WEmpty>
      <WSkeleton v-else-if="!snapshot" :rows="8" />
      <WEmpty v-else-if="!flip" :art="familyArt" icon="fas fa-recycle" data-flip-empty="prices" :title="`poe.ninja has no ${family.noun} prices yet.`">
        No {{ family.noun }} prices yet
      </WEmpty>
      <WEmpty v-else-if="flip.kind === 'no-pool'" :art="familyArt" icon="fas fa-recycle" data-flip-empty="no-pool" :title="`poe.ninja has ${family.noun} prices, but none this method can use yet.`">
        No usable {{ family.noun }} prices yet
      </WEmpty>
      <WEmpty v-else-if="flip.kind === 'no-cost'" :art="{ item: lifeforceItem }" icon="fas fa-recycle" data-flip-empty="no-cost" :title="`No ${method.lifeforce} Crystallised Lifeforce price yet, so the cost of a reroll is unknown.`">
        No {{ method.lifeforce }} lifeforce price yet
        <template #actions><WButton size="sm" icon="fas fa-cog" @click="openSettingsPage(wm, 'market')">Lifeforce per item</WButton></template>
      </WEmpty>

      <template v-else-if="flip.kind === 'range'">
        <WEmpty v-if="!flip.rows.length" :art="familyArt" icon="fas fa-recycle" :title="`Too few priced ${family.noun}s to show a range.`">Too few prices for a range</WEmpty>
        <template v-else>
          <div class="w-row w-row--head" :class="$style.rangeGrid">
            <span>{{ capitalize(family.noun) }}</span><span class="text-right">Price</span>
            <span class="text-right" :title="`What ${method.inputs} of this cost`">Cost of {{ method.inputs }}</span>
            <span class="text-right" title="The cheapest and priciest result one recipe can give, after your sell discount">Gives back</span>
          </div>
          <div v-for="r in flip.rows" :key="r.name" class="w-row" :class="$style.rangeGrid" @contextmenu="rowMenu($event, r.name)">
            <FlipName :name="r.name" :item="r.name" :type="family.ninjaType" />
            <WPrice :chaos="r.chaos" :divine="divine" class="text-right" />
            <WPrice :chaos="r.cost" :divine="divine" class="text-right" />
            <span class="text-right w-num" :class="r.low.chaos > r.cost ? 'w-up' : r.high.chaos < r.cost ? 'w-down' : ''"
              :title="r.low.chaos > r.cost ? 'Even the worst result pays' : r.high.chaos < r.cost ? 'Even the best result loses' : 'Could go either way'"><WPriceText :text="spanText(r.low.chaos, r.high.chaos)" /></span>
          </div>
        </template>
      </template>

      <template v-else-if="flip.kind === 'tribes'">
        <WEmpty v-if="!flip.rows.length" :art="familyArt" icon="fas fa-recycle" title="poe.ninja has no tribe Tattoo prices yet.">No Tattoo prices yet</WEmpty>
        <template v-else>
          <div class="w-row w-row--head" :class="$style.tribeGrid">
            <span>Tribe</span>
            <span class="text-right" title="What one Tattoo from the recipe sells for on average, after your sell discount">Average</span>
            <span class="text-right" title="The cheapest Tattoo of the tribe to put in">Cheapest</span>
            <span class="text-right" title="Average result minus 3 of the cheapest, per Tattoo put in">3 for 1</span>
          </div>
          <template v-for="r in flip.rows" :key="r.tribe">
            <div role="button" tabindex="0" class="w-row" :class="[$style.tribeGrid, $style.tribeRow]" :aria-expanded="openTribe === r.tribe" :data-tribe="r.tribe"
              :data-tip-acts="openTribe === r.tribe ? 'click:Hide its Tattoos' : 'click:Show its Tattoos'" :title="r.tribe" @click="toggleTribe(r.tribe)" @keydown.enter.prevent="toggleTribe(r.tribe)" @keydown.space.prevent="toggleTribe(r.tribe)">
              <span class="flex items-center gap-1 min-w-0">
                <img v-if="tribeIcon(r.tribe)" :src="tribeIcon(r.tribe)!" alt="" :class="$style.tribeIcon" draggable="false" @error="($event.target as HTMLImageElement).style.visibility = 'hidden'">
                <span class="w-trunc">{{ r.tribe }}</span>
                <span v-if="r === bestTribe" class="w-up" :class="$style.bestTag">best</span>
                <span v-else-if="r.unpriced" class="w-warn w-num" :class="$style.bestTag" :title="`${r.unpriced} of its Tattoos have no price and count at its cheapest, so the average is a guess`">{{ r.unpriced }} unpriced</span>
              </span>
              <WPrice :chaos="r.average" :divine="divine" class="text-right" />
              <span class="text-right w-num w-trunc">
                <template v-if="r.cheapest"><span v-item-tip="{ name: r.cheapest.name, type: family.ninjaType }">{{ roleName(r.cheapest.name) }}</span> <WPriceText :text="amount(r.cheapest.chaos)" /></template>
              </span>
              <span class="text-right w-num" :class="r.profitEach == null ? 'w-faint' : r.profitEach > 0 ? 'w-up' : 'w-down'"><WPrice v-if="r.profitEach == null" :chaos="null" /><WPriceText v-else :text="signedAmount(r.profitEach)" /></span>
            </div>
            <template v-if="openTribe === r.tribe">
              <div v-for="t in r.tattoos" :key="t.name" class="w-row" :class="[$style.tattooGrid]" @contextmenu="rowMenu($event, t.name)">
                <FlipName :name="t.name" :item="t.name" :type="family.ninjaType" />
                <WPrice :chaos="t.unpriced ? null : t.chaos" :divine="divine" class="text-right" none="No poe.ninja price yet: counted at the tribe's cheapest" />
                <span class="text-right w-num w-dim" title="Chance of this result">{{ pct(t.share) }}</span>
                <span v-if="t.unpriced" />
                <span v-else class="text-right w-num" :class="tattooProfitEach(r, t.chaos) > 0 ? 'w-up' : 'w-down'" title="Put in with 2 more like it, per Tattoo"><WPriceText :text="signedAmount(tattooProfitEach(r, t.chaos))" /></span>
              </div>
            </template>
          </template>
        </template>
      </template>

      <template v-else-if="view === 'buy'">
        <WEmpty v-if="!buy.length" :art="familyArt" icon="fas fa-recycle" data-flip-empty="none-worth" :title="`No ${family.noun} is worth flipping this way right now.`">
          Nothing worth flipping
        </WEmpty>
        <template v-else>
          <div class="w-row w-row--head" :class="$style.buyGrid">
            <span v-for="c in buyColumns" :key="c.key" :class="c.key === 'item' ? '' : 'text-right'">
              <WSortHead :label="c.label" :active="sort.key === c.key" :desc="sort.dir !== 'asc'" :align="c.key === 'item' ? 'left' : 'right'" :title="c.title" @sort="pickSort(c.key)" />
            </span>
          </div>
          <div v-for="r in buy" :key="r.name" class="w-row" :class="$style.buyGrid" @contextmenu="rowMenu($event, itemName(r))">
            <FlipName :name="r.name" :item="itemName(r)" :type="family.ninjaType" :rare-cheap="'rareCheap' in r && r.rareCheap" :source="'weightSource' in r ? r.weightSource : undefined" />
            <WPrice :chaos="r.chaos" :divine="divine" class="text-right" />
            <WPriceText :text="`+${amount(r.profitEach)}`" class="text-right w-up w-num" />
            <span v-if="hasVolume" class="text-right"><SupplyBars :level="supplyLevel(r.supplyPerDay)" :per-day="r.supplyPerDay" /></span>
          </div>
        </template>
      </template>

      <template v-else-if="view === 'odds' && odds">
        <!-- fl-odds: the numbers as a stat strip, the safe buy line in gold;
             each sentence is its cell's hover. -->
        <div :class="$style.oddsStrip" data-flip-odds>
          <WStatStrip :cells="oddsCells">
            <template #avg><WPriceText :text="fmt(odds.saleValue)" /></template>
            <template #half><WPriceText :text="fmt(odds.medianResult ?? 0)" /></template>
            <template #safe><WPriceText :text="fmt(safeLine ?? 0)" /></template>
          </WStatStrip>
        </div>
        <div :class="$style.legend">
          <span><i :class="[$style.key, $style.chance]" />Chance of this result</span>
          <span><i :class="[$style.key, $style.value]" />Share of the value</span>
        </div>
        <div v-for="b in odds.buckets" :key="b.label" :class="$style.bucket" class="w-num">
          <span>{{ b.label }}</span>
          <div :class="$style.track">
            <div :class="[$style.fill, $style.chance]" :style="{ width: `${b.chance / oddsScale * 100}%` }" />
            <div :class="[$style.fill, $style.value]" :style="{ width: `${b.valueShare / oddsScale * 100}%` }" />
          </div>
          <span class="w-dim text-right">{{ pct(b.chance) }}</span>
          <span class="text-right" :style="{ color: 'var(--w-accent)' }">{{ pct(b.valueShare) }}</span>
        </div>
        <div class="w-group-label">Biggest sources of value</div>
        <div v-for="s in odds.sources" :key="s.name" class="w-row" :class="$style.sourceGrid" @contextmenu="rowMenu($event, s.name)">
          <span v-item-tip="{ name: s.name, type: family.ninjaType }" class="w-trunc">{{ shortName(s.name) }}</span>
          <WPrice :chaos="s.chaos" :divine="divine" class="text-right" />
          <span class="text-right w-num w-dim">{{ pct(s.valueShare) }}</span>
        </div>
      </template>

      <template v-else-if="pool">
        <div :class="$style.note" class="w-num">
          Rare but cheap, so they may rise later. Hold them rather than flipping them.
          <WInfo :text="`These drop under ${pct(family.rareShare ?? 0)} of the time but cost less than a third of a typical rare ${family.noun}${pool.typicalRare != null ? ` (${fmt(pool.typicalRare)})` : ''}.`" />
        </div>
        <WEmpty v-if="!rareCheap.length" :art="familyArt" icon="fas fa-star" :title="`No exceptionally rare ${family.noun} is cheap right now.`">None rare and cheap now</WEmpty>
        <template v-else>
          <div class="w-row w-row--head" :class="$style.rareGrid">
            <span>{{ capitalize(family.noun) }}</span><span class="text-right">Price</span><span class="text-right" title="Chance per flip or drop, from the weights">Drops</span>
            <span v-if="hasVolume" class="text-right" :title="SUPPLY_TITLE">Supply</span>
          </div>
          <div v-for="r in rareCheap" :key="r.name" class="w-row" :class="$style.rareGrid" @contextmenu="rowMenu($event, r.name)">
            <FlipName :name="r.name" :item="r.name" :type="family.ninjaType" :rare-cheap="r.rareCheap" :source="r.weightSource" />
            <WPrice :chaos="r.chaos" :divine="divine" class="text-right" />
            <span class="text-right w-dim w-num">1 in {{ Math.round(1 / r.share).toLocaleString('en-US') }}</span>
            <span v-if="hasVolume" class="text-right"><SupplyBars :level="supplyLevel(r.supplyPerDay)" :per-day="r.supplyPerDay" /></span>
          </div>
        </template>
      </template>
      </template>

      <!-- fl-foot: a source chip (the sentence in its hover), Weights as a
           button and the freshness dot. -->
      <template v-if="tab === SELL_FOR" #footer>
        <span class="w-chip" :class="$style.source" :title="SELL_FOR_SOURCE" data-flip-source><i class="fas fa-exchange-alt" aria-hidden="true" /> Currency Exchange</span>
        <WAgeDot :at="sellAt" :loading="sellLoading" source="poe.ninja" :class="$style.age" />
      </template>
      <template v-else #footer>
        <span class="w-chip w-num" :class="$style.source" :title="footerTitle" data-flip-source><i class="fas fa-balance-scale" aria-hidden="true" /> <span class="w-trunc">{{ sourceChip }}</span></span>
        <WButton v-if="pool || flip?.kind === 'range' || flip?.kind === 'tribes'" size="sm" icon="fas fa-sliders-h" @click="openWeights">Weights</WButton>
        <WAgeDot :at="snapshot?.ts ?? null" :loading="!snapshot && !!league" :fresh-min="40" :stale-min="180" source="poe.ninja" :class="$style.age" />
      </template>
    </WPanel>
  </Widget>
</template>

<script lang="ts">
import { widgetScarabFlipSpec } from '../widget-specs'

export default { widget: widgetScarabFlipSpec }
</script>

<script setup lang="ts">
import { popupAnchor } from '../ui/window-anchor'
import { computed, defineComponent, h, inject, onUnmounted, shallowRef, watch, withDirectives } from 'vue'
import type { PropType } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { Host, MainProcess } from '@/web/background/IPC'
import { useLeagues } from '@/web/background/Leagues'
import { WButton, WInfo, WPanel, WTabs, WSegmented, WPrice, WPriceText, WEmpty, WSkeleton, toast, vItemTip } from '../ui'
import WStatStrip from '../ui/WStatStrip.vue'
import type { StatCell } from '../ui/WStatStrip.vue'
import WAgeDot from '../ui/WAgeDot.vue'
import NoteChips from './NoteChips.vue'
import type { FlipNote } from './NoteChips.vue'
import SupplyBars from './SupplyBars.vue'
import { sellGapKey, sellGapState } from './sell-for-read'
import { MOUSE_GLYPHS } from '../ui/mouse-glyph'
import { openItemMenu } from '../ui/tooltip/item-menu'
import WSortHead from '../ui/WSortHead.vue'
import { copyText } from '../ui/copy'
import { formatChaos, formatPrice, formatSigned, worthADivine } from '../ui/format'
import { usePriceText } from '../shared/price'
import { gameIcon, moduleIcon } from '../ui/game-icons'
import { useMarketCollector } from '../market/collector'
import { latestSnapshots } from '../market/db'
import { countedSnapshot } from '../market/parse'
import type { Snapshot } from '../market/types'
import DockItem from '../dock/DockItem.vue'
import { dockConfig, dockIconEl, openSettingsPage } from '../dock/dock'
import type { DockMenuAction } from '../dock/dock'
import { useZone } from '../shared/zone'
import { DEFAULT_FLIP_SORT, JACKPOT_CHAOS, SUPPLY_HIGH, SUPPLY_MEDIUM, buyList, firstSortDir, isTraded, flipOdds, parseExchange, rareCheapList, sortFlips, supplyLevel } from './calc'
import type { FlipRow, FlipSortKey, UpgradeRow, WeightSource } from './calc'
import { DEFAULT_LIFEFORCE_PER_ITEM, FAMILIES, RANGE_NOTE, bestFlip, knownFamily, parseLifeforce, priceFlip, pricedFamilies, shortName, shownFamily, unpricedShare } from './families'
import type { Exchanges, FlipMethodId } from './families'
import { stashHotkeyTarget } from './widget'
import type { ScarabFlipWidget } from './widget'
import { hostRequest } from '../shared/host'
import { buildMarks, clearStashMarks, justCleared, stashClearCount, stashMarks } from './stash-marks'
import type { StashRead } from './stash-marks'
import { tattooProfitEach, tribeIconItem } from './tattoos'
import { useGoto } from '../tab-bar/goto'
import { GOTO_TARGETS } from '../tab-bar/goto-targets'
import { activeGame } from '../game'
import { divineChaos, exaltChaos, exaltRateRaw, inDivines } from '../ui/small-unit'
import SellForList from './SellForList.vue'
import { unitWord } from './sell-for'
import type { SmallId } from './sell-for'
import { useWidgetVisible } from '../shared/visible-clock'
import type { TattooTribe } from './tattoos'

const props = defineProps<{
  config: ScarabFlipWidget
}>()

const wm = inject<WidgetManager>('wm')!

if (props.config.wmFlags[0] === 'uninitialized') {
  props.config.wmFlags = ['invisible-on-blur']
  props.config.wmTitle = 'Flips'
  props.config.anchor = popupAnchor()
  props.config.tab = 'buy'
  props.config.sellDiscount = 0
  props.config.reroll = false
  props.config.hideUntraded = true
  wm.show(props.config.wmId)
}
// Placed back when the panel only did scarabs.
if (props.config.wmTitle === 'Scarab flip') props.config.wmTitle = 'Flips'

const collector = useMarketCollector({ poll: true })
// Town and hideout only, like the other economy icons: in a map it would sit
// on screen and keep a hover timer running.
const zone = useZone()
const leagues = useLeagues()
const league = computed(() => leagues.selectedId.value)

// Flips' recipes are PoE 1's; PoE 2 has only the Sell for tab.
const game = activeGame.value
const poe2 = game === 'poe2'

const snapshot = shallowRef<Snapshot | null>(null)
const exchanges = shallowRef<Exchanges>(new Map())

// A slow read for the previous league must not land after a newer one.
let loadSeq = 0
async function load () {
  const seq = ++loadSeq
  const id = league.value
  if (!id) { snapshot.value = null; return }
  try {
    const [snap] = await latestSnapshots(id, 1)
    if (seq === loadSeq) snapshot.value = snap ? countedSnapshot(snap) : null
  } catch {
    if (seq === loadSeq) snapshot.value = null
  }
  if (!poe2) loadExchanges(id)
}

// The dense prices have no volume, so each family's exchange feed is fetched
// alongside them, and tracked by itself: a failed feed only costs that family
// its volume, and only it is asked for again, after a longer wait than a good
// one gets if it might be rate limited.
const EXCHANGE_MAX_AGE_MS = 20 * 60 * 1000
const EXCHANGE_RETRY_MS = 5 * 60 * 1000
const EXCHANGE_TYPES = [...new Set(FAMILIES.map(f => f.ninjaType))]
let feedLeague: string | undefined
const nextFetch = new Map<string, number>()
const fetching = new Set<string>()

function loadExchanges (id: string) {
  if (feedLeague !== id) {
    feedLeague = id
    nextFetch.clear()
    fetching.clear()
    exchanges.value = new Map()
  }
  const now = Date.now()
  for (const type of EXCHANGE_TYPES) {
    if (fetching.has(type) || now < (nextFetch.get(type) ?? 0)) continue
    fetching.add(type)
    fetchExchange(id, type).catch(() => null).then(parsed => {
      // The league changed while this was in flight: it isn't this league's data.
      if (feedLeague !== id) return
      fetching.delete(type)
      nextFetch.set(type, Date.now() + (parsed ? EXCHANGE_MAX_AGE_MS : EXCHANGE_RETRY_MS))
      // A failure keeps the last good feed; a stale price beats no volume.
      const previous = exchanges.value.get(type) ?? null
      exchanges.value = new Map(exchanges.value).set(type, parsed ?? previous)
    })
  }
}

async function fetchExchange (id: string, type: string) {
  const response = await Host.proxy(`poe.ninja/poe1/api/economy/exchange/current/overview?league=${encodeURIComponent(id)}&type=${type}`)
  return response.ok ? parseExchange(await response.json()) : null
}
watch([league, collector.revision], load, { immediate: true })

const dockShow = computed(() => Boolean(snapshot.value) && (zone.kind === 'town' || zone.kind === 'hideout'))
// A tab Show me asked for stays even before poe.ninja prices it, so Show me lands on it.
const pinnedFamily = shallowRef<string | null>(null)
const families = computed(() => {
  if (poe2) return []
  const priced = pricedFamilies(snapshot.value?.items)
  const pinned = pinnedFamily.value ? knownFamily(pinnedFamily.value) : null
  return pinned && !priced.includes(pinned) ? [...priced, pinned] : priced
})
const family = computed(() => shownFamily(props.config.family, families.value))
// The Sell for tab sits after the families; it's the only one in PoE 2.
const SELL_FOR = 'sell-for'
const tab = computed(() => poe2 || props.config.family === SELL_FOR ? SELL_FOR : family.value.id)
const tabOptions = computed(() => [...families.value.map(f => ({ value: f.id, label: f.label })), { value: SELL_FOR, label: GOTO_TARGETS['woke-scarab-flip']['sell-for'] }])
// Divines against the small unit: chaos in PoE 1; exalts in PoE 2 unless the
// player shows prices in chaos (Settings > Price check).
const sellSmall = computed<SmallId>(() => poe2 && !(exaltRateRaw.value && !exaltChaos.value) ? 'exalted' : 'chaos')
// Shown and not minimized: Sell for asks poe.ninja only then.
const shown = useWidgetVisible(() => props.config)
const onScreen = computed(() => shown.value && !(props.config as { wokeMinimized?: unknown }).wokeMinimized)
const SELL_FOR_SOURCE = 'Rates: poe.ninja, from the in-game Currency Exchange.'
// Sell for's own read, for the footer's freshness dot.
const sellMine = computed(() => {
  const s = sellGapState.value
  return league.value && s?.key === sellGapKey(game, league.value, sellSmall.value) ? s : null
})
const sellAt = computed(() => sellMine.value && !sellMine.value.loading ? sellMine.value.at : null)
const sellLoading = computed(() => !!league.value && (!sellMine.value || sellMine.value.loading))

const method = computed(() => {
  const picked = props.config.methods?.[family.value.id]
  return family.value.methods.find(m => m.id === picked) ?? family.value.methods[0]
})
function pickMethod (id: string) {
  props.config.methods = { ...props.config.methods, [family.value.id]: id as FlipMethodId }
}
function pickView (id: string) {
  props.config.tab = id as ScarabFlipWidget['tab']
}
const lifeforcePerItem = computed(() => parseLifeforce(props.config.lifeforcePerItem ?? '') ?? DEFAULT_LIFEFORCE_PER_ITEM)
const options = computed(() => ({ sellDiscount: props.config.sellDiscount / 100, reroll: props.config.reroll }))

const flip = computed(() => snapshot.value
  ? priceFlip(family.value, method.value, snapshot.value.items, exchanges.value, options.value, lifeforcePerItem.value, props.config.weights, props.config.hideUntraded)
  : null)
const pool = computed(() => flip.value?.kind === 'pool' ? flip.value.model : null)
const rows = computed<Array<FlipRow | UpgradeRow>>(() => {
  if (flip.value?.kind === 'pool') return flip.value.model.rows
  return flip.value?.kind === 'upgrade' ? flip.value.rows : []
})
// Only for the icon, which is off in maps, so maps don't pay for the ranking.
const best = computed(() => !poe2 && snapshot.value && dockShow.value
  ? bestFlip(snapshot.value.items, exchanges.value, options.value, lifeforcePerItem.value, props.config.weights)
  : null)

useGoto(props.config, 'woke-scarab-flip', {
  'tattoos': () => {
    pinnedFamily.value = 'tattoos'
    props.config.family = 'tattoos'
  },
  'sell-for': () => { props.config.family = SELL_FOR }
})

// Tattoos: the tribe whose list is open, and the best tribe to vendor.
const openTribe = shallowRef<TattooTribe | null>(null)
const bestTribe = computed(() => {
  if (flip.value?.kind !== 'tribes') return null
  // A tribe with an unpriced Tattoo has a guessed average, so it isn't called best.
  const top = flip.value.rows.find(r => !r.unpriced)
  return top?.profitEach != null && top.profitEach > 0 && top.cheapest ? top : null
})
const countOwnWeights = computed(() => Object.values(props.config.weights?.[family.value.id] ?? {}).filter(w => typeof w === 'number' && Number.isFinite(w) && w >= 0).length)
function toggleTribe (tribe: TattooTribe) { openTribe.value = openTribe.value === tribe ? null : tribe }
function tribeIcon (tribe: TattooTribe) { return gameIcon(tribeIconItem(tribe)) }
// "Tattoo of the Kitava Rebel" -> "Rebel": the row already names the tribe.
function roleName (name: string) { return shortName(name).replace(/^\S+ /, '') }
function signedAmount (chaos: number) { return formatSigned(chaos, amount) }

// Odds and rarity need weights, so a known-result flip only has its list.
const views = computed(() => {
  if (!pool.value) return []
  const list = [{ value: 'buy', label: 'Buy list' }, { value: 'odds', label: 'Odds' }]
  if (family.value.rareShare != null) list.push({ value: 'rare', label: `Rare & cheap ${rareCheap.value.length}` })
  return list
})
const view = computed(() => views.value.some(v => v.value === props.config.tab) ? props.config.tab : 'buy')

const SUPPLY_TITLE = `Trades a day on the in-game currency exchange (poe.ninja). High: ${SUPPLY_HIGH}+, Medium: ${SUPPLY_MEDIUM}+.`
const supplyTitle = computed(() => flip.value?.kind === 'upgrade'
  ? `${SUPPLY_TITLE} For a recipe, the thinner of its two tiers counts.`
  : SUPPLY_TITLE)
const panelIcon = moduleIcon('scarab-flip').art ?? undefined
const hasVolume = computed(() => rows.value.some(r => r.tradedChaos != null))
const SORT_KEYS: FlipSortKey[] = ['item', 'price', 'profit', 'supply']
// Saved configs can be edited by hand, and a tab with no volume has no Supply column.
const sort = computed(() => {
  const saved = props.config.sort
  if (!saved || !SORT_KEYS.includes(saved.key) || (saved.dir !== 'asc' && saved.dir !== 'desc')) return DEFAULT_FLIP_SORT
  return saved.key === 'supply' && !hasVolume.value ? DEFAULT_FLIP_SORT : saved
})
function pickSort (key: FlipSortKey) {
  const { key: current, dir } = sort.value
  props.config.sort = { key, dir: current !== key ? firstSortDir(key) : dir === 'asc' ? 'desc' : 'asc' }
}
const buyColumns = computed(() => {
  const list: Array<{ key: FlipSortKey, label: string, title?: string }> = [
    { key: 'item', label: capitalize(family.value.noun) },
    { key: 'price', label: 'Price' },
    { key: 'profit', label: 'Profit each', title: profitTitle.value }
  ]
  if (hasVolume.value) list.push({ key: 'supply', label: 'Supply', title: supplyTitle.value })
  return list
})
const buy = computed(() => sortFlips<FlipRow | UpgradeRow>(buyList(rows.value, props.config.hideUntraded), sort.value, shortName))
const rareCheap = computed(() => pool.value ? rareCheapList(pool.value) : [])
const odds = computed(() => pool.value ? flipOdds(pool.value) : null)
// What the family's opener is worth used: the average result, after the sell discount.
const openerValue = computed(() => family.value.opener && odds.value && odds.value.saleValue > 0 ? odds.value.saleValue : null)
// Unmeasured odds: the cheapest and priciest result over the whole pool.
const rangeSpan = computed(() => {
  if (flip.value?.kind !== 'range' || !flip.value.rows.length) return null
  const rows = flip.value.rows
  const low = rows.reduce((a, r) => r.low.chaos < a.chaos ? r.low : a, rows[0].low)
  const high = rows.reduce((a, r) => r.high.chaos > a.chaos ? r.high : a, rows[0].high)
  return { low, high }
})
// What the opener can give: any one of the family, so its full range.
const openerSpan = computed(() => {
  if (!family.value.opener || !rangeSpan.value) return null
  return { low: rangeSpan.value.low.chaos, high: rangeSpan.value.high.chaos }
})
// Both bars use one scale, so a long value bar means more than a long chance bar.
const oddsScale = computed(() => Math.max(...(odds.value?.buckets ?? []).flatMap(b => [b.chance, b.valueShare]), 0.0001))

const flipWord = computed(() => method.value.id === 'harvest' ? 'reroll' : 'recipe')
// The family's art for its empty states: the first item poe.ninja prices, or the tool's icon.
const familyArt = computed(() => {
  const name = snapshot.value?.items.find(i => family.value.match(i.name))?.name
  return name && gameIcon(name) ? { item: name } : panelIcon ? { src: panelIcon } : undefined
})
// An item's art, or the tool's icon when there is none.
function art (name: string) { return gameIcon(name) ?? panelIcon }
const lifeforceItem = computed(() => `${method.value.lifeforce ?? 'Primal'} Crystallised Lifeforce`)
// What the recipe strip draws: the item to put in (the top of the buy list, or
// the cheapest when nothing pays), how many, and what comes out.
const recipe = computed(() => {
  const f = flip.value
  if (f?.kind === 'pool') {
    const top = buy.value[0] as FlipRow | undefined
    const input = top ?? [...f.model.rows].sort((a, b) => a.chaos - b.chaos)[0]
    if (!input) return null
    return { inItem: input.name, inCount: method.value.inputs, outItem: null, avg: f.model.recipeValue as number | null }
  }
  if (f?.kind === 'upgrade') {
    const top = (buy.value[0] ?? [...f.rows].sort((a, b) => b.profitEach - a.profitEach)[0]) as UpgradeRow | undefined
    if (!top) return null
    return { inItem: top.from, inCount: method.value.inputs, outItem: top.into, avg: null }
  }
  return null
})
// The sentence the strip replaced, for its hover.
const verdictLine = computed(() => verdictSub.value ? `${verdict.value}. ${verdictSub.value}.` : `${verdict.value}.`)
// The safe buy line: each input's worth with the jackpots left out.
const safeLine = computed(() => odds.value?.jackpotOneIn && pool.value ? (odds.value.withoutJackpot - pool.value.recipe.cost) / pool.value.recipe.inputs : null)
const oddsCells = computed<StatCell[]>(() => {
  const o = odds.value
  if (!o) return []
  const cells: StatCell[] = [{ label: 'Average', slot: 'avg', big: true, title: `Average sale before ${flipWord.value}s: ${fmt(o.saleValue)}.` }]
  if (o.medianResult != null) cells.push({ label: 'Half under', slot: 'half', title: `Half return ${fmt(o.medianResult)} or less.` })
  if (o.jackpotOneIn && safeLine.value != null) {
    const oneIn = Math.round(o.jackpotOneIn)
    cells.push({ label: `Jackpot ${JACKPOT_CHAOS}c+`, value: `1 in ${oneIn.toLocaleString('en-US')}`, title: `A ${JACKPOT_CHAOS}c+ result comes about 1 in ${oneIn} ${flipWord.value}s.` })
    cells.push({ label: 'Safe buy line', slot: 'safe', tone: 'gold', title: `Without those, a ${flipWord.value} sells for ${fmt(o.withoutJackpot)}, so ${fmt(safeLine.value)} each is the safer buy line.` })
  }
  return cells
})
const verdict = computed(() => {
  // Each row's break-even leaves its own type out of the pool, so one
  // pool-wide "buy under" price would disagree with the list below.
  const n = buy.value.length
  if (!n) return 'Nothing worth flipping right now'
  const verb = method.value.id === 'harvest' ? 'rerolling' : method.value.id === 'upgrade' ? 'upgrading' : 'vendoring'
  return `${n} ${family.value.noun}${n === 1 ? '' : 's'} worth ${verb}`
})
const verdictSub = computed(() => {
  if (flip.value?.kind === 'upgrade') return '3 of a tier give 1 of the next, so there are no odds to weigh'
  if (flip.value?.kind !== 'pool') return ''
  const value = `A ${flipWord.value} returns ${fmt(flip.value.model.recipeValue)} on average`
  return method.value.lifeforce ? `${value}, for ${fmt(flip.value.cost)} of ${method.value.lifeforce} lifeforce` : value
})
const profitTitle = computed(() => {
  const { inputs } = method.value
  if (method.value.id === 'upgrade') return `What each item you put in makes: the price of the next tier after your sell discount, minus ${inputs} of this one, divided by ${inputs}.`
  if (method.value.lifeforce) return 'What each item makes: the return of a reroll, minus the item and the lifeforce. Lifeforce per item is in Settings, under Market & flips.'
  return `What each item you put in makes: the return of a recipe, minus its ${inputs} items, divided by ${inputs}.`
})

const unpriced = computed(() => flip.value?.kind === 'pool' ? unpricedShare(family.value, flip.value.quotes) : 0)
const warning = computed(() => {
  if (!pool.value) return ''
  if (family.value.lowConfidence) return family.value.lowConfidence
  return unpriced.value >= 0.1
    ? `${pct(unpriced.value)} of the sampled weight is on ${family.value.noun}s poe.ninja doesn't price. They are left out, so if they still drop the average is too high.`
    : ''
})

// The notes above the table, as chips (fl-notes): a few words each, the full
// sentence in the hover.
const notes = computed<FlipNote[]>(() => {
  const list: FlipNote[] = []
  const f = flip.value
  if (f?.kind === 'range') list.push({ key: 'range', label: 'no odds', title: RANGE_NOTE, warn: true })
  if (f?.kind === 'tribes' && !countOwnWeights.value && family.value.lowConfidence) list.push({ key: 'guess', label: 'guessed odds', title: family.value.lowConfidence, warn: true })
  if (warning.value) {
    list.push(family.value.lowConfidence
      ? { key: 'low-confidence', label: 'low confidence', title: warning.value, warn: true }
      : { key: 'unpriced', label: `${pct(unpriced.value)} unpriced`, title: warning.value, warn: true })
  }
  const opener = family.value.opener
  if (opener && openerSpan.value) {
    list.push({ key: 'opener', item: opener, type: family.value.ninjaType, label: `opens ${spanText(openerSpan.value.low, openerSpan.value.high)}`, title: `${opener} opens to any ${family.value.noun}, worth ${fmt(openerSpan.value.low)} to ${fmt(openerSpan.value.high)}. It has no price to buy at.` })
  }
  if (opener && openerValue.value != null) {
    const equal = family.value.lowConfidence && !countOf('yours') ? ', with every result counted as equally likely' : ''
    list.push({ key: 'opener', item: opener, type: family.value.ninjaType, label: `opens avg ${amount(openerValue.value)}`, title: `${opener} opens to ${fmt(openerValue.value)} on average${equal}. It has no price to buy at.` })
  }
  return list
})

const feedNote = computed(() => {
  const feed = exchanges.value.get(family.value.ninjaType)
  if (feed) return 'Prices and volume: poe.ninja exchange.'
  return feed === undefined ? 'Prices: poe.ninja. Volume is still loading.' : "Prices: poe.ninja. Volume is missing because the exchange feed didn't load."
})

const countOf = (source: WeightSource) => pool.value?.rows.filter(r => r.weightSource === source).length ?? 0

// The footer's source chip: the weights' source in a few words, and the marks.
const sourceChip = computed(() => {
  const left = pool.value?.unrated.length
  const short = family.value.sourceShort ?? family.value.source.split('. ')[0].replace(/^Weights: /, '').replace(/\.$/, '')
  const marks = [
    countOf('estimate') ? `${countOf('estimate')} estimated` : '',
    countOf('yours') ? `${countOf('yours')} yours` : '',
    left ? `${left} left out` : ''
  ].filter(Boolean)
  return marks.length ? `${short} · ${marks.join(', ')}` : short
})

// The page opens at its top, with Market and Investments above these.
function openWeights () {
  openSettingsPage(wm, 'market')
  const scroll = (tries: number) => {
    const list = document.querySelector('[data-flip-weights]')
    if (list) list.scrollIntoView({ block: 'start' })
    else if (tries > 0) setTimeout(() => { scroll(tries - 1) }, 50)
  }
  scroll(20)
}

const footerTitle = computed(() => {
  const estimated = countOf('estimate')
  const left = pool.value?.unrated.join(', ')
  return [
    family.value.source,
    estimated ? `${estimated} with no measured weight use the average. EV leans on those guesses: check them in Settings.` : '',
    left ? `No weight, left out: ${left}.` : '',
    feedNote.value
  ].filter(Boolean).join('\n\n')
})

const WEIGHT_CHIP = 'flex: none; padding: 0 3px; border: 1px solid currentColor; border-radius: var(--w-r-sm); font-size: var(--w-fs-xs); font-weight: 600; line-height: 1.3;'

const FlipName = defineComponent({
  props: {
    name: { type: String, required: true },
    item: { type: String, required: true },
    // The poe.ninja row type, for the tooltip and its menu.
    type: { type: String, default: undefined },
    rareCheap: { type: Boolean, default: false },
    source: { type: String as PropType<WeightSource>, default: undefined }
  },
  setup (p) {
    return () => {
      const icon = gameIcon(p.item)
      return h('span', { class: 'flex items-center gap-1 min-w-0', title: p.item }, [
        icon ? h('img', { src: icon, style: 'width: 20px; height: 20px; object-fit: contain; flex: none;', alt: '', loading: 'lazy', decoding: 'async', draggable: 'false' }) : null,
        // The name carries the item tooltip; the chips after it keep their own hints.
        withDirectives(h('span', { class: 'w-trunc' }, shortName(p.name)), [[vItemTip, { name: p.item, type: p.type }]]),
        p.rareCheap
          ? h('i', { class: 'fas fa-star w-warn', style: 'flex: none; font-size: calc(11px * var(--w-text-scale, 1));', title: 'Exceptionally rare and cheap: it may rise later, so think before flipping it' })
          : null,
        p.source === 'estimate'
          ? h('span', { class: 'w-num', style: WEIGHT_CHIP + 'color: var(--w-warn);', title: 'No measured weight, so this is an estimate. Change it in Settings.' }, 'EST')
          : null,
        p.source === 'yours'
          ? h('span', { class: 'w-num', style: WEIGHT_CHIP + 'color: var(--w-info);', title: 'Your own weight, from Settings.' }, 'YOURS')
          : null
      ])
    }
  }
})

const CLICK_GLYPH = MOUSE_GLYPHS.click
// The shortcut and the icon click: outlines on the open stash tab, or clears them.
const clickHint = computed(() => !poe2 && Host.isElectron && !wm.active.value && dockConfig().hoverOpens !== false)

function stashNote (text: string) {
  toast(text, { anchor: dockIconEl('scarab-flip'), dock: true, ms: 2500 })
}

let readingStash = false

async function toggleOutlines () {
  if (readingStash || justCleared()) return
  if (stashMarks.value.length) { clearStashMarks(); return }
  // Held here, as a league change during the read clears it.
  const prices = snapshot.value
  if (!prices) { stashNote('No prices yet, so nothing to outline'); return }
  const clearsBefore = stashClearCount()
  readingStash = true
  let read: StashRead
  try {
    read = await (hostRequest('stash-read', null) as Promise<StashRead>)
  } finally {
    readingStash = false
  }
  if (!read.found) {
    stashNote("Can't read this tab. Outlines work on Delirium, Delve, Essence and Blight tabs, mouse off them, in a game window 1080p or taller.")
    hostRequest('stash-watch-stop', null).catch(() => {})
    return
  }
  // The old Scarab tab still reads, but scarabs left the game in 3.30.
  const tabFamily = knownFamily(read.family)
  if (!tabFamily) {
    stashNote('Scarabs left the game in 3.30, so there is nothing to outline here')
    hostRequest('stash-watch-stop', null).catch(() => {})
    return
  }
  // The method the panel has picked for this family, and the same advice as the
  // panel: no untraded prices, and hold rare and cheap ones.
  const picked = props.config.methods?.[tabFamily.id]
  const tabMethod = tabFamily.methods.find(m => m.id === picked) ?? tabFamily.methods[0]
  const priced = priceFlip(tabFamily, tabMethod, prices.items, exchanges.value, options.value, lifeforcePerItem.value, props.config.weights)
  if (priced?.kind !== 'pool' && priced?.kind !== 'upgrade') {
    hostRequest('stash-watch-stop', null).catch(() => {})
    stashNote(priced?.kind === 'range'
      ? `No measured odds for ${tabFamily.noun}s, so nothing to outline`
      : priced?.kind === 'no-cost'
        ? `No ${tabMethod.lifeforce ?? ''} lifeforce price yet, so nothing to outline`
        : `No ${tabFamily.noun} prices yet, so nothing to outline`)
    return
  }
  const profits = new Map<string, number>()
  if (priced.kind === 'pool') {
    for (const r of priced.model.rows) {
      if (!r.rareCheap && (!props.config.hideUntraded || isTraded(r))) profits.set(r.name, r.profitEach)
    }
  } else {
    for (const r of priced.rows) {
      if (!props.config.hideUntraded || isTraded(r)) profits.set(r.from, r.profitEach)
    }
  }
  const marks = buildMarks(read.slots, profits, props.config.stashTotals === true ? tabMethod.inputs : 0)
  // A zone change or the like while reading: these would have no click watcher.
  if (!marks.length || clearsBefore !== stashClearCount()) {
    hostRequest('stash-watch-stop', null).catch(() => {})
    if (!marks.length) stashNote('Nothing here is worth flipping right now')
    return
  }
  stashMarks.value = marks
}

function runOutlines () {
  toggleOutlines().catch(() => { stashNote("Couldn't read the screen") })
}

const stashHotkey = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
  if (!poe2 && e.target === stashHotkeyTarget(props.config.wmId)) runOutlines()
})
onUnmounted(() => { stashHotkey.abort() })

function itemName (r: FlipRow | UpgradeRow) { return 'from' in r ? r.from : r.name }

// The item menu: price check, trade, wiki, copy, stash.
function rowMenu (e: MouseEvent, name: string) {
  openItemMenu(e, { name })
}

function capitalize (s: string) { return s[0].toUpperCase() + s.slice(1) }
const { fmt, divine } = usePriceText(snapshot)
// Yours (small-unit.ts), divines from one up.
function amount (chaos: number) { return formatPrice(chaos) }
// "0.3–4 c", "0.4–2 div": both ends in the top end's unit, written once after it.
function spanText (low: number, high: number) {
  const d = divineChaos.value
  const u = d && (inDivines(d) || worthADivine(Math.abs(high), d)) ? 'div' : 'chaos'
  return `${formatChaos(low, d, u).replace(/ \S+$/, '')}–${formatChaos(high, d, u)}`
}
function pct (p: number) {
  const v = p * 100
  return `${v < 1 ? Number(v.toFixed(2)) : Math.round(v)}%`
}

// The icon's right-click menu.
const dockMenu = computed<DockMenuAction[]>(() => [{
  label: best.value ? `Copy best supply: ${shortName(best.value.name)}` : 'Copy best supply',
  icon: 'far fa-copy',
  disabled: !best.value,
  action: () => {
    const name = best.value?.item
    const el = dockIconEl('scarab-flip')
    if (name) copyText(name).then(ok => { if (ok) toast(`Copied ${name}`, { anchor: el, dock: true, ms: 1800 }) }).catch(() => {})
  }
}])
</script>

<style module>
.verdict { display: flex; flex-direction: column; gap: 2px; padding: 8px var(--w-pad); background: var(--w-accent-soft); border-bottom: 1px solid var(--w-line); }
.verdict b { font-size: var(--w-fs-lg); font-weight: 600; }
.buyGrid { grid-template-columns: minmax(0, 1fr) 62px calc(96px * var(--w-text-scale, 1)) calc(64px * var(--w-text-scale, 1)); }
.recipe { display: flex; align-items: center; flex-wrap: wrap; gap: 6px; padding: 6px var(--w-pad); background: var(--w-accent-soft); border-bottom: 1px solid var(--w-line); }
.side { display: inline-flex; align-items: center; gap: 4px; white-space: nowrap; }
.stack { display: inline-flex; align-items: center; }
.art { width: 22px; height: 22px; object-fit: contain; flex: none; }
.stacked { margin-left: -12px; }
.die { color: var(--w-gold); font-size: var(--w-fs-lg); }
.arrow { color: var(--w-gold); }
.grow { flex: 1 1 0; }
.count { font-weight: 600; }
.noteLine { padding: 6px var(--w-pad); border-bottom: 1px solid var(--w-line); }
.oddsStrip { padding: 8px var(--w-pad) 6px; }
.source { min-width: 0; max-width: 60%; display: inline-flex; align-items: center; gap: 4px; }
.age { margin-left: auto; }
.rangeGrid { grid-template-columns: minmax(0, 1fr) 62px calc(72px * var(--w-text-scale, 1)) calc(96px * var(--w-text-scale, 1)); }
.tribeGrid { grid-template-columns: minmax(0, 1fr) 62px calc(96px * var(--w-text-scale, 1)) calc(64px * var(--w-text-scale, 1)); }
.tribeRow { cursor: pointer; }
.tribeRow:hover, .tribeRow:focus-visible { background: var(--w-panel-2); outline: none; }
.tribeIcon { width: 20px; height: 20px; object-fit: contain; flex: none; }
.bestTag { font-size: var(--w-fs-caps); letter-spacing: 0.06em; text-transform: var(--w-caps-case); font-family: var(--w-caps-face); }
.tattooGrid { grid-template-columns: minmax(0, 1fr) 62px 44px calc(64px * var(--w-text-scale, 1)); padding-left: calc(var(--w-pad) + 12px); }
.rareGrid { grid-template-columns: minmax(0, 1fr) 62px 76px calc(64px * var(--w-text-scale, 1)); }
.sourceGrid { grid-template-columns: minmax(0, 1fr) 76px 44px; }
.note { padding: 8px var(--w-pad); color: var(--w-dim); font-size: var(--w-fs-sm); white-space: normal; overflow-wrap: anywhere; }
.legend { display: flex; flex-wrap: wrap; gap: 4px 16px; padding: 0 var(--w-pad) 6px; color: var(--w-dim); font-size: var(--w-fs-sm); }
.key { display: inline-block; width: 10px; height: 7px; border-radius: var(--w-r-sm); margin-right: 4px; }
.bucket { display: grid; grid-template-columns: 58px minmax(0, 1fr) 40px 40px; gap: 8px; align-items: center; padding: 3px var(--w-pad); }
.track { display: flex; flex-direction: column; gap: 2px; min-width: 0; }
.fill { height: 7px; border-radius: var(--w-r-sm); min-width: 1px; }
.chance { background: var(--w-dim); }
.value { background: var(--w-accent); }
</style>
