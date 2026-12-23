<template>
  <!-- Drags by its search bar (data-widget-drag) and keeps the spot, as other windows do. -->
  <Widget :config="config" move-handles="corners" :removable="false" :inline-edit="false" :readonly="true">
    <!-- An item's poe.ninja rows (Now, 24h, 7d, pin and watch), for a price
         row and for a PoE 2 item card alike. -->
    <DefinePriceRows v-slot="{ group }">
      <div :class="[$style.grid, $style.gridHead, { [$style.gridExtra]: extraRange }]"><span>Variant</span><span class="text-right">Now</span><span v-if="extraRange" class="text-right" :class="$style.ago" :title="extraTitle">{{ extraRange.label }} ago</span><span class="text-right" :class="$style.ago">24h ago</span><span class="text-right" :class="$style.ago">7d ago</span><span v-if="extraRange" class="text-right" :title="extraTitle">{{ extraRange.label }}</span><span class="text-right">24h</span><span class="text-right">7d</span><span /></div>
      <div v-for="v in group.variants" :key="key(v)" v-item-tip="v" :class="[$style.grid, $style.row, { [$style.rowPicked]: shownVariant != null && isVariantRow(v, shownVariant), [$style.gridExtra]: extraRange }]" data-search-price-row>
        <span class="w-trunc">{{ rowLabels(group).get(v) }}
          <!-- A sudden step up: the price check's doubt line, here as a mark (WOKEPOET-534). -->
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
    <!-- Full height from the moment it opens: only the list inside changes as you type (pick C, 22 Dec). -->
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
              <div v-if="!section.more" :class="$style.head" :data-search-group="section.label"><span :class="$style.headText"><span data-search-head>{{ section.label }}</span><span v-if="section.note" data-search-mod-note> · {{ section.note }}</span><template v-if="section.capped"> · first {{ PRICE_GROUP_LIMIT }}, keep typing</template></span>
                <!-- The group's size, folded rows included (Guy's pick, 19 Dec). -->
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
                  <!-- The price on the name's line, so the line under it has the row's width (Guy's pick, 19 Dec). -->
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
                <span v-else-if="tradePrices.pending(unidName)" class="text-right w-faint">…</span>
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
        <div :class="$style.foot" :data-poe2-answers="poe2Search?.poe2ItemsListed() || undefined">
          <span><WKbd keys="Up" /> <WKbd keys="Down" /> move</span>
          <span><WKbd keys="Enter" /> {{ enterHint }}</span>
          <span v-if="(itemEntry() && canPriceCheck(itemEntry()!)) || cardItem()"><WKbd keys="Alt + Enter" /> trade site</span>
          <span v-if="itemEntry() || cardItem()"><WKbd keys="Ctrl + F" /> find in stash</span>
          <span v-if="!poe2() || pinTarget()"><WKbd keys="Ctrl + P" /> pin to compare</span>
          <span v-if="selected?.line && !queryOk"><WKbd keys="Delete" /> remove</span>
          <span v-if="chips.length > 1 && !groupsOpen" data-search-chip-keys><WKbd keys="Ctrl + Left + Right" /> kind</span>
          <span><WKbd keys="Esc" /> back to game</span>
          <span v-if="typedHint.show.value && config.hotkey" :class="$style.peek" data-hint="search-from-game">Next time: <WKbd :keys="config.hotkey" /> from the game<button type="button" :class="$style.peekX" title="Don't show this again" aria-label="Close tip" @click="typedHint.retire()">×</button></span>
          <!-- The prices' state as a dot: loading, fresh, or old (Guy's pick B, 19 Dec). -->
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
import type { Widget as WidgetT } from '@/web/overlay/widgets'
import Widget from '@/web/overlay/Widget.vue'
import { registry } from '@/web/overlay/widget-registry'
import { AppConfig } from '@/web/Config'
import { Host } from '@/web/background/IPC'
import { useLeagues } from '@/web/background/Leagues'
import { ITEM_BY_REF, ITEMS_ITERATOR, STAT_BY_REF_V2, STATS_ITERATOR, isPoe2Data } from '@/assets/data'
import { notableOils, oilNames } from '@/web/price-check/filters/pseudo/anointments'
import { getTradeEndpoint } from '@/web/price-check/trade/common'
import type { BaseType } from '@/assets/data/interfaces'
import { createVirtualItem, ItemRarity } from '@/parser/ParsedItem'
import { WPanel, WButton, WPrice, WPriceText, WDelta, WIcon, WKbd, itemRefFromName, ninjaIcon, nowMinute, toast, vItemTip, agoPhrase } from '../ui'
import { settleRows } from '../ui/motion'
import { NO_PRICE, formatChaos, formatPrice, freshness } from '../ui/format'
import { exaltChaos } from '../ui/small-unit'
import { ninjaArt } from '../market/ninja-icons'
import WCorruptedFilter from '../ui/WCorruptedFilter.vue'
import { copyText } from '../ui/copy'
import { convNumber, currencyConversions } from './conversions'
import type { Conversions } from './conversions'
import { MODULES, isModuleOn, isWidgetTypeOn } from '../modules'
import { pressedKeys, sortKeys, isHotkeyTail, isModifierCode } from '../loot-filter/hotkey-match'
import { whenIdle } from '../shared/perf'
import { nudgeUiSize, uiSize } from '../ui/ui-size'
import { PAGES, descriptionOf, pageInGame } from '../settings/pages'
import { settingsHits } from './settings-index'
import { runUpdateCheck } from '../settings/update-check'
import { ICON_TOOL_NAMES, iconFor, parseWidgetTitle } from '../tab-bar/tools'
import { pastedItemText } from './pasted-item'
import { holdPricesForSearch, useSearchSnapshot } from '../market/price-index'
import { MARKET_TRACKER_TYPE, marketSearchRequest, marketState } from '../market/widget'
import type { MarketTrackerWidget } from '../market/widget'
import { isThin, itemKey, thinTitle } from '../market/types'
import { savedStep } from '../price-insight/ninja-trust'
import { heldText } from '../shared/price-trust'
import type { HeldPrice } from '../shared/price-trust'
import { rangeInfo } from '../market/ranges'
import { savedPriceSeries } from '../market/db'
import type { CorruptedFilter, PriceItem } from '../market/types'
import { usePriceText } from '../shared/price'
import { lookupRequest } from '../item-lookup/lookup'
import { refForNamespace, tradeSearch, virtualUnique } from '../ui/tooltip/item-menu-logic'
import { priceCheckTradeStatus } from '../shared/trade-status'
import { canPriceCheck as canCheckByName, cursorPoint, openPriceCheck } from '../ui/tooltip/item-price-check'
import type { ScreenPoint } from '../ui/tooltip/item-price-check'
import { craftKey, craftOn, craftsEntry, entryText, openCraft } from '../craft/open'
import ItemActions from './ItemActions.vue'
import type { LookupTab } from '../item-lookup/lookup'
import { LOOT_FILTER_TYPE, levelsOn, reloadHotkeyTarget, strictnessHotkeyTarget } from '../loot-filter/widget'
import { rollHotkeyTarget, scanHotkeyTarget } from '../map-mods/scan'
import { MAP_MODS_TYPE } from '../map-mods/widget'
import { ESSENCE_SCAN_TYPE, essenceHotkeyTarget, essenceOnceTarget } from '../essence-scan/widget'
import { RUNESHAPE_SCAN_TYPE, runeshapeHotkeyTarget } from '../runeshape/widget'
import { RUN_TIMER_TYPE, hotkeyTarget as timerTarget } from '../campaign/run-timer'
import { isFoulborn } from '../shared/item-identity'
import { CHIPS, CLOSEST_GROUP, GROUP_CAP, WEB_GROUP, chipOf, groupMode, shapeSections } from './groups'
import type { ChipId, GroupMode } from './groups'
import SearchGroups from './SearchGroups.vue'
import type { ResultSection } from './search'
import { PRICE_GROUP_LIMIT, arrangeSections, closestName, baseUniqueName, bestName, changeSince, groupKey, groupTip, namedUniquePrices, rarityClass, searchNamed, searchPrices, tradeUrl, typeLabel, uniquePrices, variantLabels } from './search'
import type { ModKind, ModLine } from './mod-index'
import { MOD_GROUP } from './groups'
import { basesOfUnique, hasUniques, uniquesOnBase } from '../shared/uniques-on-base'
import type { PriceGroup } from './search'
import LookupDetail from './LookupDetail.vue'
import BaseUniques from './BaseUniques.vue'
import BeastRecipes from './BeastRecipes.vue'
import CardDrops from '../card-drops/CardDrops.vue'
import { loadCardDrops } from '../card-drops/card-drops'
import type { CardDropData } from '../card-drops/card-drops'
import { beastKindLabel } from '../mechanics/beast-kinds'
import UniqueDetails from './UniqueDetails.vue'
import { uniqueDetails, uniqueFacts } from './unique-details'
import { isImageIcon } from './lookups/types'
import type { Lookup, LookupAction, LookupCard, LookupContext } from './lookups/types'
import { countdownLookup, currencyLookup, currencyNamer, webLookup } from './lookups/answers'
import { keysLookup } from './lookups/keys'
import { hotkeyFields } from '../settings/hotkey-fields'
import { calcLookup } from './lookups/calc'
import { bossLookup, dropLookupWith } from './lookups/bosses'
import { nightmareLookup } from './lookups/nightmare'
import { BOSS_RUNS_TYPE } from '../boss-runs/widget'
import type { BossRunsWidget } from '../boss-runs/widget'
import { cardLookup } from './lookups/cards'
import { mapCardsLookup } from './lookups/card-drops'
import { recipeLookup } from './lookups/recipes'
import { craftLookup } from './lookups/craft'
import { loadCraftTable, loadPantheonTable } from './lookups/table-files'
import type { CraftData } from './lookups/craft'
import { bestiaryData, loadBestiary } from './lookups/bestiary-load'
import { BLOOD_ALTAR, bestiaryLookup, denOf, recipeTitle, recipesMaking, recipesWith } from './lookups/bestiary'
import type { BeastRecipe } from './lookups/bestiary'
import { gemLookup, transfiguredBase } from './lookups/gems'
import { vaalGemLookup } from './lookups/vaal-gem'
import { keystoneUniques, passiveList, treeLookup, withOils } from './lookups/tree'
import { poe1AnointLookup } from './lookups/anoint-list'
import { megaloLookup } from './lookups/megalo'
import { valdoLookup } from './lookups/valdo'
import { askLookupAny } from '../valdo/skips'
import { forbiddenLookup } from './lookups/forbidden'
import { watchersEyeLookup } from './lookups/watchers-eye'
import { WATCHERS_EYE, weMods } from '../watchers-eye/mods'
import type { WeMod } from '../watchers-eye/mods'
import { forbiddenNotables } from '../forbidden/notables'
import type { ForbiddenNotable } from '../forbidden/notables'
import { ringAnointLookup, ringAnoints } from './lookups/rings'
import type { RingAnoint } from './lookups/rings'
import type { Passive } from './lookups/tree'
import { betrayalLookup } from './lookups/betrayal'
import { rewardCounts, zoneFacts, zoneLookup } from './lookups/zones'
import type { Zone } from './lookups/zones'
import { pantheonLookup } from './lookups/pantheon'
import type { PantheonData } from './lookups/pantheon'
import { savedItems, savedLookup } from './lookups/saved'
import { savedOpenRequest } from '../shared/saved-open'
import { REGEX_LIBRARY_TYPE } from '../regex-library/widget'
import type { RegexLibraryWidget } from '../regex-library/widget'
import { TRADE_SEARCHES_TYPE } from '../trade-searches/widget'
import type { TradeSearchesWidget } from '../trade-searches/widget'
import { gameListRead } from '../trade-searches/game-list'
import { gameListRead as regexListRead } from '../regex-library/game-list'
import { POB_BUILDS_TYPE, lastBuildList, pobApi } from '../pob-builds/widget'
import type { PobBuildsWidget } from '../pob-builds/widget'
import { ATLAS_TYPE } from '../atlas/strategies'
import type { AtlasWidget } from '../atlas/strategies'
import { netWorthLookup, worthSellingLookup } from './lookups/net-worth'
import { runsLookup } from './lookups/runs'
import { rateTime } from '../shared/rate-time-now'
import { isLastRun, isRunBoard, isRunGlance, lastRunKey, runBoardKey, runGlanceKey } from '../net-worth/runs'
import type { LastRun } from '../net-worth/runs'
import type { RunBoard, RunGlance } from '../net-worth/runs'
import { salesLookup } from './lookups/sales'
import { listedLookup } from './lookups/listed'
import { isPendingDoc, pendingKey } from '../net-worth/pending'
import { cheapestKey, isCheapestDoc } from '../net-worth/cheapest'
import type { CheapestDoc } from '../net-worth/cheapest'
import type { PendingDoc } from '../net-worth/pending'
import type { Sale } from '../net-worth/sales'
import { mapsLookup, sessionStoryLookup } from './lookups/session-story'
import { useNights } from '../session-story/store'
import { SESSION_STORY_TYPE } from '../session-story/widget'
import { hostRequest } from '../shared/host'
import { NET_WORTH_TYPE } from '../net-worth/widget'
import { glanceKey, isGlance } from '../net-worth/glance'
import { netWorthDocs } from '../shared/net-worth-docs'
import { lineOutKey } from '../net-worth/line-out-store'
import type { LineOutDoc } from '../net-worth/line-out-store'
import type { Glance } from '../net-worth/glance'
import { visceraLookup } from './lookups/viscera'
import { loadQuestItems, questItemLookup, questTables } from '../quest-items/quest-items'
import { flipsLookup } from './lookups/flips'
import { SCARAB_FLIP_TYPE } from '../scarab-flip/widget'
import type { ScarabFlipWidget } from '../scarab-flip/widget'
import { vaultLookup } from './lookups/vaults'
import { asksLevel, forgetUniques, loadUniques, uniqueListLookup } from './lookups/unique-lists'
import { gearData } from './lookups/gear-data'
import { gameKeywords } from '../ui/tooltip/keywords'
import { keywordLookup } from './lookups/keyword-search'
import { commonSources, uniqueThings } from './lookups/keyword-sources'
import { baseListLookup, basesOf, slotModsLookup } from './lookups/gear-lists'
import { skillData, skillListLookup } from './lookups/skill-lists'
import { huntedStat, statSourcesLookup } from './lookups/stat-sources'
import { passiveListLookup, POE1_CLASSES } from './lookups/passive-lists'
import { POE1_QUALITY, qualityLookup } from './lookups/quality'
import { regexWordsLookup } from './lookups/regex-words'
import { dpsLookup, xpLookup } from './lookups/dps-xp'
import { compareLookup, priceHistoryLookup } from './lookups/price-compare'
import { loadCompareData } from './lookups/compare-data'
import { appTradeUrl, forgetNames, namedItem, statTradeIds, tradeWordsLookup } from './lookups/trade-words'
import { loadVaults } from '../vaults/vaults'
import type { VaultTable } from '../vaults/vaults'
import { loadViscera, visceraByName, visceraItemText } from '../wickerman/viscera'
import type { VisceraTable } from '../wickerman/viscera'
import { HELP_QUERY, exampleCards, placeholderFor } from './lookups/examples'
import { useHint } from '../shared/hints'
import { MECHANICS_TYPE } from '../mechanics/widget'
import type { MechanicsWidget } from '../mechanics/widget'
import { loadPassiveTree, passiveTreeClusters } from '../pob-builds/passive-tree'
import type { GemTable } from './lookups/gems'
import type { CardInfo } from './lookups/cards'
import { loadTipBases, loadTipDrops, loadTipItems, loadTipUniques, loadTipVestigial } from '../ui/tooltip/item-tip'
import { onSharedDataChange } from '../app/live-data'
import { openDiscord, openReportDialog } from '../app/report'
import { dropOf, hasBadge } from '../ui/tooltip/tip-content'
import TipSourceBadge from '../ui/tooltip/TipSourceBadge.vue'
import type { TipItem, TipPack } from '../ui/tooltip/tip-content'
import { SEARCH_TARGET, EARLY_PRESS_MS, earlySearchPress, searchRequest, addQuery, RECENT_MAX, sameLine, dropLine, saveLine, unsaveLine, isPinned as pinnedIn, togglePin as togglePinLine, searchLists, searchListsRead } from './widget'
import { NO_LEAGUE_PRICES, PRICES_LOADING, loadedSnapshot, namesInPriceList, poe2ItemSub, poe2Prices, snapshotPrice } from './game-snapshot'
import { usePoeninja } from '@/web/background/Prices'
import { VARIABLE_ITEMS, useTradePrices } from '../shared/unid-prices'
import { poeWebApi, saveConfig } from '@/web/Config'
import type { SearchWidget, SearchLine } from './widget'

const props = defineProps<{ config: SearchWidget }>()
// The price rows and a currency's conversions, each written once in the template.
const [DefinePriceRows, ReusePriceRows] = createReusableTemplate<{ group: PriceGroup }>()
const [DefineConv, ReuseConv] = createReusableTemplate<{ group: PriceGroup }>()
const wm = inject<WidgetManager>('wm')!
const { t } = useI18n()
const leagues = useLeagues()
const tradePrices = useTradePrices()
const ninja = usePoeninja()
const savedSnapshot = useSearchSnapshot()
// woke: PoE 2's prices are the ones loaded this session (game-snapshot.ts):
// the saved snapshots are PoE 1's. Reads updatedAt to follow each load.
const snapshot = computed(() => isPoe2Data() ? (ninja.updatedAt.value != null ? loadedSnapshot(undefined, leagues.selectedId.value) : null) : savedSnapshot.value)
const poe2 = isPoe2Data
// woke: PoE 2 on a new league's first days has only stand-ins (no snapshot).
const poe2PriceState = computed(() => poe2Prices(snapshot.value != null, ninja.updatedAt.value != null))
const noPricesText = computed(() => poe2() ? (poe2PriceState.value === 'stand-ins' ? NO_LEAGUE_PRICES : PRICES_LOADING) : 'No saved prices yet')
// An item row with no price row: in PoE 2 (its item cards still loading, or
// failed) its loaded price, a stand-in marked as an estimate.
function itemSub (info: { namespace: string, refName: string }): string {
  if (!poe2()) return snapshot.value ? NO_PRICE : 'No saved prices yet'
  const row = ninja.findPriceByQuery({ ns: info.namespace, name: info.refName, variant: undefined })
  return poe2ItemSub(row, poe2PriceState.value, c => formatChaos(c, divine.value))
}
// This game's Recent, typed searches, Saved and pins (widget.ts searchLists).
const lists = () => searchListsRead(props.config, poe2())
const listsToWrite = () => searchLists(props.config, poe2())

// `line`: a row of the empty box's Saved or Recent, with its save and remove buttons.
// `mod`: a mod search's hit, the line it matched in pieces with the typed words lit.
interface ModMark { line: string, parts: Array<{ text: string, lit: boolean }>, kind: ModKind, pool: boolean }
// `under`: tucked under the row before it, a base's unique under the base.
interface Base { id: string, name: string, sub: string, line?: SearchLine, saved?: boolean, mod?: ModMark, under?: boolean }
interface PriceEntry extends Base { kind: 'price', group: PriceGroup }
interface ItemEntry extends Base { kind: 'item', info: BaseType }
interface ActionEntry extends Base { kind: 'tool' | 'command' | 'setting' | 'more' | 'again', icon: string, about: string, verb: string, keys?: string | null, aliases?: string[], action: () => void }
interface LookupEntry extends Base { kind: 'lookup', icon: string, card: LookupCard }
type Entry = PriceEntry | ItemEntry | ActionEntry | LookupEntry

const query = shallowRef('')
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
const corrupted = shallowRef<CorruptedFilter>('any')
const input = shallowRef<HTMLInputElement | null>(null)
const listEl = shallowRef<HTMLElement | null>(null)

// The tooltip's divine rate, else the saved prices'.
const { divine } = usePriceText(snapshot)
// Pins follow the latest prices, and go if the item isn't in them (a new league).
const priceByKey = computed(() => new Map((snapshot.value?.items ?? []).map(i => [itemKey(i), i])))
// Saved with the window (config.pins), so they're there after a restart.
const pins = computed(() => (lists().pins ?? [])
  .map(p => priceByKey.value.get(itemKey(p)))
  .filter((p): p is PriceItem => !!p)
  .sort((a, b) => b.chaos - a.chaos))
// Names with any price at all, whatever the filter or the list's limit.
const pricedNames = computed(() => namesInPriceList(snapshot.value?.items ?? [], poe2()))
const open = computed(() => props.config.wmWants === 'show')
const queryOk = computed(() => query.value.trim().length >= 2)
const key = itemKey

// ---- every item in the game, for the ones without a price ----
const NAMESPACES = new Set<BaseType['namespace']>(['ITEM', 'UNIQUE', 'GEM', 'DIVINATION_CARD'])
let allItems: BaseType[] | null = null
let uniqueBases: BaseType[] = []
function gameItems (): BaseType[] {
  if (!allItems) {
    const byName = new Map<string, BaseType>()
    for (const item of ITEMS_ITERATOR('"namespace":"')) {
      if (NAMESPACES.has(item.namespace) && !byName.has(item.name)) byName.set(item.name, item)
    }
    // The data isn't loaded yet: try again on the next search.
    if (!byName.size) return []
    allItems = [...byName.values()]
    uniqueBases = allItems.filter(i => i.namespace === 'ITEM' && hasUniques(i.refName))
  }
  return allItems
}

// poe.ninja's names and refName are English, as the tooltip's data is.
// The selected card that draws its item's tooltip beside the list (a PoE 2
// gem): its row opens no second copy on hover (Guy, 13 Dec).
function tipDrawnBeside (entry: Entry): boolean {
  return entry === selected.value && entry.kind === 'lookup' && entry.card.sections.some(s => s.tip)
}
// A PoE 2 gem card's uncut gem, from its tooltip, for the row's badge.
function rowSource (entry: LookupEntry) {
  const source = entry.card.sections.find(s => s.tip)?.tip?.source
  return hasBadge(source) ? source : null
}

function tipOf (entry: Entry) {
  if (entry.kind === 'price') return groupTip(entry.group)
  if (entry.kind === 'item') return { name: entry.info.refName }
  // A card about an item (a Viscera, a gem, a div card) shows that item.
  if (entry.kind === 'lookup' && entry.card.notItem) return null
  if (entry.kind === 'lookup') return entry.card.tip ?? itemRefFromName(entry.card.title ?? entry.card.name)
  // A past search that is an item's name shows that item.
  if (entry.kind === 'again') return itemRefFromName(entry.name)
  return null
}

function priceEntry (group: PriceGroup): PriceEntry {
  return {
    kind: 'price',
    id: `p:${groupKey(group)}`,
    name: group.name,
    sub: group.variants.length > 1 ? `${group.variants.length} prices` : (group.variants[0].variant || kindLabel(group.type, group.name)),
    group
  }
}
function rowLabels (group: PriceGroup) {
  return variantLabels(group, group.variants.length > 1 && nsOf(group.type) === 'UNIQUE' ? basesOfUnique(baseUniqueName(group.name)) : [])
}
// A unique found through its base says which base: one of `shown` if it's on
// several, in the game's language.
function onBaseEntry (group: PriceGroup, shown?: ReadonlySet<string>): PriceEntry {
  const entry = priceEntry(group)
  const bases = basesOfUnique(baseUniqueName(group.name))
  const ref = bases.find(b => shown?.has(b)) ?? bases[0]
  if (ref) {
    const base = ITEM_BY_REF('ITEM', ref)?.[0]?.name ?? ref
    entry.sub = group.variants.length > 1 ? `${base} · ${group.variants.length} prices` : base
  }
  return entry
}

// ---- uniques by their mods ----
// "item rarity" lists every unique with a line that has it, Foulborn mods and
// Vestigial implicits too (mod-index.ts). The index is built the first time a
// query is long enough, from the tooltip files the unique details read.
const modSearch = shallowRef<{ mod: typeof import('./mod-index'), index: ModLine[] } | null>(null)
let modLoading = false
let modGen = 0
function loadModIndex () {
  // woke: the mod index reads PoE 1's uniques.
  if (modSearch.value || modLoading || isPoe2Data()) return
  modLoading = true
  // A read started before a data update is dropped.
  const mine = modGen
  Promise.all([import('./mod-index'), loadTipUniques(), orNull(loadTipVestigial())])
    .then(([mod, uniques, vestigial]) => {
      if (mine !== modGen || !uniques) return
      modSearch.value = { mod, index: mod.buildModIndex(uniques, vestigial, base => ITEM_BY_REF('ITEM', base)?.[0]?.craftable?.category) }
    })
    .catch(() => {})
    .finally(() => { if (mine === modGen) modLoading = false })
}
// From 2 letters: short names ("es", "iir") search mods too. The index is
// its own chunk, built once.
const wantsMods = () => open.value && query.value.trim().length >= 2
watch([query, open], () => { if (wantsMods()) loadModIndex() })
// Unique names with any poe.ninja row, whatever the filter.
const pricedUniques = computed(() => new Set((snapshot.value?.items ?? []).filter(i => /^Unique/.test(i.type)).map(i => i.name)))
// Unique items by their English name, for hits with no price.
let uniqueRefsFrom: BaseType[] | null = null
let uniqueRefs = new Map<string, BaseType>()
function uniqueByRef (ref: string): BaseType | undefined {
  const all = gameItems()
  if (uniqueRefsFrom !== all) {
    uniqueRefsFrom = all
    uniqueRefs = new Map(all.filter(i => i.namespace === 'UNIQUE').map(i => [i.refName, i]))
  }
  return uniqueRefs.get(ref)
}
// The group: priced uniques first (the closest match, then priciest), then the
// ones poe.ninja has no price for. Ones already listed above stay out.
function modSection (q: string, items: readonly PriceItem[], shown: ReadonlySet<string>): { label: string, entries: Entry[], capped?: boolean, note?: string } {
  const ms = modSearch.value
  const read = ms ? ms.mod.readMods(ms.index, q) : { hits: [], notes: [], words: [] }
  const hits = read.hits
  if (!ms || !hits.length) return { label: MOD_GROUP, entries: [] }
  const byName = new Map(hits.map(h => [h.unique, h]))
  const mark = (name: string): ModMark | undefined => {
    const h = byName.get(name)
    return h && { line: h.line, parts: ms.mod.litParts(h.line, read.words), kind: h.kind, pool: h.pool }
  }
  // Closest match first, a jewel that only can roll it after, then priciest.
  const rankOf = (name: string) => { const h = byName.get(name); return h ? h.rank + (h.pool ? 2 : 0) : 9 }
  const groups = namedUniquePrices(items, new Set(byName.keys()), { corrupted: corrupted.value, limit: Infinity })
    .sort((a, b) => rankOf(a.name) - rankOf(b.name) || b.high - a.high)
  const priced = pricedUniques.value
  const entries: Entry[] = groups.filter(g => !shown.has(groupKey(g))).map(g => {
    const m = mark(g.name)!
    return { ...priceEntry(g), sub: m.line, mod: m }
  })
  for (const h of hits.sort((a, b) => a.rank - b.rank || a.unique.localeCompare(b.unique))) {
    if (priced.has(h.unique)) continue
    const info = uniqueByRef(h.unique)
    if (!info) continue
    if (shown.has(`i:${info.namespace}:${info.name}`)) continue
    entries.push({ kind: 'item', id: `m:${info.namespace}:${info.name}`, name: info.name, sub: h.line, info, mod: mark(h.unique) })
  }
  // The heading says how the query was read: "Vestigial · Boots".
  return { label: MOD_GROUP, entries: entries.slice(0, PRICE_GROUP_LIMIT), capped: entries.length > PRICE_GROUP_LIMIT, note: read.notes.join(' · ') || undefined }
}

// ---- a base's uniques ----
// Only a query naming a few bases: "shagreen" is three, "boots" is dozens.
const BASE_MATCH_MAX = 3
// The uniques on these bases the price rows don't list: PoE 1's with no
// price at all (any corruption), and in PoE 2, whose item cards stand in for
// price rows, every one with its loaded price or estimate (itemSub). Each
// says its base; priciest first, then by name.
function otherUniquesOnBase (rows: readonly PriceItem[], bases: readonly BaseType[]): ItemEntry[] {
  const names = new Set(bases.flatMap(b => uniquesOnBase(b.refName)))
  if (!names.size) return []
  const has = new Set(uniquePrices(rows, names, { limit: 1000 }).map(g => baseUniqueName(g.name)))
  const out: Array<ItemEntry & { chaos: number }> = []
  for (const b of bases) {
    for (const n of uniquesOnBase(b.refName)) {
      if (has.has(n)) continue
      has.add(n)
      const info = ITEM_BY_REF('UNIQUE', n)?.find(u => u.unique?.base === b.refName) ?? ITEM_BY_REF('UNIQUE', n)?.[0]
      if (!info) continue
      const chaos = poe2() ? ninja.findPriceByQuery({ ns: 'UNIQUE', name: n, variant: undefined })?.chaos ?? -1 : -1
      const price = poe2() ? itemSub(info) : snapshot.value ? 'no price yet' : 'No saved prices yet'
      out.push({ kind: 'item', id: `i:UNIQUE:${info.name}`, name: info.name, sub: `${b.name} · ${price}`, info, chaos })
    }
  }
  return out.sort((a, b) => b.chaos - a.chaos || a.name.localeCompare(b.name)).map(({ chaos: _, ...e }) => e)
}
// A base's uniques go right under the base's own row, wherever it is (a
// price row, an item row, PoE 2's item card), indented (Guy's pick B, 12 Dec:
// "I have to pick the base and scroll down to see it"). A base with no row
// keeps them in the "Uniques on" group.
function tuckUnderBases (bases: readonly BaseType[], sections: Array<ResultSection<Entry>>): Array<ResultSection<Entry>> {
  const pool = sections.find(s => s.label.startsWith('Uniques on '))
  if (!pool || !bases.length) return sections
  const baseOf = (e: Entry): string | undefined => e.kind === 'price'
    ? basesOfUnique(baseUniqueName(e.group.name)).find(b => bases.some(x => x.refName === b))
    : e.kind === 'item' ? e.info.unique?.base : undefined
  const isRowOf = (e: Entry, b: BaseType) => !e.under && (
    (e.kind === 'price' && e.group.type === 'BaseType' && e.group.name === b.refName) ||
    (e.kind === 'item' && e.info.namespace === 'ITEM' && e.info.refName === b.refName) ||
    (e.kind === 'lookup' && e.card.item?.namespace === 'ITEM' && e.card.item.name === b.refName))
  const placed = new Set<string>()
  const out = sections.map(s => {
    if (s === pool) return s
    const entries: Entry[] = []
    for (const e of s.entries) {
      entries.push(e)
      const b = bases.find(b => !placed.has(b.refName) && isRowOf(e, b))
      if (!b) continue
      placed.add(b.refName)
      for (const u of pool.entries) {
        if (baseOf(u) !== b.refName) continue
        // The base is right above: the row says its price, not the base again.
        const sub = u.kind === 'price' ? priceEntry(u.group).sub : u.sub.split(' · ').slice(1).join(' · ') || u.sub
        entries.push({ ...u, sub, under: true })
      }
    }
    return { ...s, entries }
  })
  return out.map(s => s === pool ? { ...s, entries: s.entries.filter(u => { const b = baseOf(u); return !b || !placed.has(b) }) } : s)
    .filter(s => s.entries.length)
}
function basesWithUniques (q: string): BaseType[] {
  gameItems()
  const bases = searchNamed(uniqueBases, q, i => i.name, BASE_MATCH_MAX + 1)
  return bases.length > BASE_MATCH_MAX ? [] : bases
}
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

// ---- tools, commands, settings ----
// Old names of tools folded into another: searching one finds the tool now.
const TOOL_ALIASES: Record<string, string[]> = {
  [MAP_MODS_TYPE]: ['Map scan', 'Map check', 'Map planner']
}
function toolEntries (): ActionEntry[] {
  return wm.widgets.value
    .filter(w => !w.wmFlags.includes('menu::skip') && w.wmType !== 'item-search' && w.wmType !== 'settings' && isWidgetTypeOn(AppConfig(), w.wmType))
    .map(w => {
      const mod = MODULES.find(m => m.widgetTypes.includes(w.wmType))
      const spec = registry.widgets.find(c => c.widget.type === w.wmType)?.widget
      const name = parseWidgetTitle(w.wmTitle).title || ICON_TOOL_NAMES[w.wmType] || mod?.name || (spec?.trNameKey ? t(spec.trNameKey) : w.wmType)
      return {
        kind: 'tool' as const,
        id: `t:${w.wmId}`,
        name,
        sub: 'Tool',
        icon: `fas ${iconFor(w.wmType)}`,
        about: mod?.description ?? '',
        aliases: TOOL_ALIASES[w.wmType],
        verb: 'Open',
        action: () => { wm.show(w.wmId) }
      }
    })
}

function commandEntries (): ActionEntry[] {
  const out: ActionEntry[] = []
  const add = (w: WidgetT & Record<string, any>, name: string, prop: string, target: string) => { // eslint-disable-line @typescript-eslint/no-explicit-any
    out.push({
      kind: 'command',
      id: `c:${target}`,
      name,
      sub: 'Do it now',
      icon: 'fas fa-bolt',
      keys: (w[prop] as string | null | undefined) ?? null,
      about: `${name}, then back to the game.`,
      verb: 'Do it',
      action: () => {
        Host.selfDispatch({ name: 'MAIN->CLIENT::widget-action', payload: { target } })
        close()
      }
    })
  }
  for (const w of wm.widgets.value as Array<WidgetT & Record<string, any>>) { // eslint-disable-line @typescript-eslint/no-explicit-any
    if (!isWidgetTypeOn(AppConfig(), w.wmType)) continue
    if (w.wmType === LOOT_FILTER_TYPE && w.reloadViaChat) {
      add(w, 'Reload the saved loot filter in game', 'reloadHotkey', reloadHotkeyTarget(w.wmId))
    }
    if (w.wmType === LOOT_FILTER_TYPE && levelsOn(w as { ownBase?: boolean })) {
      add(w, 'Make the loot filter stricter', 'stricterHotkey', strictnessHotkeyTarget(w.wmId, 'stricter'))
      add(w, 'Make the loot filter looser', 'looserHotkey', strictnessHotkeyTarget(w.wmId, 'looser'))
    } else if (w.wmType === MAP_MODS_TYPE && !isPoe2Data() && w.wmId === wm.widgets.value.find(_ => _.wmType === MAP_MODS_TYPE)?.wmId) {
      // Map scan runs in the first Map mods window only.
      add(w, 'Map scan on or off', 'scanHotkey', scanHotkeyTarget(w.wmId))
      add(w, 'Map scan: rolling mode on or off', 'scanRollHotkey', rollHotkeyTarget(w.wmId))
    } else if (w.wmType === RUNESHAPE_SCAN_TYPE && isPoe2Data()) {
      add(w, 'Expedition mode on or off', 'hotkey', runeshapeHotkeyTarget(w.wmId, 'scan'))
      add(w, 'Read the screen once: rune chart or island', 'scanHotkey', runeshapeHotkeyTarget(w.wmId, 'read'))
      add(w, 'Expedition Solver: new run', 'resetHotkey', runeshapeHotkeyTarget(w.wmId, 'reset'))
    } else if (w.wmType === ESSENCE_SCAN_TYPE) {
      add(w, 'Essence scan on or off', 'hotkey', essenceHotkeyTarget(w.wmId))
      add(w, 'Read every essence once', 'onceHotkey', essenceOnceTarget(w.wmId))
    } else if (w.wmType === RUN_TIMER_TYPE) {
      add(w, 'Pause or resume the run timer', 'hotkeyPause', timerTarget(w.wmId, 'pause'))
    }
  }
  // woke: PoE 2 tools' own (poe2/registry.ts).
  if (isPoe2Data()) {
    for (const c of poe2Search.value?.poe2Commands() ?? []) {
      out.push({
        kind: 'command',
        id: `c:${c.target}`,
        name: c.name,
        sub: 'Do it now',
        icon: 'fas fa-bolt',
        keys: c.keys,
        about: `${c.name}, then back to the game.`,
        verb: 'Do it',
        action: () => {
          Host.selfDispatch({ name: 'MAIN->CLIENT::widget-action', payload: { target: c.target } })
          close()
        }
      })
    }
  }
  // Check for updates: the Install & updates page shows the answer on its row.
  out.push({
    kind: 'command',
    id: 'c:check-updates',
    name: 'Check for updates',
    sub: `Version ${Host.version.value}`,
    icon: 'fas fa-download',
    about: 'Asks for a new version now and opens Settings > Install & updates with the answer.',
    verb: 'Check now',
    action: () => {
      runUpdateCheck().catch(() => {})
      const settings = wm.widgets.value.find(w => w.wmType === 'settings')
      if (!settings) return
      wm.setFlag(settings.wmId, 'settings::page=install', true)
      wm.setFlag(settings.wmId, 'settings::find=Check for updates', true)
      wm.show(settings.wmId)
    }
  })
  // UI size, one step at a time. The palette stays open: it grows with the
  // rest, so the next step is one Enter away.
  for (const [dir, steps] of [['bigger', 1], ['smaller', -1]] as const) {
    out.push({
      kind: 'command',
      id: `c:ui-size-${dir}`,
      name: `Make everything ${dir} (UI size)`,
      sub: `UI size ${uiSize.value}%`,
      icon: dir === 'bigger' ? 'fas fa-search-plus' : 'fas fa-search-minus',
      about: `UI size one step ${dir}: panels, the price check, pinned things, menus and tooltips. Fine-tune in Settings > Look & icon row.`,
      verb: 'Do it',
      action: () => {
        nudgeUiSize(steps)
        toast(`UI size ${uiSize.value}%`, { ms: 1800 })
      }
    })
  }
  // The palette steps aside; the overlay stays open for the form.
  out.push({
    kind: 'command',
    id: 'c:report-issue',
    name: 'Report an issue',
    sub: 'Bug or idea, on GitHub',
    icon: 'fas fa-bug',
    aliases: ['report', 'bug', 'issue', 'feedback', 'github', 'idea'],
    about: 'Write up a bug or an idea. Opens a pre-filled GitHub issue in your browser; nothing is sent by itself.',
    verb: 'Open',
    action: () => {
      wm.hide(props.config.wmId)
      openReportDialog()
    }
  })
  out.push({
    kind: 'command',
    id: 'c:discord',
    name: 'Join the Discord',
    sub: 'Questions and ideas, with other players',
    icon: 'fab fa-discord',
    aliases: ['discord', 'community', 'chat', 'help', 'support', 'server'],
    about: 'The Woke PoE Trade Discord server. Opens the invite in your browser.',
    verb: 'Open',
    action: () => {
      wm.hide(props.config.wmId)
      openDiscord()
    }
  })
  return out
}

function settingEntries (q: string): ActionEntry[] {
  const game = isPoe2Data() ? 'poe2' : 'poe1'
  return settingsHits(PAGES.filter(pageInGame), q, game).map(hit => ({
    kind: 'setting' as const,
    id: hit.id,
    name: hit.name,
    sub: hit.sub,
    icon: hit.label ? 'fas fa-sliders' : 'fas fa-cog',
    about: hit.label
      ? `${hit.label}, on the ${hit.page!.name} page in Settings.`
      : hit.page ? `The ${hit.page.name} page in Settings. ${descriptionOf(hit.page, game)}` : 'The settings window, where you left it.',
    verb: hit.label ? 'Go to the setting' : 'Open settings',
    action: () => {
      const settings = wm.widgets.value.find(w => w.wmType === 'settings')
      if (!settings) return
      if (hit.page) wm.setFlag(settings.wmId, `settings::page=${hit.page.id}`, true)
      if (hit.label) wm.setFlag(settings.wmId, `settings::find=${hit.label}`, true)
      wm.show(settings.wmId)
    }
  }))
}

// ---- lookups: answers, facts and the web ----
const lookupContext = computed<LookupContext>(() => {
  const league = leagues.selectedId.value
  // woke: PoE 2's day-one stand-ins (poe2/ninja.ts) aren't in the snapshot:
  // a name it lacks is read from the loaded prices directly.
  const loose = poe2()
    ? (name: string) => ninja.findPriceByQuery({ ns: 'ITEM', name, variant: undefined })?.chaos ?? null
    : () => null
  return {
    price: snapshotPrice(snapshot.value?.items ?? [], loose),
    tools: new Set<string>(),
    items: snapshot.value?.items ?? [],
    divine: divine.value,
    now: Date.now(),
    league: league ? { name: league, startedAt: leagues.startedAt.value } : null,
    unid: (name: string) => league ? tradePrices.get(league, name)?.chaos ?? null : null
  }
})
const currencyNames = computed(() => [...new Set((snapshot.value?.items ?? []).filter(i => i.type === 'Currency').map(i => i.name))])
// Card rewards and stack sizes load with the tooltips, once the palette opens.
const tipItems = shallowRef<Record<string, TipItem> | null>(null)
function loadCards () {
  if (!tipItems.value) loadTipItems().then(items => { if (items) tipItems.value = items })
}
const cards = computed(() => {
  const out = new Map<string, CardInfo>()
  const items = tipItems.value
  if (!items) return out
  for (const i of snapshot.value?.items ?? []) {
    const tip = i.type === 'DivinationCard' ? items[i.name] : undefined
    if (tip?.n && tip.d && !out.has(i.name)) out.set(i.name, { stack: tip.n, lines: tip.d.split('\n') })
  }
  return out
})
// Where cards drop (Divcord), fetched on first open: a map name lists its cards.
const cardDrops = shallowRef<CardDropData | null>(null)
function loadDrops () {
  if (!cardDrops.value) loadCardDrops().then(d => { if (d) cardDrops.value = d }).catch(() => {})
}
// The div card the detail shows, for where it drops.
const cardDropName = computed(() => {
  const e = selected.value
  if (e?.kind === 'price') return e.group.type === 'DivinationCard' ? e.group.name : null
  if (e?.kind === 'item') return e.info.namespace === 'DIVINATION_CARD' ? e.info.refName : null
  return null
})
// Campaign gem sources, from the PoB tool's data, loaded on first open.
const gemTable = shallowRef<GemTable | null>(null)
const gemNames = shallowRef<string[]>([])
function loadGems () {
  if (gemTable.value) return
  import('../pob-builds/gem-sources.json').then(m => {
    const table = m.default as unknown as GemTable
    const gems = gameItems().filter(i => i.namespace === 'GEM')
    // The item list isn't loaded yet: try again shortly while it's open.
    if (!gems.length) {
      if (open.value) setTimeout(loadGems, 2000)
      return
    }
    // Only gems in the game: the table also holds removed and test gems.
    gemNames.value = gems.filter(i => table[i.refName] || (i.gem?.transfigured && transfiguredBase(i.refName, table))).map(i => i.refName)
    gemTable.value = table
  }).catch(() => {})
}
// Crafting bench and Harvest crafts, from the game's data files, fetched on first open: a
// data file, not a JS chunk.
const craftData = shallowRef<CraftData | null>(null)
function loadCrafts () {
  if (!craftData.value) loadCraftTable().then(d => { craftData.value = d }).catch(() => {})
}
// What map mods give (map-mods/bonuses.ts, from poedb): the data file and the
// lookup, both fetched on first open.
// The lookup is built from the live data, so a newer download shows up.
const mapBonusMods = shallowRef<{ lookup: typeof import('./lookups/map-bonus'), bonuses: typeof import('../map-mods/bonuses') } | null>(null)
const noLookup: Lookup = () => []
let mapBonusLoading = false
function loadMapBonusLookup () {
  if (mapBonusMods.value || mapBonusLoading) return
  mapBonusLoading = true
  Promise.all([import('./lookups/map-bonus'), import('../map-mods/bonuses')])
    .then(async ([lookup, bonuses]) => {
      // A failed read is tried again on the next open.
      if (await bonuses.loadMapBonuses()) mapBonusMods.value = { lookup, bonuses }
    })
    .catch(() => {})
    .finally(() => { mapBonusLoading = false })
}
const mapBonusLookupFn = computed<Lookup>(() => {
  const mods = mapBonusMods.value
  const data = mods?.bonuses.mapBonusData.value
  return mods && data ? mods.lookup.mapBonusLookup(data) : noLookup
})
// Blood Altar recipes, from poedb, fetched on first open like the crafts (bestiary-load.ts).
// 3.30 Wickerman module: Viscera facts, a data file read on open while it's on.
const visceraTable = shallowRef<VisceraTable | null>(null)
function loadVisceraTable () {
  if (visceraTable.value || !isModuleOn(AppConfig(), 'wickerman')) return
  loadViscera().then(t => { visceraTable.value = t }).catch(() => {})
}
// Quest items: what each does and where it drops (quest-items.ts), read on open.
function loadQuestTable () {
  // PoE 1's own file, English only (the names are English).
  if (!questTables.poe1.value && !isPoe2Data() && AppConfig().language === 'en') loadQuestItems('poe1').catch(() => {})
}
// Templar Vaults: rewards from a data file, read on open.
const vaultTable = shallowRef<VaultTable | null>(null)
function loadVaultTable () {
  if (vaultTable.value) return
  loadVaults().then(t => { vaultTable.value = t }).catch(() => {})
}
// Net worth's per hour numbers: its small saved glance, read on open while it's on.
const netWorthGlance = shallowRef<Glance | null>(null)
const runGlance = shallowRef<RunGlance | null>(null)
const runBoard = shallowRef<RunBoard | null>(null)
const lastRun = shallowRef<LastRun | null>(null)
function loadNetWorthGlance () {
  const league = AppConfig().leagueId
  if (!league || !isWidgetTypeOn(AppConfig(), NET_WORTH_TYPE)) { netWorthGlance.value = null; runGlance.value = null; runBoard.value = null; lastRun.value = null; return }
  hostRequest('doc-get', { collection: netWorthDocs(), key: lastRunKey(league) })
    .then((l) => { lastRun.value = isLastRun(l) && l.league === league ? l : null })
    .catch(() => {})
  hostRequest('doc-get', { collection: netWorthDocs(), key: runBoardKey(league) })
    .then((b) => { runBoard.value = isRunBoard(b) && b.league === league ? b : null })
    .catch(() => {})
  hostRequest('doc-get', { collection: netWorthDocs(), key: runGlanceKey(league) })
    .then((g) => { runGlance.value = isRunGlance(g) && g.league === league ? g : null })
    .catch(() => {})
  hostRequest('doc-get', { collection: netWorthDocs(), key: glanceKey(league) })
    .then((g) => { netWorthGlance.value = isGlance(g) && g.league === league ? g : null })
    .catch(() => {})
}
// Your sales (Net worth's trade history): the file main keeps, read on open
// while Net worth is on. The stash reader off: no answer, no card.
const salesList = shallowRef<Sale[] | null>(null)
// Your Faustus listings as Net worth last read them (Sales › Listed).
const listedDoc = shallowRef<PendingDoc | null>(null)
// Its Still cheapest? checks.
const cheapestChecks = shallowRef<CheapestDoc | null>(null)
// Sales and listings you left out of Net worth's totals.
const lineOut = shallowRef<{ sale: ReadonlySet<string>, listed: ReadonlySet<string> }>({ sale: new Set(), listed: new Set() })
function loadSales () {
  const league = AppConfig().leagueId
  lineOut.value = { sale: new Set(), listed: new Set() }
  if (!league || !isWidgetTypeOn(AppConfig(), NET_WORTH_TYPE)) { salesList.value = null; listedDoc.value = null; cheapestChecks.value = null; return }
  hostRequest('doc-get', { collection: netWorthDocs(), key: lineOutKey(league) })
    .then((d) => {
      const doc = d as Partial<LineOutDoc> | null
      if (doc?.league === league) lineOut.value = { sale: new Set(Array.isArray(doc.sale) ? doc.sale : []), listed: new Set(Array.isArray(doc.listed) ? doc.listed : []) }
    })
    .catch(() => {})
  hostRequest('doc-get', { collection: netWorthDocs(), key: cheapestKey(league) })
    .then((d) => { cheapestChecks.value = isCheapestDoc(d) && d.league === league ? d : null })
    .catch(() => { cheapestChecks.value = null })
  hostRequest('doc-get', { collection: netWorthDocs(), key: pendingKey(league) })
    .then((d) => { listedDoc.value = isPendingDoc(d) && d.league === league ? d : null })
    .catch(() => { listedDoc.value = null })
  hostRequest('trade-history', { league, read: 'none' })
    .then((r) => {
      const list = r && typeof r === 'object' ? (r as { league?: unknown, sales?: unknown }) : null
      salesList.value = list?.league === league && Array.isArray(list.sales) ? list.sales as Sale[] : null
    })
    .catch(() => { salesList.value = null })
}
// Session story's nights: its store, shared with the dock icon. Loaded on
// open while it's on (the window loads it too).
const nights = useNights()
function loadNights () {
  if (!isWidgetTypeOn(AppConfig(), SESSION_STORY_TYPE)) return
  nights.load().catch(() => {})
  nights.loadMaps().catch(() => {})
}
// Keystones and notables with what they do, from the PoB tool's tree.
const passives = shallowRef<Passive[] | null>(null)
const treeFailed = shallowRef(false)
const keystoneGrants = shallowRef<ReadonlyMap<string, string[]>>(new Map())
// The notables a Forbidden Flame and Flesh pair can give, from the stat data and the tree.
const forbidden = shallowRef<ForbiddenNotable[] | null>(null)
// Watcher's Eye's aura mods, from the unique data.
const weModList = shallowRef<WeMod[] | null>(null)
let treeLoads = 0
function loadTree () {
  if (passives.value) return
  // A read started before a data update is dropped.
  const mine = ++treeLoads
  // Without the tree data too: they're the unique data's own lines.
  loadTipUniques().then((uniques) => {
    if (mine === treeLoads && uniques) weModList.value = weMods(uniques[WATCHERS_EYE]?.v.flatMap(v => v.e ?? []) ?? [])
  }).catch(() => {})
  Promise.all([loadPassiveTree(), loadTipUniques().catch(() => null)]).then(([nodes, uniques]) => {
    if (mine !== treeLoads) return
    const list = passiveList(nodes.values(), passiveTreeClusters()?.named ?? null)
    keystoneGrants.value = uniques ? keystoneUniques(uniques, list.filter(p => p.kind === 'Keystone').map(p => p.name)) : new Map()
    passives.value = withOils(list, name => notableOils(name, STAT_BY_REF_V2))
    forbidden.value = forbiddenNotables(STATS_ITERATOR('matching modifier on Forbidden'), id => nodes.get(id))
  }).catch(() => { if (mine === treeLoads) treeFailed.value = true })
}
// Blight ring anoints, from the stat data. Read again when the data's
// language changes.
let ringAnointsFrom: typeof STATS_ITERATOR | null = null
let ringAnointCache: RingAnoint[] = []
function ringAnointList (): RingAnoint[] {
  if (ringAnointsFrom !== STATS_ITERATOR) {
    ringAnointsFrom = STATS_ITERATOR
    ringAnointCache = ringAnoints(STATS_ITERATOR('"anointments"'), oilNames)
  }
  return ringAnointCache
}
// Campaign zones, from the Campaign tool's levelling route, read on first open.
const zones = shallowRef<Zone[] | null>(null)
function loadZones () {
  if (zones.value) return
  import('../campaign/route-data').then(m => { zones.value = zoneFacts(m.routeSources, m.routeData) }).catch(() => {})
}
const gemRewards = computed(() => rewardCounts(gemTable.value))
// Pantheon gods and souls, a data file fetched on first open like the crafts.
const pantheonData = shallowRef<PantheonData | null>(null)
function loadPantheon () {
  if (!pantheonData.value) loadPantheonTable().then(d => { pantheonData.value = d }).catch(() => {})
}
// Your saved items, from the tools that are on. PoB builds are files: the
// list the PoB window last read, or read here at most every 5 minutes.
function toolOn<T> (type: string): T | undefined {
  return wm.widgets.value.find(w => w.wmType === type && isWidgetTypeOn(AppConfig(), w.wmType)) as T | undefined
}
const BUILD_LIST_MAX_AGE = 5 * 60_000
let buildsLoading = false
function loadBuildList () {
  const w = toolOn<PobBuildsWidget>(POB_BUILDS_TYPE)
  const last = lastBuildList.value
  if (!w || buildsLoading || (last && Date.now() - last.at < BUILD_LIST_MAX_AGE)) return
  buildsLoading = true
  const asked = Date.now()
  pobApi.list(w)
    // The PoB window may have read a newer list meanwhile.
    .then(res => { if ((lastBuildList.value?.at ?? 0) < asked) lastBuildList.value = { at: Date.now(), builds: res.builds } })
    .catch(() => {})
    .finally(() => { buildsLoading = false })
}
// PoE 1's saved strings, or PoE 2's own in PoE 2.
function regexEntriesNow () {
  const w = toolOn<RegexLibraryWidget>(REGEX_LIBRARY_TYPE)
  return w ? regexListRead(w).entries : undefined
}
// PoE 1's saved searches, or PoE 2's own in PoE 2.
function tradeSearchesNow () {
  const w = toolOn<TradeSearchesWidget>(TRADE_SEARCHES_TYPE)
  return w ? gameListRead(w).entries : undefined
}
const saved = computed(() => savedItems({
  regex: regexEntriesNow(),
  trade: tradeSearchesNow(),
  builds: toolOn<PobBuildsWidget>(POB_BUILDS_TYPE) ? lastBuildList.value?.builds : undefined,
  atlas: toolOn<AtlasWidget>(ATLAS_TYPE)?.strategies
}))
// Betrayal slots you edited in League mechanics.
function betrayalOverrides (): Record<string, string> {
  const w = wm.widgets.value.find(w => w.wmType === MECHANICS_TYPE) as MechanicsWidget | undefined
  return w?.betrayalOverrides ?? {}
}
// New tooltip files after a data update: read them on the next open.
const stopDataWatch = onSharedDataChange(() => {
  allItems = null
  forgetUniques()
  forgetNames()
  detailPack.value = null
  detailGen++
  modSearch.value = null
  modGen++
  modLoading = false
  if (wantsMods()) loadModIndex()
  detailLoading = false
  if (detailName.value) loadDetailPack()
  tipItems.value = null
  passives.value = null
  treeFailed.value = false
  forbidden.value = null
  weModList.value = null
  visceraTable.value = null
  vaultTable.value = null
  treeLoads++
})
onBeforeUnmount(stopDataWatch)
const knownItem = (ns: string, name: string) => !!ITEM_BY_REF(ns as BaseType['namespace'], name)?.length
// Boss runs' settings for the Nightmare cards; null with the module off.
const bossPrefs = computed(() => isModuleOn(AppConfig(), 'boss-runs') ? (toolOn<BossRunsWidget>(BOSS_RUNS_TYPE) ?? {} as BossRunsWidget) : null)
// The calculator takes only whole currency words: "50d / 7", never "50 har".
const exactCurrency = computed(() => { const n = currencyNamer(currencyNames.value); return (word: string) => n(word, true) })
// The Flips panel's settings, while it's switched on.
function flipsConfig (): ScarabFlipWidget | null {
  const config = AppConfig()
  if (!isWidgetTypeOn(config, SCARAB_FLIP_TYPE)) return null
  return (config.widgets.find(w => w.wmType === SCARAB_FLIP_TYPE) as ScarabFlipWidget | undefined) ?? null
}
// woke: PoE 2's answers (poe2/registry.ts), their own chunk, loaded when the
// palette opens in PoE 2: PoE 1 never loads it.
const poe2Search = shallowRef<typeof import('./poe2/registry') | null>(null)
let poe2Loading = false
function loadPoe2Search () {
  if (poe2Search.value || poe2Loading) return
  poe2Loading = true
  import('./poe2/registry')
    .then(m => { poe2Search.value = m; m.poe2Lookups() })
    .catch(e => { poe2Loading = false; console.warn('[search] could not load PoE 2 answers', e) })
}
// Whichever way the palette opened, the first PoE 2 search loads them too.
function poe2Answers () {
  loadPoe2Search()
  return poe2Search.value?.poe2Lookups() ?? []
}
const netWorthWidget = () => AppConfig().widgets.find(w => w.wmType === NET_WORTH_TYPE) as { staleDays?: number, countListed?: boolean } | undefined
// woke: PoE 2 answers what works there (WOKEPOET-732): sums, currency, saved
// lines, hotkeys and every PoE 2 provider (poe2/registry.ts, WOKEPOET-803). The rest
// read PoE 1's bosses, cards, tree and tools.
// "crossbow bases", "ring mods", "crit bonus": the Craft data, loaded once a query names one.
function gearLists (): Lookup {
  if (!/\b(bases?|mods?|modifiers?|affix(es)?)\b/i.test(query.value) && !huntedStat(query.value, 'poe1')) return () => []
  const gear = gearData()
  if (!gear) return () => []
  const list = basesOf(gear.game, gear.mods, gear.stats, () => ITEMS_ITERATOR('"craftable"'))
  const bases = baseListLookup(list, loadUniques())
  const mods = slotModsLookup(gear.game, gear.mods)
  const stats = statSourcesLookup(gear.game, gear.mods, list)
  return (q, ctx) => [...bases(q, ctx), ...mods(q, ctx), ...stats(q, ctx)]
}
// "dictators siege axe": a base with an affix by its name (lookups/affix-names.ts),
// its own chunk, with the Craft data, once two words or a long one are typed.
const affixModule = shallowRef<typeof import('./lookups/affix-names') | null>(null)
let affixAsked = false
function affixNames (): Lookup {
  if (query.value.trim().length < 5) return noLookup
  const m = affixModule.value
  if (!m) {
    if (!affixAsked) {
      affixAsked = true
      import('./lookups/affix-names').then(x => { affixModule.value = x }).catch(e => { affixAsked = false; console.warn('[search] affix names', e) })
    }
    return noLookup
  }
  return m.poe1AffixNames()
}
// "onslaught", "blind": a tooltip keyword's definition and what mentions it
// (keyword-search.ts). Mods load only once a search is a keyword.
function keywordSearch (): Lookup {
  if (query.value.trim().length < 3) return () => []
  const kw = gameKeywords()
  if (!kw) return () => []
  return keywordLookup(kw, () => [
    { label: 'Uniques', things: () => { const m = modSearch.value; return m ? uniqueThings(m.index) : null } },
    // A tree that failed to load has no passives to list, rather than "Still loading".
    ...commonSources(kw, () => gearData(), () => passives.value ?? (treeFailed.value ? [] : null))
  ], true)
}
// "bow skills", "minion supports": the gem tooltip file, loaded once a query names one.
function skillLists (): Lookup {
  if (!/\b(skills?|gems?|spells?|attacks?|supports?)\b/i.test(query.value)) return () => []
  const list = skillData()
  return list ? skillListLookup(list) : () => []
}
// Unique levels for "uniques lvl 30": loaded only once a query looks like one.
function uniqueLevels () {
  if (!asksLevel(query.value)) return undefined
  const gear = gearData()
  return gear ? (u: { name: string, base: string }) => gear.uniqueLevel(u.name) ?? gear.baseLevel(u.base) : undefined
}
// "a vs b": fetches the unique data only once a compare is typed.
const compareItems: Lookup = (query, ctx) => {
  if (!/ (?:vs\.?|versus) /i.test(query)) return []
  const data = loadCompareData()
  return compareLookup(n => data?.facts(n) ?? null, t => data?.name(t) ?? null)(query, ctx)
}
const lookups = computed(() => isPoe2Data() ? [calcLookup(exactCurrency.value), currencyLookup(currencyNames.value), ...poe2Answers(), savedLookup(saved.value), keysLookup(setKeys)] : [calcLookup(exactCurrency.value), currencyLookup(currencyNames.value), countdownLookup, bossLookup, nightmareLookup(bossPrefs.value, vaultTable.value), vaultLookup(vaultTable.value), dropLookupWith(bossPrefs.value), cardLookup(cards.value, knownItem), mapCardsLookup(cardDrops.value), recipeLookup, flipsLookup(flipsConfig()), craftLookup(craftData.value), mapBonusLookupFn.value, bestiaryLookup(bestiaryData.value), gemLookup(gemTable.value, gemNames.value), vaalGemLookup, passiveListLookup(passives.value, POE1_CLASSES), treeLookup(passives.value, keystoneGrants.value), (q: string, c: LookupContext) => ringAnointLookup(ringAnointList())(q, c), poe1AnointLookup(passives.value), megaloLookup, forbiddenLookup(forbidden.value), watchersEyeLookup(weModList.value), pantheonLookup(pantheonData.value, zones.value ?? []), zoneLookup(zones.value, gemRewards.value), savedLookup(saved.value), betrayalLookup(betrayalOverrides), visceraLookup(isModuleOn(AppConfig(), 'wickerman') ? visceraTable.value : null), netWorthLookup(netWorthGlance.value), worthSellingLookup(netWorthGlance.value), runsLookup(runGlance.value, rateTime(), runBoard.value, lastRun.value), salesLookup(salesList.value, lineOut.value.sale), listedLookup(listedDoc.value, salesList.value, netWorthWidget()?.staleDays, netWorthWidget()?.countListed !== false, cheapestChecks.value, lineOut.value.listed), sessionStoryLookup(isWidgetTypeOn(AppConfig(), SESSION_STORY_TYPE) ? nights.live.value : null, isWidgetTypeOn(AppConfig(), SESSION_STORY_TYPE) ? nights.nights.value[0] ?? null : null, rateTime()), mapsLookup(isWidgetTypeOn(AppConfig(), SESSION_STORY_TYPE) ? nights.maps.value : []), valdoLookup(name => AppConfig().language === 'en' && knownItem('UNIQUE', name)), uniqueListLookup(loadUniques(), uniqueLevels()), gearLists(), skillLists(), keywordSearch(), tradeWordsLookup(statTradeIds, namedItem, appTradeUrl(getTradeEndpoint())), affixNames(), qualityLookup(POE1_QUALITY), regexWordsLookup('poe1'), dpsLookup, xpLookup('poe1'), priceHistoryLookup, compareItems, questItemLookup(AppConfig().language === 'en' ? questTables.poe1.value : null), keysLookup(setKeys), webLookup])

// "keys": the hotkeys you have set, as the Hotkeys page lists them.
function setKeys () {
  return hotkeyFields(AppConfig()).filter(f => !f.off && f.get()).map(f => ({
    label: f.label,
    group: f.group,
    keys: f.hold ? `${f.hold.get()} + ${f.get()!}` : f.get()!
  }))
}

// Kept apart from the prices, so switching a tool doesn't rebuild them.
const lookupTools = computed(() => new Set(wm.widgets.value.filter(w => isWidgetTypeOn(AppConfig(), w.wmType)).map(w => w.wmType)))
// Re-read every 30 s, so countdowns tick while the palette is open.
const lookupCtx = () => ({ ...lookupContext.value, tools: lookupTools.value, now: nowMinute.value })
function lookupCards (q: string): LookupCard[] {
  const ctx = lookupCtx()
  return lookups.value.flatMap(l => l(q, ctx))
}
// One section per card group, in the order they came; `only` keeps those
// groups, `skip` leaves them out.
function cardSections (cards: LookupCard[], only: string[] | null, skip: string[] = []) {
  const byGroup = new Map<string, Entry[]>()
  for (const card of cards) {
    if (only ? !only.includes(card.group) : skip.includes(card.group)) continue
    const list = byGroup.get(card.group) ?? []
    list.push({ kind: 'lookup', id: `l:${card.id}`, name: card.name, sub: card.sub, icon: card.icon, card })
    byGroup.set(card.group, list)
  }
  return [...byGroup].map(([label, entries]) => ({ label, entries }))
}
function act (action: LookupAction) {
  // An item card's trade link is empty without a league (lookups/types.ts CardItem).
  if ('url' in action && !action.url) toast('Pick a league in the settings first')
  else if ('url' in action) window.open(action.url)
  else if ('tool' in action) {
    const w = wm.widgets.value.find(w => w.wmType === action.tool)
    if (w) wm.show(w.wmId)
  } else if ('open' in action) {
    // The tool shows it; the palette steps aside. No window of that tool yet
    // (never placed): say so and stay open.
    if (!wm.widgets.value.some(w => w.wmType === action.open.tool)) {
      toast('Place that window from the dock first.', { ms: 2500 })
      return
    }
    savedOpenRequest.value = { ...action.open, at: Date.now() }
    wm.hide(props.config.wmId)
  } else if ('priceCheck' in action) {
    // As if the item was pasted; the palette steps aside for the check.
    askLookupAny()
    checkItemText(action.priceCheck)
    wm.hide(props.config.wmId)
  } else if ('checkItem' in action) {
    const { name, namespace } = action.checkItem
    const info = ITEM_BY_REF(namespace as BaseType['namespace'], name)?.[0]
    askLookupAny()
    // The palette steps aside once the check opens; one that can't be checked says so.
    openPriceCheck(refForNamespace(name, namespace), keyboardPoint(), info).then(ok => {
      if (ok) wm.hide(props.config.wmId)
      else toast("Can't price check this here: try the trade site")
    })
  } else if ('stash' in action) findInStash(action.stash)
  else if ('trade' in action) tradeBeast(action.trade)
  else if ('copy' in action) copyText(action.copy).then(ok => { if (ok) toast(`Copied ${action.copy}`, { ms: 1800 }) })
  else {
    // A card's number box: that card stays picked, whichever it is.
    const id = selected.value?.id
    if (!action.keep) showAnswer = true
    else if (action.search !== query.value) wantEntry = e => e.id === id
    query.value = action.search
    if (!action.keep) focusInput()
  }
}

// ---- "?": things to try ----
const helpOpen = computed(() => query.value.trim() === HELP_QUERY)
function toggleHelp () {
  query.value = helpOpen.value ? '' : HELP_QUERY
  focusInput()
}

// An example's real answer: "1 mirror in div" shows today's divines.
// The first answer in lookup order, as lookupCards would list it: stops at
// the lookup that answers (the calculator, first), so the empty box doesn't
// run every lookup for each example (Ctrl+Space's first open: 180 ms in
// PoE 1, 430 ms in PoE 2).
function liveAnswer (q: string): string | null {
  const ctx = lookupCtx()
  for (const l of lookups.value) {
    const card = l(q, ctx).find(c => c.group === 'Answer')
    if (card) return card.name
  }
  return null
}

// ---- results ----
const rawSections = computed<Array<{ label: string, entries: Entry[], capped?: boolean, note?: string }>>(() => {
  if (!open.value) return []
  // woke: PoE 2's examples come with its providers (poe2/examples.ts).
  const examples = () => isPoe2Data()
    ? cardSections(poe2Search.value ? exampleCards(liveAnswer, lookupTools.value, poe2Search.value.POE2_EXAMPLES) : [], null)
    : cardSections(exampleCards(liveAnswer, lookupTools.value), null)
  if (helpOpen.value) return examples()
  const items = snapshot.value?.items ?? []
  // Nothing typed yet: your recent lookups, then things to try.
  if (!queryOk.value) {
    const mine = lists()
    const savedList = mine.saved ?? []
    const isSaved = (l: SearchLine) => savedList.some(s => sameLine(s, l))
    const saved = savedList.map(l => lineEntry(l, items, true)).filter((e): e is Entry => e != null)
    const recent = [
      ...(mine.queries ?? []).map(q => ({ q })),
      ...(mine.recent ?? [])
    ].filter(l => !isSaved(l)).map(l => lineEntry(l, items, false)).filter((e): e is Entry => e != null)
    return [
      ...(saved.length ? [{ label: 'Saved', entries: saved }] : []),
      ...(recent.length ? [{ label: 'Recent', entries: recent }] : []),
      ...examples()
    ]
  }
  const q = query.value
  // woke: in PoE 2 its item cards (poe2/cards.ts) are the item rows, each with
  // its price block (cardGroup), so the price list doesn't list them twice.
  const priceRows = poe2() ? [] : items
  const groups = searchPrices(priceRows, q, { corrupted: corrupted.value })
  const priced = pricedNames.value
  // woke: PoE 2's item cards list every item, with more than this list says.
  const other = isPoe2Data() && poe2Search.value?.poe2ItemsListed() ? [] : searchNamed(gameItems().filter(i => !priced.has(i.refName)), q, i => i.name, 8)
    .map((info): ItemEntry => ({ kind: 'item', id: `i:${info.namespace}:${info.name}`, name: info.name, sub: itemSub(info), info }))
  // A base brings its uniques: "shagreen" lists Three-step Assault.
  const bases = basesWithUniques(q)
  const listed = new Set(groups.map(groupKey))
  const onBase = uniquePrices(priceRows, new Set(bases.flatMap(b => uniquesOnBase(b.refName))), { corrupted: corrupted.value })
    .filter(g => !listed.has(groupKey(g)))
  const shownBases = new Set(bases.map(b => b.refName))
  // Those with no price row still show, after the priced ones: a new league's
  // unpriced ones, and all of PoE 2's (Guy, 12 Dec: "Blood Price only showed
  // once I picked the base").
  const unpricedOnBase = otherUniquesOnBase(priceRows, bases)
    .filter(e => !other.some(o => o.id === e.id))
  const cards = lookupCards(q)
  const commands = searchNamed(commandEntries(), q, e => bestName([e.name, ...(e.aliases ?? [])], q))
  // A command and a setting row of the same name ("Check for updates"): the command does more.
  const commandNames = new Set(commands.map(c => c.name.toLowerCase()))
  const found = tuckUnderBases(bases, arrangeSections<Entry>(q, {
    answer: cardSections(cards, ['Answer']),
    items: [
      { label: 'Prices', entries: groups.map(priceEntry) as Entry[], capped: groups.length >= PRICE_GROUP_LIMIT },
      { label: bases.length === 1 ? `Uniques on ${bases[0].name}` : 'Uniques on these bases', entries: [...onBase.map(g => onBaseEntry(g, shownBases)), ...unpricedOnBase] as Entry[] },
      modSection(q, items, new Set([...listed, ...onBase.map(groupKey), ...other.map(e => e.id)])),
      { label: 'Other items', entries: other as Entry[] }
    ],
    cards: cardSections(cards, null, ['Answer', 'Search the web']),
    tools: searchNamed(toolEntries(), q, e => bestName([e.name, ...(e.aliases ?? [])], q)),
    rest: [
      { label: 'Do it now', entries: commands as Entry[] },
      { label: 'Settings', entries: settingEntries(q).filter(e => !commandNames.has(e.name.toLowerCase())) as Entry[] }
    ],
    web: cardSections(cards, ['Search the web'])
  }))
  // Nothing but the web rows: the name a letter or two away, picked, so
  // Enter opens what you meant (Guy's pick A, Ctrl+Space polish 19 Dec).
  if (found.every(s => s.label === WEB_GROUP)) {
    const near = closestEntry(q, items)
    if (near) return [{ label: CLOSEST_GROUP, entries: [near] }, ...found]
  }
  return found
})
// Every name the closest-name guess may land on: this game's items and prices.
function * allNames (items: readonly PriceItem[]) {
  for (const i of items) yield i.name
  for (const i of gameItems()) yield i.name
}
function closestEntry (q: string, items: readonly PriceItem[]): Entry | null {
  const name = closestName(allNames(items), q)
  if (!name) return null
  if (poe2()) {
    // woke: a PoE 2 item is its item card, as everywhere in the list.
    const card = lookupCards(name).find(c => c.item?.name === name || c.name === name)
    if (card) return { kind: 'lookup', id: `l:${card.id}`, name: card.name, sub: card.sub, icon: card.icon, card }
  } else {
    const group = searchPrices(items.filter(i => i.name === name), name, { limit: 1 })[0]
    if (group) return priceEntry(group)
  }
  const info = gameItems().find(i => i.name === name)
  return info ? { kind: 'item', id: `i:${info.namespace}:${info.name}`, name: info.name, sub: itemSub(info), info } : againEntry(name)
}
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
const sections = computed<Array<{ label: string, entries: Entry[], capped?: boolean, note?: string, more?: boolean, total?: number }>>(() => {
  const raw = rawSections.value
  // The empty box and "?" are short lists of their own.
  if (!queryOk.value || helpOpen.value) return raw
  // Each heading counts its group, folded rows too; a one-row guess needs no count.
  const counted = (label: string, n: number) => label === CLOSEST_GROUP ? undefined : n
  if (chip.value !== 'all') return raw.filter(s => chipOf(s.label) === chip.value).map(s => ({ ...s, total: counted(s.label, s.entries.length) }))
  const shaped = shapeSections(query.value, raw, props.config.groups, expanded.value)
  const out: Array<{ label: string, entries: Entry[], capped?: boolean, note?: string, more?: boolean, total?: number }> = shaped.sections.map(s => {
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

// Rows that weren't there a moment ago fade up into place as you type (pick C, 22 Dec).
// Rows Vue keeps stay still; a list just opened shows at once.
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

// Rolled uniques (jewels and the like) drop unidentified. poe.ninja's row is
// their price; a click checks the middle of the cheapest unidentified listings
// on trade, kept for a week (shared with every window). Never searched by itself.
const unidName = computed(() => {
  const e = selected.value
  const name = e?.kind === 'price' ? e.group.name : e?.kind === 'lookup' && e.card.id.startsWith('drop:') ? e.card.id.slice(5) : null
  return name && VARIABLE_ITEMS.has(name) ? name : null
})
const unidQuote = computed(() => {
  const league = leagues.selectedId.value
  return unidName.value && league ? tradePrices.get(league, unidName.value) : null
})
const unidTitle = computed(() => unidQuote.value
  ? `Middle of the cheapest 10 of ${unidQuote.value.listings} unidentified instant buyouts on trade.`
  : 'One trade search for unidentified copies.')
function lookUpUnid () {
  const league = leagues.selectedId.value
  const name = unidName.value
  // The queries use English names, which the regional trade sites won't match.
  if (poeWebApi() !== 'www.pathofexile.com') { toast('Needs the international trade site'); return }
  if (!name || !league || !divine.value) return
  tradePrices.ask(league, divine.value, name)
}
// A currency's round amounts in chaos and divines, under its prices.
function convOf (group: PriceGroup): Conversions | null {
  if (group.type !== 'Currency') return null
  const each = group.variants[0]?.chaos
  return each == null ? null : currencyConversions(group.name, each, divine.value, exaltChaos.value)
}
const convCols = (c: Conversions) => (c.rows[0].chaos != null ? 1 : 0) + (c.rows[0].div != null ? 1 : 0)
// woke: a PoE 2 item card's poe.ninja rows (a unique's one per base), for its
// price block: the same rows PoE 1's price list shows.
const cardGroup = computed<PriceGroup | null>(() => {
  const e = selected.value
  const item = e?.kind === 'lookup' && poe2() ? e.card.item : undefined
  if (!item) return null
  const unique = item.namespace === 'UNIQUE'
  const rows = (snapshot.value?.items ?? []).filter(i => i.name === item.name && /^Unique/.test(i.type) === unique)
  return searchPrices(rows, item.name, { limit: 1 })[0] ?? null
})
// Every unique on a selected base, priced ones priciest first, then the rest by name.
// A base with no price, or one poe.ninja prices as a base type (Spine Bow).
const baseUniques = computed(() => {
  const e = selected.value
  const base = e?.kind === 'item' && e.info.namespace === 'ITEM'
    ? e.info.refName
    : e?.kind === 'price' && e.group.type === 'BaseType' ? e.group.name : null
  const names = base ? uniquesOnBase(base) : undefined
  if (!names?.length) return null
  const items = snapshot.value?.items ?? []
  const shown = new Set([base!])
  const priced = uniquePrices(items, new Set(names), { limit: 100, corrupted: corrupted.value }).map(g => onBaseEntry(g, shown))
  // Only names with no price at all, Foulborn rows aside, say so.
  const has = new Set(uniquePrices(items, new Set(names), { limit: 1000 }).map(g => g.name))
  const unpriced = names.filter(n => !has.has(n))
    .map(n => {
      const info = ITEM_BY_REF('UNIQUE', n)?.[0]
      return { name: info?.name ?? n, refName: n, icon: info?.icon }
    })
    .sort((a, b) => a.name.localeCompare(b.name))
  return { priced, unpriced }
})
// A unique's mods, Foulborn kinds, Vestigial mod and base facts under its
// prices. The tooltip files load the first time a unique is picked.
const detailPack = shallowRef<Pick<TipPack, 'uniques' | 'vestigial' | 'bases' | 'drops'> | null>(null)
let detailLoading = false
let detailGen = 0
function orNull<T> (p: Promise<T>): Promise<T | null> {
  return p.catch(() => null)
}
function loadDetailPack () {
  // woke: unique details are PoE 1's.
  if (detailPack.value || detailLoading || isPoe2Data()) return
  detailLoading = true
  // A read started before a data update is dropped.
  const mine = detailGen
  Promise.all([orNull(loadTipUniques()), orNull(loadTipVestigial()), orNull(loadTipBases()), orNull(loadTipDrops())])
    .then(([uniques, vestigial, bases, drops]) => {
      // Without the unique file there's nothing to show: the next pick tries again.
      if (mine !== detailGen || !uniques) return
      detailPack.value = { uniques: uniques ?? undefined, vestigial: vestigial ?? undefined, bases: bases ?? undefined, drops: drops ?? undefined }
    })
    .finally(() => { if (mine === detailGen) detailLoading = false })
}
const pickedVariant = shallowRef<string | null>(null)
const pickedFoul = shallowRef<string | null>(null)
const detailName = computed(() => {
  const e = selected.value
  if (e?.kind === 'price') return nsOf(e.group.type) === 'UNIQUE' ? baseUniqueName(e.group.name) : null
  return e?.kind === 'item' && e.info.namespace === 'UNIQUE' ? e.info.refName : null
})
watch(detailName, (name) => {
  pickedVariant.value = null
  pickedFoul.value = null
  if (name) loadDetailPack()
})
const found = computed(() => {
  const name = detailName.value
  const pack = detailPack.value
  return name && pack ? uniqueDetails(name, pack.uniques, pack.vestigial) : null
})
// The variant the details show, when the unique has several: its price row lights up.
const shownVariant = computed(() => {
  const list = found.value?.variants ?? []
  if (list.length < 2) return null
  return list.find(v => v.name === pickedVariant.value)?.name ?? list[0].name ?? null
})
// poe.ninja adds the base to some variants: "4 Flasks, Heavy Belt" is our "4 Flasks".
const isVariantRow = (v: { variant?: string }, name: string) => v.variant === name || Boolean(v.variant?.startsWith(`${name}, `))
const details = computed(() => {
  const name = detailName.value
  const pack = detailPack.value
  const d = found.value
  if (!name || !pack || !d) return null
  const tip = pack.uniques?.[name]
  const row = tip?.v.find(r => r.n === shownVariant.value) ?? tip?.v[0]
  const base = tip?.b ?? ITEM_BY_REF('UNIQUE', name)?.[0]?.unique?.base
  const foulGroup = d.foulborn.length
    ? uniquePrices(snapshot.value?.items ?? [], new Set([name]), { limit: 10, corrupted: corrupted.value }).find(g => g.name === `Foulborn ${name}`) ?? null
    : null
  const sel = selected.value
  return {
    details: d,
    foulGroup,
    facts: base ? uniqueFacts(base, pack.bases?.[base], row?.l, ITEM_BY_REF('UNIQUE', name)?.[0]?.unique?.disenchantValue) : [],
    drop: dropOf(pack.drops, name),
    // Only a unique poe.ninja prices by variant can be missing the shown one.
    priced: shownVariant.value == null || sel?.kind !== 'price' ||
      !sel.group.variants.some(v => v.variant) ||
      sel.group.variants.some(v => isVariantRow(v, shownVariant.value!))
  }
})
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
    const trade = cardItem()!.trade
    if (!e.repeat) { if (trade) window.open(trade); else toast('Pick a league in the settings first') }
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

// From the keyboard there's no pointer: near the top of the window, as a paste opens it.
function keyboardPoint (): ScreenPoint {
  return { x: window.screenX + window.innerWidth / 2, y: window.screenY + 100 }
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
// A captured beast's type reads "Beast · Amphibian · Deep".
function kindLabel (type: string, name: string) {
  const kind = type === 'Beast' ? beastKindLabel(name) : undefined
  return kind ? `${typeLabel(type)} · ${kind}` : typeLabel(type)
}
const beastPrice = (name: string) => lookupContext.value.price(name)
// A beast's recipes, or for a spirit boss's unique the portal to its den.
const beastBox = computed(() => {
  const e = selected.value
  const data = bestiaryData.value
  if (!data) return null
  if (e?.kind === 'price' && e.group.type === 'Beast') {
    const recipes = recipesWith(data, e.group.name)
    if (!recipes.length) return null
    return {
      recipes,
      me: e.group.name,
      heading: `${BLOOD_ALTAR} · ${recipes.length} recipe${recipes.length > 1 ? 's' : ''}`,
      note: 'Since 3.30 a recipe needs only the beasts it names.'
    }
  }
  const unique = e?.kind === 'price' && nsOf(e.group.type) === 'UNIQUE'
    ? baseUniqueName(e.group.name)
    : e?.kind === 'item' && e.info.namespace === 'UNIQUE' ? e.info.refName : null
  const recipes = unique ? recipesMaking(data, unique) : []
  const den = recipes.length ? denOf(data, recipes[0]) : null
  if (!den) return null
  return { recipes, me: null, heading: 'From the Bestiary', note: `${den.boss} drops it in ${recipes[0].r.replace(/^to /, '')}, opened at the ${BLOOD_ALTAR}.` }
})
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
// Captured beasts list on trade by their name as the item type.
function tradeBeast (name: string) {
  const league = leagues.selectedId.value
  if (!league) {
    toast('Pick a league in the settings first')
    return
  }
  // The international site takes the English name, a regional one its own.
  const type = poeWebApi() === 'www.pathofexile.com' ? name : ITEM_BY_REF('CAPTURED_BEAST', name)?.[0]?.name ?? name
  window.open(tradeUrl(league, { type, status: priceCheckTradeStatus() }, getTradeEndpoint()))
}

// ---- recent lookups, saved with the window ----
// A Saved or Recent line as its row: a past search, or an item at today's
// prices (gone while prices load, or when it has none this league).
function lineEntry (line: SearchLine, items: readonly PriceItem[], saved: boolean): Entry | null {
  if ('q' in line) return { ...againEntry(line.q), line, saved }
  // woke: a PoE 2 item line is its item card (`type`: the card's namespace).
  if (poe2()) {
    const card = poe2Search.value ? lookupCards(line.name).find(c => c.item?.name === line.name && c.item.namespace === line.type) : undefined
    if (card) return { kind: 'lookup', id: `l:${card.id}`, name: card.name, sub: card.sub, icon: card.icon, card, line, saved }
    return saved ? { ...againEntry(line.name), id: `s:${line.type}:${line.name}`, line, saved } : null
  }
  const group = searchPrices(items.filter(i => i.type === line.type && i.name === line.name), line.name, { limit: 1 })[0]
  if (group) return { ...priceEntry(group), line, saved }
  // A saved item with no price yet (prices loading, none this league) stays
  // listed, so it can still be searched or removed.
  if (!saved) return null
  return { ...againEntry(line.name), id: `s:${line.type}:${line.name}`, sub: snapshot.value ? 'No price right now' : poe2() && poe2PriceState.value === 'stand-ins' ? NO_LEAGUE_PRICES : PRICES_LOADING, line, saved }
}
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
// Whether the list changed.
function remember (entry: Entry | null): boolean {
  // woke: a PoE 2 item card counts as an item, by its namespace and name.
  const item = entry?.kind === 'price'
    ? { type: entry.group.type, name: entry.group.name }
    : entry?.kind === 'lookup' && entry.card.item && poe2() ? { type: entry.card.item.namespace, name: entry.card.item.name } : null
  if (!item) return false
  const { type, name } = item
  const mine = lists()
  // A saved item stays under Saved: listing it in Recent too would only take a slot.
  if (mine.saved?.some(s => sameLine(s, { type, name }))) return false
  const head = mine.recent?.[0]
  if (head?.type === type && head.name === name) return false
  const rest = (mine.recent ?? []).filter(r => r.type !== type || r.name !== name)
  listsToWrite().recent = [{ type, name }, ...rest].slice(0, RECENT_MAX)
  return true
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
// What was typed, opened or not: a quick look is a search too.
function rememberQuery (text: string): boolean {
  const mine = lists()
  const saved = (mine.saved ?? []).flatMap(s => 'q' in s ? [s.q] : [])
  const list = addQuery(mine.queries, text, [HELP_QUERY, ...saved])
  if (list) listsToWrite().queries = list
  return list != null
}
function againEntry (q: string): ActionEntry {
  return {
    kind: 'again',
    id: `q:${q}`,
    name: q,
    sub: 'Search again',
    icon: 'fas fa-history',
    about: 'Puts this search back in the box.',
    verb: 'Search',
    action: () => { query.value = ownText = q; focusInput() }
  }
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
const tracker = computed(() => wm.widgets.value.find(w => w.wmType === MARKET_TRACKER_TYPE && isWidgetTypeOn(AppConfig(), w.wmType)) as MarketTrackerWidget | undefined)

// The Market Prices tab's range, as two more columns, when it's one this table
// doesn't already show (24h and 7d) and the app saved prices for it.
const extraRange = computed(() => {
  const r = rangeInfo(tracker.value?.priceRange)
  // woke: the saved series are PoE 1's (market/price-index.ts).
  return r.local && r.id !== '24h' && !poe2() ? r : null
})
const extraTitle = computed(() => extraRange.value ? `${extraRange.value.long}, from the prices this app saves about every 30 minutes (the Market window's range)` : undefined)
const extraPrices = shallowRef<Record<string, number>>({})
let extraSeq = 0
watch([() => selected.value?.kind === 'price' ? selected.value.group : null, extraRange, () => snapshot.value?.ts, leagues.selectedId], async ([group, r]) => {
  const mine = ++extraSeq
  const league = leagues.selectedId.value
  if (!group || !r || !league) { extraPrices.value = {}; return }
  try {
    const got = await savedPriceSeries(league, group.type, r.ms, [group.name])
    if (mine !== extraSeq) return
    const out: Record<string, number> = {}
    for (const [k, line] of Object.entries(got.rows)) if (line[0] != null && line[0] > 0) out[k] = line[0]
    extraPrices.value = out
  } catch {
    if (mine === extraSeq) extraPrices.value = {}
  }
}, { immediate: true })
function extraThen (v: PriceItem): number | null {
  return extraPrices.value[`${v.name}\u0000${v.variant}`] ?? null
}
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
  marketSearchRequest.value = name
  wm.show(w.wmId)
}

// ---- item actions ----
function nsOf (type: string): BaseType['namespace'] {
  return /^Unique/.test(type) ? 'UNIQUE' : /Gem/.test(type) ? 'GEM' : type === 'DivinationCard' ? 'DIVINATION_CARD' : 'ITEM'
}
// Craft on the picked item (pick 2 C): a base, Normal at item level 82, or a
// unique at typical rolls; its button shows the Craft key, which works here too.
const craftInfo = computed(() => {
  const e = selected.value
  if (e?.kind === 'price' || e?.kind === 'item') return infoFor(e)
  const card = e?.kind === 'lookup' ? e.card.item : null
  return card ? ITEM_BY_REF(card.namespace as BaseType['namespace'], card.name)?.[0] : undefined
})
const craftKind = computed(() => craftOn() && craftsEntry(craftInfo.value) ? (craftInfo.value!.namespace === 'UNIQUE' ? 'unique' : 'base') : null)
const craftKeyNow = computed(() => craftKind.value ? craftKey() : null)
async function craftSelected (at: ScreenPoint) {
  const info = craftInfo.value
  if (!info || !craftKind.value) return
  const text = await entryText(info)
  if (text) openCraft(text, at)
  else toast(`Craft can't open ${info.refName}`)
}

function infoFor (entry: PriceEntry | ItemEntry): BaseType | undefined {
  if (entry.kind === 'item') return entry.info
  // poe.ninja's names are the English ones, whatever the game's language.
  return ITEM_BY_REF(nsOf(entry.group.type), baseUniqueName(entry.group.name))?.[0]
}
// The item as the item menu names it: a poe.ninja row with its type.
function menuRef (entry: PriceEntry | ItemEntry) {
  return entry.kind === 'price' ? { name: entry.group.name, type: entry.group.type } : { name: entry.info.refName }
}
// A Viscera and the version its name says (Wickerman module on). Its copy is
// written in English, which only an English client's price check reads.
function visceraOf (entry: PriceEntry | ItemEntry) {
  if (!visceraTable.value || !isModuleOn(AppConfig(), 'wickerman') || AppConfig().language !== 'en') return null
  const name = entry.kind === 'price' ? entry.group.name : entry.info.refName
  const effect = entry.kind === 'price' && entry.group.variants.length === 1 ? entry.group.variants[0].variant : undefined
  return visceraByName(visceraTable.value, name, effect)
}
// Why an item row has no saved price, and what Enter does about it.
function noPriceNote (entry: ItemEntry) {
  const why = snapshot.value ? 'poe.ninja has no saved price for this.' : `${noPricesText.value}.`
  return canPriceCheck(entry) ? `${why} Price check looks up live listings.` : `${why} Trade site lists it.`
}
function canPriceCheck (entry: PriceEntry | ItemEntry) {
  // A Foulborn unique (its row, or a Foulborn kind picked under it): the item
  // data has none, so the price check would price the plain one. The trade site
  // searches Foulborn copies.
  const name = entry.kind === 'price' ? entry.group.name : entry.name
  if (isFoulborn(name) || (pickedFoul.value != null && detailName.value === baseUniqueName(name))) return false
  const info = infoFor(entry)
  return info?.namespace === 'UNIQUE' || visceraOf(entry) != null || canCheckByName(menuRef(entry), info)
}
function openLookup (entry: PriceEntry | ItemEntry, tab: LookupTab) {
  remember(entry)
  const info = infoFor(entry)
  if (!info) return
  lookupRequest.value = { item: info.namespace === 'UNIQUE' ? virtualUnique(info) : createVirtualItem({ rarity: ItemRarity.Normal, info }), tab }
}
async function priceCheck (entry: PriceEntry | ItemEntry, at: ScreenPoint) {
  remember(entry)
  // A Viscera: priced as a copy of that version, so its strip can switch versions.
  const viscera = visceraOf(entry)
  if (viscera) {
    // The name as listed: poe.ninja calls a pinnacle Uber version "Greater ...".
    const name = entry.kind === 'price' ? entry.group.name : entry.info.refName
    await openPriceCheck({ name, text: visceraItemText(viscera.v, viscera.tier, name) }, at)
    return
  }
  const info = infoFor(entry)
  if (info?.namespace !== 'UNIQUE') {
    // Gems, cards, currency, beasts: as the item menu's Price check does.
    await openPriceCheck(menuRef(entry), at, info)
    return
  }
  // Its mods as stat rows (English data only); one price row says which variant.
  // A Foulborn row is priced as its unique (the data has no Foulborn uniques).
  const variant = entry.kind === 'price' && entry.group.variants.length === 1 ? entry.group.variants[0].variant || undefined : undefined
  await openPriceCheck({ name: info.refName, rarity: 'unique', variant }, at, info)
}
function openTrade (entry: PriceEntry | ItemEntry) {
  remember(entry)
  const league = leagues.selectedId.value
  if (!league) {
    toast('Pick a league in the settings first')
    return
  }
  const info = infoFor(entry)
  const name = entry.kind === 'price' ? entry.group.name : entry.name
  // The item menu's query: a transfigured gem as its plain gem plus which one,
  // and a unique on several bases by name alone.
  const ns = info?.namespace ?? (entry.kind === 'price' ? nsOf(entry.group.type) : 'ITEM')
  const kind = ns === 'UNIQUE' ? 'unique' : ns === 'GEM' ? 'gem' : ns === 'DIVINATION_CARD' ? 'card' : 'item'
  // A Foulborn row, or a Foulborn kind picked under the unique: Foulborn
  // copies only. Any other unique: none of them.
  const foulborn = isFoulborn(name) || (pickedFoul.value != null && detailName.value === baseUniqueName(name))
  const q = tradeSearch({ name }, kind, info, AppConfig().language === 'en', foulborn)
  window.open(tradeUrl(league, { ...q, status: priceCheckTradeStatus(info) }, getTradeEndpoint()))
}
function findInStash (name: string) {
  Host.sendEvent({ name: 'CLIENT->MAIN::user-action', payload: { action: 'stash-search', text: JSON.stringify(name) } })
}
function copyName (name: string) {
  copyText(name).then(ok => { if (ok) toast(`Copied "${name}"`, { ms: 1800 }) })
}

function onPaste (e: ClipboardEvent) {
  const text = pastedItemText(e.clipboardData?.getData('text/plain') ?? '')
  if (text == null) return
  e.preventDefault()
  checkItemText(text)
}
function checkItemText (text: string) {
  Host.selfDispatch({
    name: 'MAIN->CLIENT::item-text',
    payload: { clipboard: text, position: { x: window.screenX + window.innerWidth / 2, y: window.screenY + 100 }, focusOverlay: true, target: 'price-check', live: true }
  })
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
// typing. It doesn't run out: it shows each time until × (Guy's tips review).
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
  // woke: the rest is PoE 1's data, for answers PoE 2 doesn't give. PoE 2's
  // providers load now, so the first search has them.
  if (isPoe2Data()) { loadPoe2Search(); return }
  whenIdle(loadCards)
  whenIdle(loadDrops)
  whenIdle(loadGems)
  whenIdle(loadCrafts)
  whenIdle(loadMapBonusLookup)
  whenIdle(loadBestiary)
  whenIdle(loadTree)
  whenIdle(loadVisceraTable)
  whenIdle(loadVaultTable)
  whenIdle(loadQuestTable)
  whenIdle(loadNetWorthGlance)
  whenIdle(loadSales)
  whenIdle(loadNights)
  whenIdle(loadZones)
  whenIdle(loadPantheon)
  whenIdle(loadBuildList)
}
function close () {
  forgetHeld()
  wm.hide(props.config.wmId)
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
const placeholder = computed(() => isPoe2Data() ? (poe2Search.value?.poe2Placeholder(opens.value) ?? 'Search items') : placeholderFor(opens.value))
watch(open, (now) => {
  if (now) opens.value++
  if (now) focusInput(true)
  else {
    openedByTyping.value = false
    const item = remember(queryOk.value ? selected.value : null)
    const searched = rememberQuery(ownText)
    // The overlay's own save has already run (it saves as the palette hides,
    // before this). Closing on blur or into a tool brings no later save, so
    // these could be lost to a restart or another window's save.
    if (item || searched) saveConfig()
  }
})

const dataNote = computed(() => {
  const snap = snapshot.value
  if (!snap) return priceState.value === 'loading' ? PRICES_LOADING : noPricesText.value
  return `poe.ninja · ${snap.league} · ${agoPhrase(snap.ts)}`
})
// The footer's dot (Guy's pick B, Ctrl+Space polish 19 Dec): pulsing while
// prices load, dim while fresh or aging, amber once 2 h old or when PoE 2's
// new league has only stand-ins. `none`: no saved prices and none loading.
const priceState = computed<'loading' | 'fresh' | 'aging' | 'stale' | 'stand-ins' | 'none'>(() => {
  const snap = snapshot.value
  if (snap) return freshness(snap.ts)
  if (poe2() && poe2PriceState.value === 'stand-ins') return 'stand-ins'
  return ninja.updatedAt.value == null ? 'loading' : 'none'
})
const statusTitle = computed(() => {
  const snap = snapshot.value
  if (!snap) return priceState.value === 'loading' ? 'Loading poe.ninja prices' : noPricesText.value
  const at = new Date(snap.ts).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short', hourCycle: 'h23' })
  return `poe.ninja prices for ${snap.league}, from ${at}${priceState.value === 'stale' ? '. Over 2 hours old.' : ''}`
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
/* "Can roll": a small framed die before the line (Guy's pick A, 19 Dec). */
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
