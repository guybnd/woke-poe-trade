<template>
  <!-- Drags by its search bar (data-widget-drag) and keeps the spot, as other windows do. -->
  <Widget :config="config" move-handles="corners" :removable="false" :inline-edit="false" :readonly="true">
    <!-- An item's poe.ninja rows (Now, 24h, 7d, pin and watch), for a price
         row and for a PoE 2 item card alike. -->
    <DefinePriceRows v-slot="{ group }">
      <div :class="[$style.grid, $style.gridHead, { [$style.gridExtra]: extraRange }]"><span>Variant</span><span class="text-right">Now</span><span v-if="extraRange" class="text-right" :class="$style.ago" :title="extraTitle">{{ extraRange.label }} ago</span><span class="text-right" :class="$style.ago">24h ago</span><span class="text-right" :class="$style.ago">7d ago</span><span v-if="extraRange" class="text-right" :title="extraTitle">{{ extraRange.label }}</span><span class="text-right">24h</span><span class="text-right">7d</span><span /></div>
      <div v-for="v in group.variants" :key="key(v)" v-item-tip="v" :class="[$style.grid, $style.row, { [$style.rowPicked]: shownVariant != null && isVariantRow(v, shownVariant), [$style.gridExtra]: extraRange }]" data-search-price-row>
        <span class="w-trunc">{{ rowLabels(group).get(v) }}
          <!-- A sudden step up: the price check's doubt line, here as a mark. -->
          <i v-if="stepOf(v) != null" class="fas fa-exclamation-triangle w-warn" data-price-step :title="stepTitle(v)" /></span>
        <WPrice bulk :chaos="v.chaos" :divine="divine" :thin="isThin(v) && thinTitle(v)" class="text-right" />
        <WPrice v-if="extraRange" bulk :chaos="extraThen(v)" :divine="divine" class="text-right w-dim" :class="$style.ago" />
        <WPrice bulk :chaos="v.d1" :divine="divine" class="text-right w-dim" :class="$style.ago" />
        <WPrice bulk :chaos="v.d7" :divine="divine" class="text-right w-dim" :class="$style.ago" />
        <WDelta v-if="extraRange" :value="changeSince(v.chaos, extraThen(v))" class="text-right" />
        <WDelta :value="changeSince(v.chaos, v.d1)" class="text-right" />
        <WDelta :value="changeSince(v.chaos, v.d7)" class="text-right" />
        <span :class="$style.rowBtns">
          <button class="w-icon-btn" :class="{ 'w-icon-btn--on': pinnedIn(lists(), v) }" title="Pin to compare" aria-label="Pin to compare" @click="togglePin(v)"><i class="fas fa-thumbtack" /></button>
          <button v-if="tracker" class="w-icon-btn" :class="{ 'w-icon-btn--on': isWatched(v) }" :title="isWatched(v) ? 'Stop watching' : 'Watch price'" :aria-label="isWatched(v) ? 'Stop watching' : 'Watch price'" @click="toggleWatch(v)"><i :class="isWatched(v) ? 'fas fa-star' : 'far fa-star'" /></button>
        </span>
      </div>
    </DefinePriceRows>
    <!-- A currency's worth in the small unit (chaos, or exalts in PoE 2) and in divines. -->
    <DefineConv v-slot="{ group }">
      <template v-for="conv in [convOf(group)]" :key="group.name">
        <div v-if="conv" :class="$style.convBox" :style="{ '--conv-cols': convCols(conv) }" data-search-conv>
          <div :class="[$style.conv, $style.gridHead]"><span v-item-tip="{ name: group.name, type: group.type }">{{ group.name }}</span><span v-if="conv.rows[0].chaos != null" class="text-right">{{ exaltChaos ? 'Exalts' : 'Chaos' }}</span><span v-if="conv.rows[0].div != null" class="text-right">Divines</span></div>
          <div v-for="r in conv.rows" :key="r.amount" :class="[$style.conv, $style.row]">
            <span class="w-num">{{ convNumber(r.amount) }}</span>
            <WPriceText v-if="r.chaos != null" class="w-num text-right" :text="exaltChaos ? `${convNumber(r.chaos)} ex` : `${convNumber(r.chaos)}c`" />
            <WPriceText v-if="r.div != null" class="w-num text-right" :text="`${convNumber(r.div)} div`" />
          </div>
          <div v-if="conv.perDivine" class="w-dim" :class="$style.small">1 Divine Orb buys {{ convNumber(conv.perDivine) }}</div>
        </div>
      </template>
    </DefineConv>
    <!-- Full height from the moment it opens: only the list inside changes as you type. -->
    <WPanel v-if="open" width="66rem" height="72vh" max-height="72vh" :scroll="false" :min-width="576" :min-height="288">
      <div :class="$style.root" data-search-palette @click="keepTyping" @keydown="onHotkey" @keyup="onHotkeyUp" @pointerdown="forgetHeld" @input="forgetHeld">
        <div v-if="pins.length" :class="$style.pins">
          <button v-for="(p, i) in pins" :key="key(p)" v-item-tip="p" :class="[$style.pin, { [$style.pinTop]: i === 0 && pins.length > 1 }]"
            title="Remove from the comparison" @click="togglePin(p)">
            <span class="w-trunc" :class="rarityClass(p.type)">{{ p.name }}<span v-if="p.variant" class="w-dim ml-1">{{ p.variant }}</span></span>
            <WPrice bulk :chaos="p.chaos" :divine="divine" />
          </button>
          <button type="button" class="w-icon-btn" :class="$style.pinClear" title="Clear the comparison" aria-label="Clear the comparison" data-search-pins-clear @click="clearPins"><i class="fas fa-times" /></button>
        </div>
        <div :class="$style.find" data-widget-drag title="" @click="onFindClick">
          <i class="fas fa-search" />
          <input ref="input" v-model="query" :class="$style.input" spellcheck="false" aria-label="Search"
            :placeholder="placeholder" @keydown="onKey" @paste="onPaste" @input="noteTyped">
          <button class="w-icon-btn" :class="{ 'w-icon-btn--on': helpOpen }" title="What can I search for?" aria-label="What can I search for?" @click="toggleHelp"><i class="fas fa-question" /></button>
          <button class="w-icon-btn" :class="{ 'w-icon-btn--on': groupsOpen }" title="What search shows" aria-label="What search shows" data-search-groups-btn @click="toggleGroups"><i class="fas fa-cog" /></button>
          <!-- It filters the price list, which PoE 2 leaves to its item cards. -->
          <WCorruptedFilter v-if="!poe2()" v-model="corrupted" />
        </div>
        <div v-if="chips.length && !groupsOpen" :class="$style.chips" data-search-chips>
          <button v-for="c in chips" :key="c.id" type="button" :class="[$style.chip, { [$style.chipOn]: c.id === chip }]" :aria-pressed="c.id === chip"
            :title="c.id === 'all' ? 'Everything, each group folded as the cog says' : `Only ${c.label.toLowerCase()}, every group in full`" @click="pickChip(c.id)">
            {{ c.label }}<span :class="$style.chipN">{{ c.count }}</span>
          </button>
        </div>
        <div :class="$style.panes">
          <div v-if="groupsOpen" :class="$style.list" class="w-scroll" data-search-groups>
            <SearchGroups v-model="groupModes" @done="toggleGroups" />
          </div>
          <div v-else ref="listEl" :class="$style.list" class="w-scroll">
            <!-- Nothing but the web rows: say so, above the closest name if there is one. -->
            <div v-if="noMatch" :class="$style.noMatch" data-search-no-match>No item, tool or setting has all these words.</div>
            <template v-for="section in sections" :key="section.label">
              <div v-if="!section.more" :class="$style.head" data-no-item-tip="a group's heading, not an item in it" :data-search-group="section.label"><span :class="$style.headText"><span data-search-head>{{ section.label }}</span><span v-if="section.note" data-search-mod-note> · {{ section.note }}</span><template v-if="section.capped"> · first {{ PRICE_GROUP_LIMIT }}, keep typing</template></span>
                <!-- The group's size, folded rows included. -->
                <span v-if="section.total != null" :class="$style.headN" :title="`${section.total} in ${section.label}`" data-search-count>{{ section.total }}</span></div>
              <template v-for="e in section.entries" :key="e.id">
              <button v-if="e.kind === 'more'" tabindex="-1" :class="[section.more ? $style.fold : $style.more, { [$style.sel]: e === selected }]" :data-search-more="section.more ? 'off' : e.sub"
                :data-selected="e === selected || undefined" :title="e.about" @click="run(e)">
                <span :class="section.more ? $style.foldName : undefined">{{ e.name }}</span><span v-if="section.more" class="w-dim ml-1">{{ `${e.sub} · show` }}</span><i v-else class="fas fa-angle-down ml-1" aria-hidden="true" />
              </button>
              <span v-else :class="$style.line" class="w-line">
              <button v-item-tip="tipDrawnBeside(e) ? null : tipOf(e)" :data-no-item-tip="e.kind === 'setting' ? 'a setting named after a mechanic or item, not the item itself' : e.kind === 'lookup' && e.card.notItem ? e.card.notItem : tipDrawnBeside(e) ? 'its own tooltip is drawn beside the list' : undefined" tabindex="-1" :class="[$style.res, { [$style.sel]: e === selected, [$style.under]: e.under }]" :data-under="e.under || undefined"
                :data-selected="e === selected || undefined" @click="e.kind === 'again' ? runAgain(e) : selected = e" @dblclick="onDouble(e)">
                <WIcon v-if="e.kind === 'price'" :src="ninjaIcon(e.group.type, e.group.name) ?? ninjaArt(e.group.type, e.group.name)" size="md" />
                <WIcon v-else-if="e.kind === 'item'" :src="e.info.icon" size="md" />
                <WIcon v-else-if="e.kind === 'lookup' && isImageIcon(e.icon)" :src="e.icon" size="md" />
                <i v-else :class="e.icon" :style="{ width: 'var(--w-icon-md)', textAlign: 'center' }" />
                <span :class="$style.resName">
                  <!-- The price on the name's line, so the line under it has the row's width. -->
                  <span :class="$style.resTop">
                    <span class="w-trunc" :class="e.kind === 'price' ? rarityClass(e.group.type) : e.kind === 'item' && (e.mod || e.info.namespace === 'UNIQUE') ? 'w-rarity-unique' : undefined">{{ e.name }}</span>
                    <span v-if="e.kind === 'price'" :class="$style.range" data-price-range><template v-if="e.group.low !== e.group.high"><WPrice :bulk="e.group.high < 1" :chaos="e.group.low" :divine="divine" /> to </template><WPrice :bulk="e.group.high < 1" :chaos="e.group.high" :divine="divine" /></span>
                    <!-- Prices still loading: faint dots where the price lands. -->
                    <span v-else-if="pricePending(e)" :class="$style.pending" title="Prices loading" aria-label="Prices loading" data-price-pending>···</span>
                  </span>
                  <!-- A mod search's hit: the line it matched, the typed words lit. -->
                  <span v-if="e.mod" class="w-trunc" :class="[$style.small, $style.modSub, { [$style.modVest]: e.mod.kind === 'vestigial', [$style.modFoul]: e.mod.kind === 'foulborn' }]" :title="e.sub" data-search-mod-hit><span v-if="e.mod.kind === 'vestigial'" :class="$style.modTag">Vestigial</span><i v-if="e.mod.pool" class="fas fa-dice" :class="$style.modDie" title="Can roll this mod: a jewel that may have it, not one that always does" aria-label="Can roll" data-search-can-roll /><template v-for="(p, i) in e.mod.parts" :key="i"><mark v-if="p.lit" :class="$style.modLit">{{ p.text }}</mark><template v-else>{{ p.text }}</template></template></span>
                  <span v-else class="w-dim w-trunc" :class="$style.small">{{ pricePending(e) ? pendingSub(e) : e.sub }}</span>
                </span>
                <!-- A PoE 2 gem: the uncut gem that cuts it, as its tooltip's corner shows it. -->
                <TipSourceBadge v-if="e.kind === 'lookup' && rowSource(e)" :source="rowSource(e)!" inline />
                <WKbd v-if="e.kind === 'command' && e.keys" :keys="e.keys" />
              </button>
              <span v-if="e.line" class="w-line-acts" :class="$style.lineActs" data-search-line-acts>
                <button type="button" tabindex="-1" :class="$style.lineAct" :title="e.saved ? 'Stop saving: back to Recent' : 'Save: keep it here until you remove it'"
                  :aria-label="e.saved ? `Stop saving ${e.name}` : `Save ${e.name}`" :aria-pressed="!!e.saved" data-search-save @click.stop="lineActOk($event) && toggleSaved(e)"><i :class="e.saved ? 'fas fa-bookmark' : 'far fa-bookmark'" /></button>
                <button type="button" tabindex="-1" :class="$style.lineAct" title="Remove (Delete)" :aria-label="`Remove ${e.name}`" data-search-remove @click.stop="lineActOk($event) && removeLine(e)"><i class="fas fa-times" /></button>
              </span>
              </span>
              </template>
            </template>
            <div v-if="!entries.length" :class="$style.none">Type an item, a tool or a setting, or ? for ideas. Your searches show here next time.</div>
          </div>
          <div :class="$style.detail" class="w-scroll">
            <template v-if="selected?.kind === 'price'">
              <div v-item-tip="groupTip(selected.group)" :class="$style.title">
                <WIcon :src="ninjaIcon(selected.group.type, selected.group.name) ?? ninjaArt(selected.group.type, selected.group.name)" size="lg" />
                <span :class="rarityClass(selected.group.type)">{{ selected.group.name }}</span>
                <span class="w-dim" :class="$style.small">{{ kindLabel(selected.group.type, selected.group.name) }}</span>
              </div>
              <ReusePriceRows :group="selected.group" />
              <!-- Rolled uniques drop unidentified: poe.ninja's row stands for that; a click checks real listings. -->
              <div v-if="unidName" :class="[$style.grid, $style.row, { [$style.gridExtra]: extraRange }]" :title="unidTitle">
                <span class="w-trunc">Unidentified on trade<span v-if="unidQuote?.at" class="w-dim"> · {{ agoPhrase(unidQuote.at) }}</span></span>
                <WPrice v-if="unidQuote" bulk :chaos="unidQuote.chaos" :divine="divine" class="text-right" />
                <span v-else-if="unidPending" class="text-right w-faint">…</span>
                <span v-else class="text-right"><button class="w-icon-btn" title="Search trade for unidentified copies" aria-label="Search trade for unidentified copies" @click="lookUpUnid"><i class="fas fa-search" /></button></span>
              </div>
              <UniqueDetails v-if="details" v-model:variant="pickedVariant" v-model:foul="pickedFoul" v-bind="details" :divine="divine" :lit="selected.mod?.line" />
              <BaseUniques v-if="baseUniques" v-bind="baseUniques" :divine="divine" @pick="pickUnique" />
              <BeastRecipes v-if="beastBox" v-bind="beastBox" :price="beastPrice" :divine="divine" @recipe="openRecipe" @beast="openBeast" @trade="tradeBeast" />
              <CardDrops v-if="cardDropName" :name="cardDropName" />
              <ReuseConv :group="selected.group" />
              <ItemActions :name="selected.name" :lookups="!!infoFor(selected)" :can-price="canPriceCheck(selected)" :market="!!tracker" :craft="craftKind" :craft-key="craftKeyNow"
                @craft="craftSelected(cursorPoint($event))"
                @trade="openTrade(selected)" @price="priceCheck(selected, cursorPoint($event))" @wiki="openLookup(selected, 'wiki')" @poedb="openLookup(selected, 'poedb')"
                @stash="findInStash(selected.name)" @copy="copyName(selected.name)" @market="openInMarket(selected.group.name)" />
            </template>
            <template v-else-if="selected?.kind === 'item'">
              <div v-item-tip="{ name: selected.info.refName }" :class="$style.title"><WIcon :src="selected.info.icon" size="lg" /><span>{{ selected.name }}</span></div>
              <p class="w-dim">{{ noPriceNote(selected) }}</p>
              <BaseUniques v-if="baseUniques" v-bind="baseUniques" :divine="divine" :no-price="snapshot ? undefined : noPricesText" @pick="pickUnique" />
              <UniqueDetails v-if="details" v-model:variant="pickedVariant" v-model:foul="pickedFoul" v-bind="details" :divine="divine" :lit="selected.mod?.line" />
              <BeastRecipes v-if="beastBox" v-bind="beastBox" :price="beastPrice" :divine="divine" @recipe="openRecipe" @beast="openBeast" @trade="tradeBeast" />
              <CardDrops v-if="cardDropName" :name="cardDropName" />
              <ItemActions :name="selected.name" lookups :can-price="canPriceCheck(selected)" :market="false" :craft="craftKind" :craft-key="craftKeyNow"
                @craft="craftSelected(cursorPoint($event))"
                @trade="openTrade(selected)" @price="priceCheck(selected, cursorPoint($event))" @wiki="openLookup(selected, 'wiki')" @poedb="openLookup(selected, 'poedb')"
                @stash="findInStash(selected.name)" @copy="copyName(selected.name)" />
            </template>
            <!-- woke: a PoE 2 item card shows its poe.ninja rows as PoE 1's price rows do (cardGroup). -->
            <LookupDetail v-else-if="selected?.kind === 'lookup'" :card="selected.card" :divine="divine" :craft="craftKind" :craft-key="craftKeyNow" @act="act" @done="focusInput()" @craft="craftSelected(cursorPoint($event))">
              <template v-if="cardGroup">
                <ReusePriceRows :group="cardGroup" />
                <ReuseConv :group="cardGroup" />
              </template>
            </LookupDetail>
            <template v-else-if="selected">
              <div v-item-tip="tipOf(selected)" :class="$style.title"><i :class="selected.icon" /><span>{{ selected.name }}</span></div>
              <p class="w-dim">{{ selected.about }}</p>
              <div :class="$style.acts"><WButton size="sm" @click="run(selected!)">{{ selected.verb }}</WButton></div>
            </template>
          </div>
        </div>
        <div :class="$style.foot" :data-poe2-answers="itemsListed() || undefined">
          <span><WKbd keys="Up" /> <WKbd keys="Down" /> move</span>
          <span><WKbd keys="Enter" /> {{ enterHint }}</span>
          <span v-if="(itemEntry() && canPriceCheck(itemEntry()!)) || cardItem()"><WKbd keys="Alt + Enter" /> trade site</span>
          <span v-if="itemEntry() || cardItem()"><WKbd keys="Ctrl + F" /> find in stash</span>
          <span v-if="!poe2() || pinTarget()"><WKbd keys="Ctrl + P" /> pin to compare</span>
          <span v-if="selected?.line && !queryOk"><WKbd keys="Delete" /> remove</span>
          <span v-if="chips.length > 1 && !groupsOpen" data-search-chip-keys><WKbd keys="Ctrl + Left + Right" /> kind</span>
          <span><WKbd keys="Esc" /> back to game</span>
          <span v-if="typedHint.show.value && config.hotkey" :class="$style.peek" data-hint="search-from-game">Next time: <WKbd :keys="config.hotkey" /> from the game<button type="button" :class="$style.peekX" title="Don't show this again" aria-label="Close tip" @click="typedHint.retire()">×</button></span>
          <!-- The prices' state as a dot: loading, fresh, or old. -->
          <span :class="[$style.status, { [$style.statusOld]: priceState === 'stale' || priceState === 'stand-ins' }]" :title="statusTitle" :data-price-state="priceState">
            <span :class="[$style.dot, $style[`dot-${priceState}`]]" aria-hidden="true" />{{ dataNote }}</span>
        </div>
      </div>
    </WPanel>
  </Widget>
</template>

<script lang="ts">
import { widgetSearchSpec } from '../widget-specs'

export default { widget: widgetSearchSpec }
</script>

<script setup lang="ts">
import { computed, inject, nextTick, onBeforeUnmount, onMounted, shallowRef, watch } from 'vue'
import { createReusableTemplate } from '@/util/vue'
import { useI18n } from '@/web/i18n'
import type { WidgetManager } from '@/web/overlay/interfaces'
import Widget from '@/web/overlay/Widget.vue'
import { Host } from '@/web/background/IPC'
import { saveConfig } from '@/web/Config'
import { isPoe2Data } from '@/assets/data'
import { WPanel, WButton, WPrice, WPriceText, WDelta, WIcon, WKbd, ninjaIcon, vItemTip, agoPhrase } from '../ui'
import { settleRows } from '../ui/motion'
import { formatPrice } from '../ui/format'
import { exaltChaos } from '../ui/small-unit'
import { ninjaArt } from '../market/ninja-icons'
import WCorruptedFilter from '../ui/WCorruptedFilter.vue'
import { onSharedDataChange } from '../app/live-data'
import { convNumber, currencyConversions } from './conversions'
import type { Conversions } from './conversions'
import { pressedKeys, sortKeys, isHotkeyTail, isModifierCode } from '../loot-filter/hotkey-match'
import { whenIdle } from '../shared/perf'
import { pastedItemText } from './pasted-item'
import { holdPricesForSearch } from '../market/price-index'
import { MARKET_TRACKER_TYPE, marketSearchRequest, marketState } from '../market/widget'
import type { MarketTrackerWidget } from '../market/widget'
import { isThin, itemKey, thinTitle } from '../market/types'
import type { PriceItem } from '../market/types'
import { savedStep } from '../price-insight/ninja-trust'
import { heldText } from '../shared/price-trust'
import type { HeldPrice } from '../shared/price-trust'
import { showMeNatively, windowIsNative } from '../shared/native'
import { savedOpenRequest } from '../shared/saved-open'
import { useHint } from '../shared/hints'
import { cursorPoint } from '../ui/tooltip/item-price-check'
import { hasBadge } from '../ui/tooltip/tip-content'
import TipSourceBadge from '../ui/tooltip/TipSourceBadge.vue'
import CardDrops from '../card-drops/CardDrops.vue'
import ItemActions from './ItemActions.vue'
import LookupDetail from './LookupDetail.vue'
import BaseUniques from './BaseUniques.vue'
import BeastRecipes from './BeastRecipes.vue'
import UniqueDetails from './UniqueDetails.vue'
import SearchGroups from './SearchGroups.vue'
import { CHIPS, CLOSEST_GROUP, GROUP_CAP, WEB_GROUP, chipOf, groupMode, shapeSections } from './groups'
import type { ChipId, GroupMode } from './groups'
import { PRICE_GROUP_LIMIT, changeSince, groupTip, rarityClass } from './search'
import type { PriceGroup } from './search'
import { cardSections, infoFor, kindLabel, rowLabels, tipOf } from './entries'
import type { ActionEntry, Entry, Found, ItemEntry, LookupEntry, PriceEntry } from './entries'
import { gameItems } from './game-items'
import { PRICES_LOADING } from './game-snapshot'
import { useSearchPrices } from './prices'
import { commandsOf } from './provider'
import { examplesNow, gameProviders, openProviders, placeholderNow } from './game-providers'
import { searchSections, useSearchCards } from './results'
import { loadModIndex } from './mod-search'
import { closestItem, itemRows } from './rows/items'
import { toolRows } from './rows/tools'
import { commandRows } from './rows/commands'
import { settingRows } from './rows/settings'
import { searchLines } from './rows/lines'
import { isVariantRow, useSearchDetail } from './detail'
import { checkItemText, copyName, findInStash, keyboardPoint, openUrl, useItemActions } from './item-actions'
import { toolOn } from './tool-on'
import { isImageIcon } from './lookups/types'
import { HELP_QUERY, exampleCards } from './lookups/examples'
import { recipeTitle } from './lookups/bestiary'
import type { BeastRecipe } from './lookups/bestiary'
import { bestiaryData } from './lookups/bestiary-load'
import { SEARCH_TARGET, EARLY_PRESS_MS, dropLine, earlySearchPress, isPinned as pinnedIn, saveLine, searchRequest, togglePin as togglePinLine, unsaveLine } from './widget'
import type { SearchWidget } from './widget'

const props = defineProps<{ config: SearchWidget }>()
// The price rows and a currency's conversions, each written once in the template.
const [DefinePriceRows, ReusePriceRows] = createReusableTemplate<{ group: PriceGroup }>()
const [DefineConv, ReuseConv] = createReusableTemplate<{ group: PriceGroup }>()
const wm = inject<WidgetManager>('wm')!
const { t } = useI18n()
const poe2 = isPoe2Data

const query = shallowRef('')
const input = shallowRef<HTMLInputElement | null>(null)
const listEl = shallowRef<HTMLElement | null>(null)
const open = computed(() => props.config.wmWants === 'show')
const queryOk = computed(() => query.value.trim().length >= 2)
const key = itemKey

// What it finds: the prices, the game's cards (game-providers.ts) and its own
// rows (rows/). Each kind of result is a module; this lists them.
const prices = useSearchPrices()
const { snapshot, divine, corrupted, none: noPricesText, state: priceState, note: dataNote, title: statusTitle } = prices
const cards = useSearchCards(wm, prices, gameProviders, () => query.value)
const beastPrice = cards.price
const lines = searchLines(() => props.config, prices, cards.cards, (q) => { query.value = ownText = q; focusInput() })
const { read: lists, write: listsToWrite, remember } = lines
const itemsListed = () => gameProviders().some(p => p.lists === 'items')
const rows = [
  itemRows(prices, itemsListed),
  toolRows(wm, t),
  commandRows(wm, () => commandsOf(gameProviders()), close, hide),
  settingRows(wm)
]

// A step of 5x or more over a day or a week ago: maybe a few fake listings.
// A price other windows hold (market/parse.ts held) gets the mark too.
type Stepped = { chaos: number, d1?: number, d7?: number, held?: HeldPrice }
// "12.5c", in PoE 2 "380 ex", in your unit (small-unit.ts).
function stepPrice (c: number): string {
  return formatPrice(c)
}
const stepOf = (v: Stepped) => v.held ? (v.held.chaos ?? 0) : savedStep(v.chaos, v.d1, v.d7)
function stepTitle (v: Stepped) {
  if (v.held) return heldText(v.held, stepPrice) + ' Check live offers before you trust it.'
  const usual = stepOf(v)
  return usual == null ? '' : `Was ${stepPrice(usual)} a day or a week ago. A sudden step like this is often a few fake listings: check live offers before you trust it.`
}

// Pins follow the latest prices, and go if the item isn't in them (a new league).
const priceByKey = computed(() => new Map(prices.items.value.map(i => [itemKey(i), i])))
// Saved with the window (config.pins), so they're there after a restart.
const pins = computed(() => (lists().pins ?? [])
  .map(p => priceByKey.value.get(itemKey(p)))
  .filter((p): p is PriceItem => !!p)
  .sort((a, b) => b.chaos - a.chaos))

// The selected card that draws its item's tooltip beside the list (a PoE 2
// gem): its row opens no second copy on hover.
function tipDrawnBeside (entry: Entry): boolean {
  return entry === selected.value && entry.kind === 'lookup' && entry.card.sections.some(s => s.tip)
}
// A PoE 2 gem card's uncut gem, from its tooltip, for the row's badge.
function rowSource (entry: LookupEntry) {
  const source = entry.card.sections.find(s => s.tip)?.tip?.source
  return hasBadge(source) ? source : null
}

// Uniques by their mods (mod-search.ts), from 2 letters: short names ("es",
// "iir") search mods too.
const wantsMods = () => open.value && queryOk.value
watch([query, open], () => { if (wantsMods()) loadModIndex() })
onBeforeUnmount(onSharedDataChange(() => { if (wantsMods()) loadModIndex() }))

// A unique picked in a base's pane: its own row if the list has one, and it
// stays picked while the list refreshes, until the query changes.
let pickedId: string | null = null
function pickUnique (entry: { id: string }) {
  const own = entries.value.find(e => e.id === entry.id)
  if (own) selected.value = own
  else if ((entry as Entry).kind === 'price') {
    pickedId = entry.id
    selected.value = entry as PriceEntry
  }
  focusInput()
}
watch(query, () => { pickedId = null })

// ---- "?": things to try ----
const helpOpen = computed(() => query.value.trim() === HELP_QUERY)
function toggleHelp () {
  query.value = helpOpen.value ? '' : HELP_QUERY
  focusInput()
}

// ---- results ----
const rawSections = computed<Found[]>(() => {
  if (!open.value) return []
  const examples = () => cardSections(exampleCards(cards.answer, cards.tools.value, examplesNow()), null)
  if (helpOpen.value) return examples()
  // Nothing typed yet: your recent lookups, then things to try.
  if (!queryOk.value) return [...lines.sections(), ...examples()]
  const q = query.value
  const found = searchSections(q, rows, cards.cards(q))
  // Nothing but the web rows: the name a letter or two away, picked, so
  // Enter opens what you meant (Ctrl+Space polish 19 Dec).
  if (found.every(s => s.label === WEB_GROUP)) {
    const near = closestItem(prices, q, cards.cards)
    if (near) return [{ label: CLOSEST_GROUP, entries: [near.entry ?? lines.againEntry(near.name)] }, ...found]
  }
  return found
})
// The list has only the web rows (and the closest name): the box says so.
const noMatch = computed(() => queryOk.value && !helpOpen.value && rawSections.value.length > 0 && rawSections.value.every(s => s.label === WEB_GROUP || s.label === CLOSEST_GROUP))
// What each group shows (groups.ts): its best rows, then a "+N more" row; a
// folded group is that one row. Groups you open stay open until the query changes.
const expanded = shallowRef<ReadonlySet<string>>(new Set())
watch(query, () => {
  expanded.value = new Set()
  groupsOpen.value = false
})
function expand (labels: string | string[], first: Entry | null) {
  if (first) wantEntry = e => e.id === first.id
  expanded.value = new Set([...expanded.value, ...(Array.isArray(labels) ? labels : [labels])])
  focusInput()
}
const groupsOpen = shallowRef(false)
const groupModes = computed({
  get: () => props.config.groups ?? {},
  set: (v: Record<string, GroupMode>) => { props.config.groups = Object.keys(v).length ? v : undefined }
})
function toggleGroups () {
  groupsOpen.value = !groupsOpen.value
  focusInput()
}
// The chip row (C): All, or one kind of result with every group under it in
// full. Ctrl + Left / Right steps through the chips.
const chip = shallowRef<ChipId>('all')
const chips = computed(() => {
  if (!queryOk.value || helpOpen.value) return []
  const counts = new Map<ChipId, number>()
  // All counts what All lists: groups switched off aren't in it.
  let all = 0
  for (const s of rawSections.value) {
    const c = chipOf(s.label)
    counts.set(c, (counts.get(c) ?? 0) + s.entries.length)
    if (groupMode(s.label, props.config.groups) !== 'off') all += s.entries.length
  }
  return CHIPS.filter(c => c.id === 'all' || counts.get(c.id))
    .map(c => ({ ...c, count: c.id === 'all' ? all : counts.get(c.id) ?? 0 }))
})
// A chip with nothing for the new query goes back to All, so the list is never
// empty while other results wait behind it.
watch(chips, (list) => {
  if (chip.value !== 'all' && list.length && !list.some(c => c.id === chip.value)) chip.value = 'all'
})
function stepChip (dir: 1 | -1) {
  const list = chips.value
  if (list.length < 2) return
  const at = Math.max(0, list.findIndex(c => c.id === chip.value))
  chip.value = list[(at + dir + list.length) % list.length].id
}
function pickChip (id: ChipId) {
  chip.value = id
  focusInput()
}
type Shown = Found & { more?: boolean, total?: number }
const sections = computed<Shown[]>(() => {
  const raw = rawSections.value
  // The empty box and "?" are short lists of their own.
  if (!queryOk.value || helpOpen.value) return raw
  // Each heading counts its group, folded rows too; a one-row guess needs no count.
  const counted = (label: string, n: number) => label === CLOSEST_GROUP ? undefined : n
  if (chip.value !== 'all') return raw.filter(s => chipOf(s.label) === chip.value).map(s => ({ ...s, total: counted(s.label, s.entries.length) }))
  const shaped = shapeSections(query.value, raw, props.config.groups, expanded.value)
  const out: Shown[] = shaped.sections.map(s => {
    if (!s.hidden) return { ...s, total: counted(s.label, s.entries.length) }
    const more: ActionEntry = {
      kind: 'more',
      id: `more:${s.label}`,
      name: `${s.hidden} more`,
      sub: s.label,
      icon: 'fas fa-angle-down',
      about: `${s.hidden} more under ${s.label}. The cog in the search bar sets which groups show in full, fold to the top ${GROUP_CAP}, or stay off.`,
      verb: 'Show them',
      action: () => { expand(s.label, s.firstHidden) }
    }
    return { label: s.label, entries: [...s.entries, more], capped: s.capped, note: s.note, total: counted(s.label, s.entries.length + s.hidden) }
  })
  if (shaped.off.length) {
    const names = shaped.off.map(o => o.label)
    out.push({
      label: 'Off',
      more: true,
      entries: [{
        kind: 'more',
        id: 'more:off',
        name: `${names.length} group${names.length > 1 ? 's' : ''} off`,
        sub: names.join(', '),
        icon: 'fas fa-eye-slash',
        about: `Switched off in the cog: ${names.join(', ')}. ${shaped.off.reduce((n, o) => n + o.count, 0)} results there.`,
        verb: 'Show them',
        action: () => {
          const first = raw.find(r => r.label === names[0])?.entries[0] ?? null
          expand(names, first)
        }
      }]
    })
  }
  return out
})

// Rows that weren't there a moment ago fade up into place as you type. Rows Vue keeps
// stay still; a list just opened shows at once.
const shownRows = new WeakSet<Element>()
let settledList: HTMLElement | null = null
watch(listEl, (list) => {
  settledList = list
  if (list) for (const r of list.children) shownRows.add(r)
}, { flush: 'post' })
watch(sections, () => {
  nextTick(() => {
    const list = listEl.value
    if (!list) return
    if (list !== settledList) { settledList = list; for (const r of list.children) shownRows.add(r); return }
    settleRows(list.children, shownRows, { ms: 110, cap: 24, rise: 3 })
  })
})
const entries = computed(() => sections.value.flatMap(s => s.entries))

const selected = shallowRef<Entry | null>(null)
// The foot's Enter hint: what Enter does on the picked row.
const enterHint = computed(() => {
  const entry = itemEntry()
  const card = selected.value?.kind === 'lookup' && selected.value.card.item ? selected.value.card : null
  if (card) return card.actions[0] && 'checkItem' in card.actions[0] ? 'price check' : 'trade site'
  if (!entry) return 'open'
  return canPriceCheck(entry) ? 'price check' : 'trade site'
})

// ---- the picked row's pane ----
const tracker = computed(() => toolOn<MarketTrackerWidget>(MARKET_TRACKER_TYPE))
const {
  cardDropName, unidName, unidQuote, unidPending, unidTitle, lookUpUnid, cardGroup, baseUniques,
  pickedVariant, pickedFoul, unique, shownVariant, details, beastBox, extraRange, extraTitle, extraThen
} = useSearchDetail(selected, prices, tracker)
const { canPriceCheck, noPriceNote, openLookup, priceCheck, openTrade, tradeBeast, craftKind, craftKeyNow, craftSelected, act } = useItemActions({
  wm,
  prices,
  selected,
  foulPicked: name => pickedFoul.value != null && unique.value === name,
  remember,
  search: (q, keep) => {
    // A card's number box: that card stays picked, whichever it is.
    const id = selected.value?.id
    if (!keep) showAnswer = true
    else if (q !== query.value) wantEntry = e => e.id === id
    query.value = q
    if (!keep) focusInput()
  },
  hide
})
// A currency's round amounts in chaos and divines, under its prices.
function convOf (group: PriceGroup): Conversions | null {
  if (group.type !== 'Currency') return null
  const each = group.variants[0]?.chaos
  return each == null ? null : currencyConversions(group.name, each, divine.value, exaltChaos.value)
}
const convCols = (c: Conversions) => (c.rows[0].chaos != null ? 1 : 0) + (c.rows[0].div != null ? 1 : 0)

// Each new query picks the top result, so Enter does what the first row says.
// After picking an example, its answer card is what it was picked for.
let showAnswer = false
// A jump from a beast's recipes picks this entry once the list has it.
let wantEntry: ((e: Entry) => boolean) | null = null
// The query the list was last built for, and the row picked only for being on top.
let listQuery = ''
let autoTop: Entry | null = null
watch(entries, (list) => {
  const id = selected.value?.id
  const want = wantEntry
  const wanted = want ? list.find(want) ?? reveal(want) : undefined
  wantEntry = null
  const isAnswer = (e: Entry) => e.kind === 'lookup' && !['Search the web', 'Things to try'].includes(e.card.group)
  const answer = showAnswer ? list.find(isAnswer) ?? reveal(isAnswer) : undefined
  showAnswer = false
  const picked = id != null && id === pickedId ? selected.value : null
  // Each keystroke picks the top result. A refresh with the same query
  // (prices landing, a ticking countdown) keeps a row you moved to, but not
  // one that was only on top: "50d/c" typed before prices load still ends
  // on its answer once they do.
  const typed = query.value !== listQuery
  listQuery = query.value
  const chosen = selected.value != null && selected.value !== autoTop
  const keep = typed || !chosen ? undefined : list.find(e => e.id === id)
  selected.value = wanted ?? answer ?? keep ?? picked ?? list[0] ?? null
  autoTop = !wanted && !answer && !keep && !picked ? selected.value : null
})

// A row a jump asks for in a folded or capped group: open that group. The
// list is built again with it; this pick is kept by its id.
function reveal (want: (e: Entry) => boolean): Entry | undefined {
  for (const s of rawSections.value) {
    const e = s.entries.find(want)
    if (e) {
      if (!expanded.value.has(s.label)) expanded.value = new Set([...expanded.value, s.label])
      if (chip.value !== 'all' && chipOf(s.label) !== chip.value) chip.value = 'all'
      return e
    }
  }
  return undefined
}

function move (dir: 1 | -1) {
  const list = entries.value
  if (!list.length) return
  const at = selected.value ? list.indexOf(selected.value) : -1
  // From a pick outside the list: its first or last row.
  selected.value = at < 0 ? list[dir > 0 ? 0 : list.length - 1] : list[(at + dir + list.length) % list.length]
  nextTick(() => listEl.value?.querySelector('[data-selected]')?.scrollIntoView({ block: 'nearest' }))
}

function onKey (e: KeyboardEvent) {
  // The cog's list covers the results: Enter or Esc closes it, and the hidden
  // list takes no keys meanwhile.
  if (groupsOpen.value) {
    if (e.key === 'Enter' || e.key === 'Escape') {
      e.preventDefault()
      e.stopPropagation()
      toggleGroups()
    } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') e.preventDefault()
    return
  }
  if ((e.key === 'ArrowLeft' || e.key === 'ArrowRight') && e.ctrlKey && !e.shiftKey && !e.altKey && chips.value.length > 1) {
    e.preventDefault()
    stepChip(e.key === 'ArrowRight' ? 1 : -1)
  } else if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
    e.preventDefault()
    e.stopPropagation()
    move(e.key === 'ArrowDown' ? 1 : -1)
  } else if (e.key === 'Enter' && e.altKey && cardItem()) {
    // woke: an item card (PoE 2) takes an item row's keys.
    e.preventDefault()
    if (!e.repeat) openUrl(cardItem()!.trade)
  } else if (e.key === 'Enter' && e.altKey && itemEntry()) {
    // Alt+Enter: the trade site, when Enter price checks here.
    e.preventDefault()
    if (!e.repeat) openTrade(itemEntry()!)
  } else if (craftKeyNow.value && pressedKeys(e) === sortKeys(craftKeyNow.value)) {
    // The Craft key (Alt + C): Craft on the picked item, as in game.
    e.preventDefault()
    if (!e.repeat) craftSelected(keyboardPoint())
  } else if (e.key === 'Enter' && e.ctrlKey && itemEntry()) {
    // Ctrl+Enter, the old price check key: still a price check.
    e.preventDefault()
    if (e.repeat) return
    const entry = itemEntry()!
    if (canPriceCheck(entry)) priceCheck(entry, keyboardPoint())
  } else if (e.key === 'Enter') {
    e.preventDefault()
    // Held down: one trade tab, not one per repeat.
    if (selected.value && !e.repeat) run(selected.value)
  } else if (e.code === 'KeyF' && e.ctrlKey && !e.shiftKey && !e.altKey && (itemEntry() || cardItem())) {
    e.preventDefault()
    if (!e.repeat) findInStash((itemEntry() ?? cardItem())!.name)
  } else if (e.code === 'KeyC' && e.ctrlKey && e.shiftKey && !e.altKey && (itemEntry() || cardItem())) {
    e.preventDefault()
    if (!e.repeat) copyName((itemEntry() ?? cardItem())!.name)
  } else if (e.key === 'Delete' && !queryOk.value && selected.value?.line) {
    // An empty box: Delete takes the picked Saved or Recent line away, one
    // per press (held down, it would clear them all).
    e.preventDefault()
    if (!e.repeat) removeLine(selected.value)
  } else if (e.key === 'Escape') {
    // Main takes Esc first in the app; this is for the browser.
    e.stopPropagation()
    close()
  } else if (e.key.toLowerCase() === 'p' && e.ctrlKey) {
    e.preventDefault()
    const pin = pinTarget()
    if (pin) togglePin(pin)
  }
}

// The selected row when it's an item, for the item actions' shortcuts.
function itemEntry (): PriceEntry | ItemEntry | null {
  const e = selected.value
  return e?.kind === 'price' || e?.kind === 'item' ? e : null
}
// woke: a lookup card that is an item (PoE 2's item cards, lookups/types.ts CardItem).
function cardItem () {
  const e = selected.value
  return e?.kind === 'lookup' ? e.card.item ?? null : null
}
// What Ctrl+P pins: a price row's first row, or a PoE 2 item card's.
function pinTarget (): PriceItem | null {
  const e = selected.value
  if (e?.kind === 'price') return e.group.variants[0] ?? null
  return cardGroup.value?.variants[0] ?? null
}

function run (entry: Entry) {
  remember(entry)
  // An item: the detail pane's main button. Price check here when it can be
  // priced (Enter is the click that spends the search), else the trade site.
  if (entry.kind === 'price' || entry.kind === 'item') {
    if (canPriceCheck(entry)) priceCheck(entry, keyboardPoint())
    else openTrade(entry)
  } else if (entry.kind === 'lookup') {
    if (entry.card.actions[0]) act(entry.card.actions[0])
  } else {
    entry.action()
  }
}

// ---- Blood Altar ----
function jumpTo (q: string, want: (e: Entry) => boolean) {
  // The same query doesn't rebuild the list: pick from it now.
  if (query.value === q) {
    const own = entries.value.find(want)
    if (own) selected.value = own
    else {
      // In a folded group or behind a chip: open it, and pick it once the list is rebuilt.
      const hidden = reveal(want)
      if (hidden) { wantEntry = want; selected.value = hidden }
    }
  } else {
    wantEntry = want
    query.value = q
  }
  focusInput()
}
function openRecipe (rec: BeastRecipe) {
  const id = `l:beast:${bestiaryData.value?.recipes.indexOf(rec) ?? -1}`
  jumpTo(recipeTitle(rec), e => e.id === id)
}
function openBeast (name: string) {
  jumpTo(name, e => e.kind === 'price' && e.group.type === 'Beast' && e.group.name === name)
}

// ---- Saved and Recent ----
// The row under the pointer after one of these buttons acts is another line,
// its buttons already showing: a double-click's second click mustn't act on it.
function lineActOk (ev: MouseEvent) { return ev.detail < 2 }
function toggleSaved (e: Entry) {
  if (!e.line) return
  if (e.saved) unsaveLine(listsToWrite(), e.line)
  else saveLine(listsToWrite(), e.line)
  focusInput()
}
// Removes the row and picks the one that takes its place.
function removeLine (e: Entry) {
  if (!e.line) return
  const list = entries.value
  const at = list.indexOf(e)
  const next = at >= 0 ? (list[at + 1] ?? list[at - 1] ?? null) : null
  dropLine(listsToWrite(), e.line)
  if (selected.value === e && next) wantEntry = x => x.id === next.id
  focusInput()
}
// What you typed yourself: not a jump, an example or a What's new sample.
let ownText = ''
function noteTyped (e: Event) { ownText = (e.target as HTMLInputElement).value }
// A past search runs on one click; the second click of a double-click lands
// on whatever row replaced it, and mustn't run that.
let againAt = 0
function runAgain (e: Entry) {
  againAt = Date.now()
  run(e)
}
function onDouble (e: Entry) {
  if (Date.now() - againAt < 600) return
  run(e)
}

// ---- pins ----
function togglePin (item: PriceItem) {
  togglePinLine(listsToWrite(), item)
  saveConfig()
}
function clearPins () {
  listsToWrite().pins = undefined
  saveConfig()
}

// ---- Market ----
function isWatched (item: PriceItem) {
  const t = tracker.value
  return (t && marketState(t).watchlist)?.some(w => itemKey(w) === key(item)) ?? false
}
function toggleWatch (item: PriceItem) {
  const t = tracker.value
  if (!t) return
  // This game's watchlist (PoE 2 keeps its own).
  const w = marketState(t, true)
  if (!w.watchlist) w.watchlist = []
  if (isWatched(item)) w.watchlist = w.watchlist.filter(x => itemKey(x) !== key(item))
  else w.watchlist.push({ type: item.type, name: item.name, variant: item.variant })
}
function openInMarket (name: string) {
  const w = tracker.value
  if (!w) return
  // The native app draws Market itself: the word goes with it.
  if (windowIsNative(w.wmType) && showMeNatively(w.wmType, undefined, `search:${name}`, w.wmId)) return
  marketSearchRequest.value = name
  wm.show(w.wmId)
}

function onPaste (e: ClipboardEvent) {
  const text = pastedItemText(e.clipboardData?.getData('text/plain') ?? '')
  if (text == null) return
  e.preventDefault()
  checkItemText(text)
}

// ---- opening and closing ----
// Opened by typing in the overlay: keep typing after the letter, don't select it.
const openedByTyping = shallowRef(false)
// Letters typed while the box is still taking focus go into it.
function catchTyping (e: KeyboardEvent) {
  if (!open.value || !openedByTyping.value || (input.value && document.activeElement === input.value)) return
  if (e.defaultPrevented || e.repeat || e.isComposing || e.ctrlKey || e.altKey || e.metaKey || e.key.length !== 1) return
  // Only keys that went nowhere: a focused button or chip keeps its Space.
  const t = e.target
  if (t instanceof Element && t !== document.body && t !== document.documentElement) return
  e.preventDefault()
  query.value += e.key
  ownText = query.value
  focusInput()
}
window.addEventListener('keydown', catchTyping)
onBeforeUnmount(() => window.removeEventListener('keydown', catchTyping))
// The foot's "Next time: Ctrl + Space from the game", for a palette found by
// typing. It doesn't run out: it shows each time until ×.
const typedHint = useHint('search-from-game', { slot: false, shows: Infinity, when: () => openedByTyping.value && !!props.config.hotkey })
// A click on the search bar around the box focuses it; one in the box itself is
// left alone, so clicking mid-word or selecting text keeps the cursor there.
function onFindClick (e: MouseEvent) {
  if (e.target !== input.value) focusInput()
}

function focusInput (select = false) {
  nextTick(() => {
    const el = input.value
    el?.focus()
    if (el && openedByTyping.value) el.setSelectionRange(el.value.length, el.value.length)
    else if (select) el?.select()
  })
}
// Clicking a button mustn't take the keyboard away from the box.
function keepTyping (e: MouseEvent) {
  if ((e.target as Element).closest('button')) focusInput()
}
// Global hotkeys are off while the overlay has the keyboard, so the key that
// opened this has to be caught here to close it again.
// Opened by the hotkey, its modifier may still be held: see isHotkeyTail.
let heldFromOpen = false
// The bare key went down: a tap closes on release, but a second keydown first
// is the opening press still held and repeating, which must not close it.
let tail: 'none' | 'tap' | 'held' = 'none'
function onHotkey (e: KeyboardEvent) {
  const key = props.config.hotkey
  if (!key) return
  if (pressedKeys(e) === sortKeys(key)) {
    e.preventDefault()
    // Still held from opening it.
    if (!e.repeat) close()
  } else if (heldFromOpen && query.value === '' && isHotkeyTail(e, key)) {
    e.preventDefault()
    tail = (tail === 'none' && !e.repeat) ? 'tap' : 'held'
  } else if (!isModifierCode(e.code)) {
    forgetHeld()
  }
}
function onHotkeyUp (e: KeyboardEvent) {
  const key = props.config.hotkey
  if (isModifierCode(e.code)) {
    heldFromOpen = false
  } else if (tail !== 'none' && key && isHotkeyTail(e, key)) {
    const tap = tail === 'tap'
    tail = 'none'
    if (tap) close()
  }
}
// A click or a paste is something other than the hotkey again.
function forgetHeld () {
  heldFromOpen = false
  tail = 'none'
}
function start (text: string) {
  forgetHeld()
  // An open asked for last time that no tool took.
  savedOpenRequest.value = null
  holdPricesForSearch()
  query.value = text
  ownText = ''
  corrupted.value = 'any'
  chip.value = 'all'
  // As a new query does: the same query again (an empty one, say) doesn't
  // fire the query watch, so groups opened last time would stay open.
  expanded.value = new Set()
  groupsOpen.value = false
  selected.value = entries.value[0] ?? null
  wm.show(props.config.wmId)
  focusInput(true)
  whenIdle(gameItems)
  openProviders(() => open.value)
}
// Steps aside; the overlay stays open.
function hide () { wm.hide(props.config.wmId) }
function close () {
  forgetHeld()
  hide()
  if (Host.isElectron) Host.sendEvent({ name: 'OVERLAY->MAIN::focus-game', payload: undefined })
}

const hotkeys = Host.onEvent('MAIN->CLIENT::widget-action', (e) => {
  if (e.target !== SEARCH_TARGET) return
  if (open.value && wm.active.value) close()
  else {
    start('')
    heldFromOpen = true
  }
})
// The hotkey pressed before this had loaded (right after the overlay starts).
// The keys are let go by now, so it opens as from a click.
// On mount, so every watch below is set up first.
earlySearchPress.mounted = true
onMounted(() => {
  const fresh = Date.now() - earlySearchPress.pressedAt < EARLY_PRESS_MS
  earlySearchPress.pressedAt = 0
  if (fresh) start('')
  // The same for a request (the welcome card's Try it, All tools' prices).
  takeRequest(searchRequest.value)
})
onBeforeUnmount(() => {
  hotkeys.abort()
  earlySearchPress.mounted = false
})

function takeRequest (request: typeof searchRequest.value) {
  if (!request) return
  searchRequest.value = null
  openedByTyping.value = request.typed === true
  start(request.query)
}
watch(searchRequest, takeRequest)
// The hotkey can arrive before the overlay has the keyboard.
watch(wm.active, (active) => { if (active && open.value) focusInput(true) })
// A new "Try: …" in the empty box each open (hidden-features audit, P5).
const opens = shallowRef(Math.floor(Math.random() * 8))
const placeholder = computed(() => placeholderNow(opens.value))
watch(open, (now) => {
  if (now) opens.value++
  if (now) focusInput(true)
  else {
    openedByTyping.value = false
    const item = remember(queryOk.value ? selected.value : null)
    const searched = lines.rememberQuery(ownText)
    // The overlay's own save has already run (it saves as the palette hides,
    // before this). Closing on blur or into a tool brings no later save, so
    // these could be lost to a restart or another window's save.
    if (item || searched) saveConfig()
  }
})

// A row whose line would say "Prices loading": dots in its price spot, and
// its kind on the line under its name.
const pricePending = (e: Entry) => e.sub === PRICES_LOADING && priceState.value === 'loading'
const NAMESPACE_KIND: Record<string, string> = { ITEM: 'Base', UNIQUE: 'Unique', GEM: 'Gem', DIVINATION_CARD: 'Divination card' }
function pendingSub (e: Entry): string {
  if (e.kind === 'item') return NAMESPACE_KIND[e.info.namespace] ?? 'Item'
  return e.saved ? 'Saved' : 'Item'
}
</script>

<style module>
.root { display: flex; flex-direction: column; min-height: 0; height: 100%; }
.pins { display: flex; gap: var(--w-s1); padding: var(--w-s2) var(--w-pad); border-bottom: 1px solid var(--w-line); }
.pin {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
  align-items: flex-start;
  padding: 4px 8px;
  border-radius: var(--w-r-sm);
  border: 1px solid var(--w-line);
  background: var(--w-panel-2);
  text-align: left;
}
.pin:hover { border-color: var(--w-line-strong); }
.pinTop { border-color: var(--w-accent); background: var(--w-accent-soft); }
.pinClear { flex: none; align-self: center; }
.find {
  flex: none;
  display: flex;
  align-items: center;
  gap: var(--w-s2);
  height: 46px;
  padding: 0 var(--w-pad);
  border-bottom: 1px solid var(--w-line);
  color: var(--w-dim);
}
.input {
  flex: 1;
  min-width: 0;
  background: none;
  border: 0;
  outline: 0;
  color: var(--w-fg);
  font: var(--w-fs-lg) var(--w-body);
}
.input::placeholder { color: var(--w-faint); }
.panes { flex: 1 1 26rem; min-height: 0; display: grid; grid-template-columns: 22rem minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); }
.list { border-right: 1px solid var(--w-line); padding-bottom: var(--w-s1); }
.head { display: flex; align-items: baseline; padding: 8px var(--w-pad) 3px; font-size: var(--w-fs-caps); font-weight: var(--w-caps-weight); letter-spacing: 0.05em; text-transform: var(--w-caps-case); color: var(--w-dim); font-family: var(--w-caps-face); }
/* A row and, on a Saved or Recent line, its hover buttons over the right edge (patterns.css w-line). */
.line { display: block; }
.lineActs { display: inline-flex; align-items: center; gap: 8px; margin-right: var(--w-pad); padding: 3px 6px 3px 8px; border-radius: var(--w-r-sm);
  background: var(--w-panel-solid-base, #0a0806); box-shadow: -10px 0 8px 2px var(--w-panel-solid-base, #0a0806), 0 0 0 1px var(--w-line); }
.lineAct { background: none; border: 0; padding: 0 1px; color: var(--w-dim); cursor: pointer; font-size: var(--w-fs-xs); line-height: 1; }
.lineAct:hover, .lineAct:focus-visible { color: var(--w-gold); outline: none; }
.res { display: flex; align-items: center; gap: var(--w-s2); width: 100%; min-height: 40px; padding: 2px var(--w-pad); text-align: left; }
.res:hover { background: var(--w-panel-2); }
/* A base's unique, tucked under the base's row. */
.under { padding-left: calc(var(--w-pad) + var(--w-icon-md) + var(--w-s2)); min-height: 34px; }
/* A group's "+N more" row, and a folded group's one line. */
.more { display: block; width: 100%; padding: 2px var(--w-pad) 4px calc(var(--w-pad) + var(--w-icon-md) + var(--w-s2)); text-align: left; font-size: var(--w-fs-sm); color: var(--w-accent); }
.fold { display: block; width: 100%; padding: 6px var(--w-pad) 3px; text-align: left; font-size: var(--w-fs-caps); }
.foldName { font-weight: var(--w-caps-weight); letter-spacing: 0.05em; text-transform: var(--w-caps-case); color: var(--w-dim); font-family: var(--w-caps-face); }
.more:hover, .fold:hover { background: var(--w-panel-2); }
.chips { display: flex; flex-wrap: wrap; align-items: center; gap: var(--w-s1); padding: var(--w-s1) var(--w-pad); border-bottom: 1px solid var(--w-line-soft); }
.chip { display: inline-flex; align-items: baseline; gap: 4px; padding: 0 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); font-family: var(--w-caps-face); font-size: var(--w-fs-sm); color: var(--w-dim); line-height: 1.7; }
.chip:hover { color: var(--w-text); border-color: var(--w-line-strong); }
.chipOn, .chipOn:hover { color: var(--w-text); border-color: var(--w-accent); background: var(--w-accent-soft); }
.chipN { font-family: var(--w-num); color: var(--w-faint); }
.headText { flex: 1; min-width: 0; }
/* A group's size, at the heading's right end. */
.headN { margin-left: auto; padding-left: var(--w-s2); font-family: var(--w-num); font-size: var(--w-fs-xs); letter-spacing: 0; text-transform: none; color: var(--w-faint); }
.fold:hover .foldName { color: var(--w-text); }
.sel, .sel:hover { background: var(--w-accent-soft); box-shadow: inset 2px 0 0 var(--w-accent); }
.resName { flex: 1; min-width: 0; display: flex; flex-direction: column; }
/* The name's line: the name, its price at the right end. */
.resTop { display: flex; align-items: center; gap: var(--w-s2); min-width: 0; }
.resTop > :first-child { flex: 1; min-width: 0; }
.pending { flex: none; color: var(--w-faint); letter-spacing: 0.1em; animation: wPulse 1.2s ease-in-out infinite; }
.small { font-size: var(--w-fs-sm); }
/* A mod hit's line: game mod blue, the typed words brighter. */
.modSub { color: var(--w-r-magic); }
.modVest { color: var(--w-mod-vestigial); }
.modFoul { color: var(--w-mod-foulborn); }
.modLit { background: none; color: var(--w-fg); font-weight: 600; }
.modTag { font-size: 0.85em; letter-spacing: 0.04em; text-transform: uppercase; border: 1px solid currentColor; padding: 0 3px; margin-right: 4px; }
/* "Can roll": a small framed die before the line. */
.modDie { display: inline-grid; place-items: center; width: 1.25em; height: 1.25em; margin-right: 4px; font-size: 0.8em; vertical-align: 0.05em; color: var(--w-dim); border: 1px solid var(--w-line-strong); border-radius: var(--w-r-sm); }
.range { flex: none; display: inline-flex; align-items: center; gap: 4px; }
.none { padding: var(--w-s3) var(--w-pad); color: var(--w-dim); }
.noMatch { padding: var(--w-s2) var(--w-pad) 0; color: var(--w-dim); font-size: var(--w-fs-sm); }
.detail { padding: var(--w-s3) var(--w-s4); min-width: 0; container-type: inline-size; }
.title { display: flex; align-items: center; gap: var(--w-s2); margin-bottom: var(--w-s2); font-size: var(--w-fs-lg); }
.grid { display: grid; grid-template-columns: minmax(0, 1fr) 88px 88px 88px 52px 52px 50px; column-gap: 6px; align-items: center; }
.gridExtra { grid-template-columns: minmax(0, 1fr) 88px 88px 88px 88px 52px 52px 52px 50px; }
/* Short of room the past prices go (their changes stay), so the variant keeps its name. */
@container (max-width: 560px) {
  .grid > .ago { display: none; }
  .grid { grid-template-columns: minmax(0, 1fr) 88px 52px 52px 50px; }
}
@container (max-width: 710px) {
  .gridExtra > .ago { display: none; }
  .gridExtra { grid-template-columns: minmax(0, 1fr) 88px 52px 52px 52px 50px; }
}
.gridHead { min-height: calc(24px * var(--w-text-scale, 1)); font-size: var(--w-fs-caps); font-weight: var(--w-caps-weight); letter-spacing: 0.05em; text-transform: var(--w-caps-case); color: var(--w-dim); border-bottom: 1px solid var(--w-line); font-family: var(--w-caps-face); }
.row { min-height: var(--w-row-h); border-bottom: 1px solid var(--w-line-soft); }
.rowPicked { background: var(--w-panel-2); }
.rowBtns { display: flex; justify-content: flex-end; gap: 2px; }
.acts { display: flex; flex-wrap: wrap; gap: var(--w-s1); margin-top: var(--w-s3); }
.convBox { margin-top: var(--w-s3); max-width: 320px; }
.conv { display: grid; grid-template-columns: minmax(0, 1fr) repeat(var(--conv-cols, 1), 90px); column-gap: 6px; align-items: center; }
.peek { color: var(--w-accent); display: inline-flex; align-items: center; gap: 2px; }
.peekX { margin-left: 4px; padding: 0 4px; color: var(--w-dim); line-height: 1; }
.peekX:hover { color: var(--w-fg); }
.foot { flex: none; display: flex; flex-wrap: wrap; align-items: center; gap: 2px var(--w-s3); padding: 7px var(--w-pad); border-top: 1px solid var(--w-line); font-size: var(--w-fs-sm); color: var(--w-dim); }
/* The prices' state, at the footer's right end. */
.status { margin-left: auto; display: inline-flex; align-items: center; gap: 6px; }
.statusOld { color: var(--w-warn); }
.dot { width: 7px; height: 7px; border-radius: 50%; background: var(--w-faint); }
.dot-loading { background: var(--w-accent); animation: wPulse 1.2s ease-in-out infinite; }
.dot-stale, .dot-stand-ins { background: var(--w-warn); }
.dot-none { display: none; }
@keyframes wPulse { 50% { opacity: 0.25; } }
@media (prefers-reduced-motion: reduce) { .dot-loading, .pending { animation: none; } }
</style>
