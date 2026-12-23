<template>
  <div :class="$style.wrap" class="w-scroll" :style="{ '--bar-h': `${barH}px` }" tabindex="-1" data-price-review @keydown.ctrl.z.exact.prevent.stop="undo">
    <div :class="$style.head">
      <span :class="$style.title">How your filter follows poe.ninja prices</span>
      <span v-if="modeSaved" class="w-dim text-xs" role="status" data-price-review-saved>Saved</span>
      <span class="grow" />
      <span class="w-dim text-xs w-num">
        <template v-if="updatedAt">prices from {{ agoPhrase(updatedAt) }}</template>
        <template v-else>waiting for prices</template>
      </span>
    </div>

    <!-- The three ways the filter follows prices, each saying what it does (Guy's pick layout=A, 2026-12-22). -->
    <div :class="$style.modes" role="radiogroup" aria-label="How prices update" data-goto-spot="price-review">
      <button v-for="o in MODES" :key="o.value" type="button" role="radio" :aria-checked="mode === o.value" :class="[$style.mode, { [$style.modeOn]: mode === o.value }]" class="w-focusable" :title="o.title" v-bind="o.attrs" @click="setMode(o.value)">
        <span :class="$style.modeName">{{ o.label }}</span>
        <span :class="$style.modeHint">{{ o.hint }}</span>
      </button>
    </div>

    <template v-if="mode !== 'off'">
      <div :ref="barRef" :class="$style.bar" data-price-review-bar>
        <!-- In a box of its own: a 16px box beside 24px buttons isn't a second line of buttons (layout gate). -->
        <span :class="$style.tickBox"><button type="button" role="checkbox" :class="[$style.tick, { [$style.ticked]: picks.all.value, [$style.mixed]: picks.some.value }]" :aria-checked="picks.some.value ? 'mixed' : picks.all.value" :disabled="!listed.length" aria-label="Tick every move listed" title="Tick all or none" data-price-review-tick-all @click="picks.allOrNone" /></span>
        <span class="text-sm"><b>{{ waiting.length || 'Nothing' }}</b> waiting for you<template v-if="picks.picked.value.length"> · <b>{{ picks.picked.value.length }}</b> ticked</template></span>
        <button v-if="listed.length" type="button" :class="$style.select" class="w-focusable text-xs" aria-haspopup="menu" title="Tick a whole list at once" data-price-review-select @click="selectMenu">Select <i class="fas fa-caret-down" /></button>
        <!-- A plain help icon, not another coin next to the tick boxes. -->
        <i v-if="listed.length" class="fas fa-question-circle" :class="$style.help" role="img" tabindex="0" :aria-label="helpPlain(TICK_HELP)" data-price-review-help
          @mouseenter="showTickHelp" @mouseleave="hideHelp(helpOwner)" @focus="showTickHelp" @blur="hideHelp(helpOwner)" />
        <span class="grow" />
        <WButton v-if="canUndo" size="sm" variant="ghost" icon="fas fa-undo" title="Undo your last answer (Ctrl + Z)" data-price-review-undo @click="undo">Undo</WButton>
        <WButton v-if="listed.length" size="sm" variant="primary" :disabled="!picks.picked.value.length" title="Move the ticked items to today's price" data-price-review-apply-picked @click="answer(picks.picked.value, 'apply')">Apply {{ picks.picked.value.length || '' }}</WButton>
      </div>

      <!-- One line: All, the 5 biggest sections, More for the rest (Guy's pick chips=A). -->
      <div v-if="cats.length > 1" :class="$style.chips" data-price-review-chips>
        <WChip clickable :active="cat == null" data-price-review-cat-all @click="cat = null">All {{ waiting.length }}</WChip>
        <WChip v-for="c in chips.line" :key="c.id" clickable :active="cat === c.id" :data-price-review-cat="c.id" @click="cat = cat === c.id ? null : c.id">{{ c.name }} {{ c.n }}</WChip>
        <WChip v-if="chips.more.length" clickable aria-haspopup="menu" data-price-review-more @click="moreMenu">More {{ chips.more.length }} <i class="fas fa-caret-down" /></WChip>
      </div>

      <div v-if="!waiting.length" :class="$style.note" class="text-sm w-dim">
        Nothing is waiting for you. A price that would change the step an item shows at shows up here, and the item stays where it is until you answer.
      </div>

      <!-- Each fold in its own box, so its header sticks under the bar only while its rows scroll by (Guy's pick head=A). -->
      <section v-for="g in groups" :key="g.id" :class="$style.group">
        <div :class="[$style.fold, $style.stick, { [$style.warnFold]: g.id === 'second' }]" role="button" tabindex="0" :aria-expanded="isOpen(g.id)" :data-price-review-fold="g.id" @click="toggle(g.id)" @keydown.enter.prevent="toggle(g.id)" @keydown.space.prevent="toggle(g.id)">
          <!-- The fold's own tick box: every row in it at once (Guy, 2026-12-15). -->
          <button type="button" role="checkbox" :class="[$style.tick, { [$style.ticked]: picks.stateOf(g.rows) === 'all', [$style.mixed]: picks.stateOf(g.rows) === 'some' }]" :aria-checked="picks.stateOf(g.rows) === 'some' ? 'mixed' : picks.stateOf(g.rows) === 'all'" :aria-label="`Tick every move in ${g.label}`" :title="`Tick or untick every move in ${g.label}`" data-price-review-fold-tick @click.stop="picks.toggleRows(g.rows)" @keydown.stop />
          <i class="fas text-xs" :class="isOpen(g.id) ? 'fa-chevron-down' : 'fa-chevron-right'" />
          <span>{{ g.label }}</span>
          <span :class="$style.count" data-price-review-count>{{ g.rows.length }}</span>
          <span class="text-xs w-dim w-trunc" :class="$style.hint">{{ g.hint }}</span>
          <span class="grow" />
          <!-- Every sure rise in one go: what Catch up did, next to the rows it applies (Guy's pick catch=A). -->
          <button v-if="g.id === 'up'" type="button" :class="$style.foldBtn" class="w-focusable" title="Move every rise in this list to today's price. Drops and doubtful prices stay for you." data-price-review-apply-all @click.stop="answer(g.rows, 'apply')">Apply all {{ g.rows.length }}</button>
          <button v-else type="button" :class="$style.link" class="w-focusable text-xs" title="Keep every item in this list where it is" data-price-review-keep-all @click.stop="answer(g.rows, 'keep')">Keep these</button>
        </div>
        <template v-if="isOpen(g.id)">
          <!-- One 32px line per move, every column on one grid (Guy's pick density=A). -->
          <div v-for="m in g.rows" :key="m.key" :class="[$style.move, { [$style.sel]: picks.isPicked(m) }]" data-price-review-row @contextmenu.prevent="menu($event, m)">
            <button type="button" role="checkbox" :class="[$style.tick, { [$style.ticked]: picks.isPicked(m) }]" :aria-checked="picks.isPicked(m)" :aria-label="`Tick ${m.name}`" @click="picks.click($event, shown.indexOf(m))" />
            <span :class="$style.nameCell">
              <WItemRow :item="tip(m)" :class="$style.moveItem">
                <span class="text-sm w-trunc" :class="{ 'w-rarity-unique': isUnique(m) }" data-price-review-name>{{ m.name }}</span>
                <!-- A unique base: the unique that sets its price (or the average it takes). -->
                <span v-if="topOf(m)?.avg" class="text-xs w-dim w-trunc" :class="$style.top" data-price-review-top>· average of {{ topOf(m)!.of }} uniques</span>
                <span v-else-if="topOf(m)" v-item-tip="{ name: topOf(m)!.name }" class="text-xs w-dim w-trunc" :class="$style.top" data-price-review-top>· {{ topOf(m)!.name }}</span>
              </WItemRow>
              <!-- Why it needs a second look, on hover (Guy's pick reason=B). -->
              <span v-if="g.id === 'second'" :class="$style.why" role="img" tabindex="0" :aria-label="helpPlain(whyHelp(m))" data-price-review-why
                @mouseenter="showWhy($event, m)" @mouseleave="hideHelp(helpOwner)" @focus="showWhy($event, m)" @blur="hideHelp(helpOwner)">!</span>
            </span>
            <span :class="$style.steps" data-price-review-steps>
              <StepTag :step="m.from" :cat="m.cat" :c="config.presets.currency" :conds="m.item?.conds" />
              <span class="w-faint">→</span>
              <StepTag :step="m.to" :cat="m.cat" :c="config.presets.currency" :conds="m.item?.conds" />
              <!-- Hover: the full drop labels, as they drop in game. -->
              <span :class="$style.full" data-price-review-full>
                <StepLabel :step="m.from" :name="m.name" :cat="m.cat" :c="config.presets.currency" :conds="m.item?.conds" />
                <span class="w-faint">→</span>
                <StepLabel :step="m.to" :name="m.name" :cat="m.cat" :c="config.presets.currency" :conds="m.item?.conds" />
              </span>
            </span>
            <span class="w-num text-sm" :class="$style.old" data-price-review-old><WPriceText :text="priceText(m.ref)" /></span>
            <span class="w-faint text-xs" :class="$style.arrow">→</span>
            <span class="w-num text-sm" :class="[$style.new, m.live > m.ref ? $style.up : $style.down]" data-price-review-new><WPriceText :text="priceText(m.live)" /></span>
            <span class="w-num text-xs" :class="[$style.pct, m.live > m.ref ? $style.pctUp : $style.pctDown]" :title="`${pctText(m)} on the price it counts at`" data-price-review-change>{{ changeText(m) }}</span>
            <svg v-if="trust(m).week.length" :class="$style.spark" viewBox="0 0 64 18" :aria-label="`${m.name}: poe.ninja's last 7 days`" data-price-review-week><title>{{ weekTitle(m) }}</title><polyline :points="sparkPoints(trust(m).week)" fill="none" :stroke="weekAgainst(m) ? 'var(--w-warn, #e8b46e)' : trendUp(m) ? 'var(--w-up)' : 'var(--w-down)'" stroke-width="1.5" /></svg>
            <span v-else class="text-xs" :class="$style.noWeek" title="poe.ninja has no 7-day line for it yet: a doubt sign of its own" data-price-review-no-week>no week</span>
            <span :class="$style.acts">
              <button type="button" class="w-icon-btn" :title="`Ask about ${m.name} again tomorrow, with the newer price`" :aria-label="`Ask about ${m.name} tomorrow`" data-price-review-later @click="answer([m], 'snooze')"><i class="fas fa-clock" /></button>
              <button type="button" class="w-icon-btn" :title="`Keep ${m.name} at ${stepName(m.from)}. It asks again if the price moves it to yet another step.`" :aria-label="`Keep ${m.name}`" data-price-review-keep @click="answer([m], 'keep')"><i class="fas fa-lock" /></button>
              <button type="button" class="w-icon-btn" :class="$style.apply" :title="`Move ${m.name} to ${stepName(m.to)}`" :aria-label="`Apply ${m.name}`" data-price-review-apply @click="answer([m], 'apply')"><i class="fas fa-check" /></button>
            </span>
          </div>
        </template>
      </section>

      <template v-if="snoozed.length">
        <div :class="$style.fold" role="button" tabindex="0" :aria-expanded="isOpen('later')" data-price-review-fold="later" @click="toggle('later')" @keydown.enter.prevent="toggle('later')" @keydown.space.prevent="toggle('later')">
          <i class="fas text-xs w-dim" :class="isOpen('later') ? 'fa-chevron-down' : 'fa-chevron-right'" />
          <span>Asking again later</span>
          <span class="text-xs w-dim">{{ snoozed.length }}</span>
        </div>
        <template v-if="isOpen('later')">
          <div v-for="m in snoozed" :key="m.key" :class="$style.row" data-price-review-snoozed>
            <span :class="$style.check" />
            <WItemRow :item="tip(m)" :class="$style.item"><span :class="$style.nameCol"><span class="text-sm w-trunc" :class="{ 'w-rarity-unique': isUnique(m) }">{{ m.name }}</span><span class="text-xs w-faint w-trunc">{{ catName(m.cat) }}</span></span></WItemRow>
            <span class="w-num text-sm" :class="$style.price"><WPriceText :text="priceText(m.ref)" /> <span class="w-faint">· now</span> <WPriceText :text="priceText(m.live)" /></span>
            <span class="text-xs w-dim">asks again {{ untilText(m.snoozed!) }}</span>
            <span class="grow" />
            <WButton size="sm" variant="ghost" :title="`Ask about ${m.name} now`" @click="answer([m], 'unkeep')">Ask now</WButton>
          </div>
        </template>
      </template>

      <template v-if="kept.length">
        <div :class="$style.fold" role="button" tabindex="0" :aria-expanded="isOpen('kept')" data-price-review-fold="kept" @click="toggle('kept')" @keydown.enter.prevent="toggle('kept')" @keydown.space.prevent="toggle('kept')">
          <i class="fas text-xs w-dim" :class="isOpen('kept') ? 'fa-chevron-down' : 'fa-chevron-right'" />
          <span>Kept by you</span>
          <span class="text-xs w-dim">{{ kept.length }}<template v-if="driftCount"> · {{ driftCount }} far from the market</template></span>
        </div>
        <template v-if="isOpen('kept')">
          <div v-for="m in kept" :key="m.key" :class="$style.row" data-price-review-kept>
            <span :class="$style.check" />
            <WItemRow :item="tip(m)" :class="$style.item">
              <span :class="$style.nameCol">
                <span class="text-sm w-trunc" :class="{ 'w-rarity-unique': isUnique(m) }">{{ m.name }}</span>
                <WPriceText class="text-xs w-faint w-trunc" :text="`kept${m.keptAt != null ? ` ${daysAgo(m.keptAt)}` : ''} at ${priceText(m.ref)} · market now ${priceText(m.live)}`" />
              </span>
            </WItemRow>
            <span v-item-tip="tip(m)" :class="$style.looks"><StepLabel :step="m.from" :name="m.name" :cat="m.cat" :c="config.presets.currency" :conds="m.item?.conds" /></span>
            <span v-if="keptDrift(m) != null" :class="$style.doubt" class="text-xs" :title="`Still shows as ${stepName(m.from)}, priced at ${driftText(keptDrift(m)!)}. Let it move to follow the market.`" data-price-review-drift>{{ stepName(m.from) }} at {{ driftText(keptDrift(m)!) }}</span>
            <span class="grow" />
            <WButton size="sm" variant="ghost" icon="fas fa-unlock" :title="`Ask about ${m.name} again`" @click="answer([m], 'unkeep')">Let it move</WButton>
          </div>
        </template>
      </template>
    </template>

    <!-- Moving soon: past the step's line, moves by itself once the price holds (Guy's pick layout=A). -->
    <!-- Kept after Apply all empties it, for its Undo. -->
    <template v-if="soon.length || canUndoSoon">
      <div :class="$style.fold" role="button" tabindex="0" :aria-expanded="isOpen('soon')" data-price-soon-fold @click="toggle('soon')" @keydown.enter.prevent="toggle('soon')" @keydown.space.prevent="toggle('soon')">
        <i class="fas text-xs" :class="isOpen('soon') ? 'fa-chevron-down' : 'fa-chevron-right'" />
        <span>Moving soon</span>
        <template v-if="soon.length">
          <span :class="$style.count">{{ soon.length }}</span>
          <span class="text-xs w-dim w-trunc" :class="$style.hint">moves by itself if the price holds</span>
        </template>
        <span v-else class="text-xs w-dim w-trunc" :class="$style.hint">all applied</span>
        <span class="grow" />
        <button v-if="canUndoSoon" type="button" :class="$style.link" class="w-focusable text-xs" title="Undo your last Apply now (Ctrl + Z)" data-price-soon-undo @click.stop="undo" @keydown.stop><i class="fas fa-undo" /> Undo</button>
        <button v-if="soon.length" type="button" :class="$style.foldBtn" class="w-focusable" title="Move every item here to today's price now" data-price-soon-apply-all @click.stop="applySoon(soon)" @keydown.stop>Apply all {{ soon.length }} now</button>
      </div>
      <template v-if="isOpen('soon') && soon.length">
        <div :class="[$style.logRow, $style.colHead]" class="text-xs" data-price-soon-head>
          <template v-for="c in SOON_COLS" :key="c.key"><span v-if="c.key === 'when'" class="w-dim">7 days</span><button type="button" class="w-focusable" :class="[$style.colBtn, $style[c.align]]" :title="`Sort by ${c.label.toLowerCase()}; click again to turn it round`" :aria-sort="sortBy.key !== c.key ? 'none' : (c.key === 'name' || c.key === 'when') !== sortBy.back ? 'ascending' : 'descending'" :data-price-soon-sort="c.key" @click="sortOn(c.key)">{{ c.label }} <i v-if="sortIcon(c.key)" class="fas" :class="sortIcon(c.key)" /></button></template>
          <span />
        </div>
        <div v-for="m in soon" :key="m.key" :class="$style.logRow" data-price-soon-row :data-price-soon-name="m.name" :data-price-soon-doubt="m.doubt ? '' : undefined">
          <WItemRow :item="soonTip(m)" :class="$style.moveItem"><span class="text-sm w-trunc" :class="{ 'w-rarity-unique': m.item?.type === 'uniques' }">{{ m.name }}</span></WItemRow>
          <span :class="$style.steps"><StepTag :step="m.from" :cat="m.cat" :c="config.presets.currency" :conds="m.item?.conds" /><span class="w-faint">→</span><StepTag :step="m.to" :cat="m.cat" :c="config.presets.currency" :conds="m.item?.conds" /></span>
          <span class="w-num text-sm" :class="$style.logPrice"><WPriceText :text="priceText(m.ref)" /> <span class="w-faint">→</span> <WPriceText :class="m.to > m.from ? $style.up : $style.down" :text="priceText(m.live)" /></span>
          <svg v-if="rowWeek(m).length" :class="$style.wide" viewBox="0 0 200 18" preserveAspectRatio="none" :aria-label="`${m.name}: poe.ninja's last 7 days`" data-price-row-week><title>poe.ninja, last 7 days</title><polyline :points="sparkPoints(rowWeek(m), 200, 18)" fill="none" :stroke="weekUp(rowWeek(m)) ? 'var(--w-up)' : 'var(--w-down)'" stroke-width="1.5" vector-effect="non-scaling-stroke" /></svg><span v-else />
          <span class="text-xs w-num" :class="$style.soonAt" :title="`Moves ${untilText(m.at)} if poe.ninja's price stays past the step's line${m.doubt ? ' (3 days: few listings or a 10x rise)' : ''}`">{{ inText(m.at) }}</span>
          <button type="button" class="w-icon-btn" :class="$style.apply" :title="`Move ${m.name} to ${stepName(m.to)} now`" :aria-label="`Apply ${m.name} now`" data-price-soon-apply @click="applySoon([m])"><i class="fas fa-check" /></button>
        </div>
      </template>
    </template>

    <!-- Recent moves by day: counts from a small index; a day's moves load when opened (Guy's picks layout=A, log=A, back=A). -->
    <div :class="$style.logHead" class="text-sm" data-goto-spot="price-log">Recent moves</div>
    <div v-if="!days.length" :class="$style.note" class="text-sm w-dim" data-price-log-empty>
      No moves logged yet. From now on, each item that moves to another step by its price, and each one you keep, is listed here by day.
    </div>
    <template v-for="d in days" :key="d.day">
      <div :class="$style.fold" role="button" tabindex="0" :aria-expanded="!!openDays[d.day]" :data-price-log-day="d.day" @click="toggleDay(d.day)" @keydown.enter.prevent="toggleDay(d.day)" @keydown.space.prevent="toggleDay(d.day)">
        <i class="fas text-xs" :class="openDays[d.day] ? 'fa-chevron-down' : 'fa-chevron-right'" />
        <span>{{ dayLabel(d.day) }}</span>
        <span class="text-xs w-dim" :class="$style.hint" data-price-log-count>
          <template v-if="d.count[0]"><span :class="$style.up">{{ d.count[0] }} up</span></template><template v-if="d.count[0] && d.count[1]"> · </template><template v-if="d.count[1]"><span :class="$style.down">{{ d.count[1] }} down</span></template><template v-if="d.count[2]">{{ d.count[0] || d.count[1] ? ' · ' : '' }}{{ d.count[2] }} kept</template>
        </span>
      </div>
      <template v-if="openDays[d.day]">
        <div v-if="!dayRows[d.day]" :class="$style.note" class="text-xs w-dim">Loading...</div>
        <div v-for="(m, i) in dayRows[d.day] ?? []" :key="`${m.k}|${m.at}|${i}`" :class="[$style.logRow, { [$style.keptRow]: m.w === 'kept' }]" data-price-log-row>
          <WItemRow :item="logTip(m)" :class="$style.moveItem"><span class="text-sm w-trunc" :class="{ 'w-rarity-unique': lootItems.get(m.k)?.type === 'uniques' }">{{ m.n }}</span></WItemRow>
          <span :class="$style.steps">
            <StepTag :step="m.f" :cat="m.c" :c="config.presets.currency" />
            <template v-if="m.w === 'kept'"><span class="text-xs w-dim">stayed</span></template>
            <template v-else><span class="w-faint">→</span><StepTag :step="m.t" :cat="m.c" :c="config.presets.currency" /></template>
          </span>
          <span class="w-num text-sm" :class="$style.logPrice"><WPriceText :text="priceText(m.a)" /> <span class="w-faint">→</span> <WPriceText :class="m.t > m.f ? $style.up : $style.down" :text="priceText(m.b)" /></span>
          <svg v-if="logWeek(m).length" :class="$style.wide" viewBox="0 0 200 18" preserveAspectRatio="none" :aria-label="`${m.n}: poe.ninja's last 7 days`" data-price-row-week><title>poe.ninja, last 7 days</title><polyline :points="sparkPoints(logWeek(m), 200, 18)" fill="none" :stroke="weekUp(logWeek(m)) ? 'var(--w-up)' : 'var(--w-down)'" stroke-width="1.5" vector-effect="non-scaling-stroke" /></svg><span v-else />
          <span class="text-xs" :class="[$style.who, { [$style.whoYou]: m.w !== 'auto' }]" :title="timeText(m.at)" data-price-log-who>{{ WHO[m.w] }}</span>
        </div>
      </template>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed, h, onBeforeUnmount, reactive, ref, useCssModule, watch } from 'vue'
import type { FunctionalComponent } from 'vue'
import { WButton, WChip, WItemRow, WPriceText, agoPhrase, openMenu, vItemTip } from '../ui'
import { helpPlain, hideHelp, showHelp } from '../ui/help-tip'
import { nowMinute } from '../ui/format'
import { usePoeninja } from '@/web/background/Prices'
import { saveConfigQuietly } from '@/web/Config'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import { holdKey } from './step-hold'
import type { PriceReview, ReviewAnswer, StepMove } from './step-hold'
import { dayOf } from './move-log'
import type { DayCount, LoggedMove } from './move-log'
import { ALL_CATEGORIES, currencyFullLook } from './currency-weights'
import { CSTEP_NAMES } from './currency-settings'
import type { CStep, CurrencySettings } from './currency-settings'
import type { FilterCondition } from './parse'
import { lootDivine, lootPriceDiv } from './loot-game'
import { lootTipRef } from './base-tip'
import { usePicks } from './picks'
import { lootNinjaFind } from './ninja-find'
import LabelPreview from './LabelPreview.vue'
import { readableTag } from './step-tag'
import { startsTicked, weekRunsAgainst, byJump, byWorth, changeText, chipLine, topUniqueOf, daysAgo, doubtWhy, driftText, isUp, keptDrift, moveTrust, movePct, ninjaRowOf, sparkPoints } from './price-review'
import type { MoveTrust, NinjaFind } from './price-review'

const props = defineProps<{ store: LootFilterStore, config: LootFilterWidget }>()

const MODES = [
  { value: 'off', label: 'Automatic', hint: 'Moves an item once its new price has held a day.', title: 'Prices move items by themselves once past the step\'s line for a day (3 days for a doubtful price)', attrs: { 'data-price-review-mode': 'off' } },
  { value: 'drops', label: 'Ask about drops', hint: 'Rises move by themselves. Drops wait for you.', title: 'Rises move by themselves; drops wait here for Apply, Keep or Tomorrow', attrs: { 'data-price-review-mode': 'drops' } },
  { value: 'all', label: 'Ask about every move', hint: 'Nothing moves until you Apply it.', title: 'Every move waits here for Apply, Keep or Tomorrow', attrs: { 'data-price-review-mode': 'all' } }
]
const mode = computed(() => props.config.presets.currency.review === 'drops' ? 'drops' : props.config.presets.currency.review === true ? 'all' : 'off')
function setMode (v: string) {
  if (v === mode.value) return
  props.store.setPriceMode(v === 'all' ? true : v === 'drops' ? 'drops' : false)
  // On disk now, not when the overlay closes: "Saved" is true whatever happens next.
  saveConfigQuietly()
  modeSaved.value = true
}
// Said once you've changed it, while the tab is open.
const modeSaved = ref(false)
const updatedAt = computed(() => props.store.prices.updatedAt?.value ?? null)

// What poe.ninja says about each move: its week, and whether to doubt it.
const ninja = usePoeninja()
const find: NinjaFind = lootNinjaFind(ninja)
// Read once per item and price; reading updatedAt starts a fresh cache
// whenever poe.ninja's prices change.
const trustCache = computed(() => ninja.updatedAt.value != null ? new Map<string, MoveTrust>() : new Map<string, MoveTrust>())
function trust (m: PriceReview): MoveTrust {
  const cache = trustCache.value
  const id = `${m.key}|${m.live}`
  let t = cache.get(id)
  if (!t) { t = moveTrust(m, find); cache.set(id, t) }
  return t
}

const waiting = computed(() => props.store.priceReview.value.filter(m => !m.kept && m.snoozed == null))
const kept = computed(() => props.store.priceReview.value.filter(m => m.kept).sort(byWorth))
const snoozed = computed(() => props.store.priceReview.value.filter(m => !m.kept && m.snoozed != null).sort(byWorth))
// Needs a second look (Guy's picks, 2026-12-15): a 10x rise, or a new price
// on few listings or with a fake-price sign. A 10x drop to a well-traded
// price is a plain drop (doubt=A). Never ticked by default.
const isDoubt = (m: PriceReview) => m.doubt === true || trust(m).why != null
const driftCount = computed(() => kept.value.filter(m => keptDrift(m) != null).length)

// Section chips: narrow the list to one section.
const cat = ref<string | null>(null)
const cats = computed(() => {
  const n = new Map<string, number>()
  for (const m of waiting.value) n.set(m.cat, (n.get(m.cat) ?? 0) + 1)
  return [...n].map(([id, count]) => ({ id, name: catName(id), n: count })).sort((a, b) => b.n - a.n)
})
// A section whose last move you answered leaves the chips: back to All, so
// the All chip lights again (the list already shows everything).
// (Read off `waiting`: the chips' names come from further down.)
watch(waiting, w => { if (cat.value != null && !w.some(m => m.cat === cat.value)) cat.value = null })
const chips = computed(() => chipLine(cats.value, cat.value))
function moreMenu (e: MouseEvent) {
  const el = e.currentTarget as HTMLElement
  const r = el.getBoundingClientRect()
  openMenu({ x: r.left, y: r.bottom, from: el }, chips.value.more.map(c => ({ label: `${c.name} · ${c.n}`, action: () => { cat.value = c.id } })))
}
const inCat = computed(() => cat.value == null || !cats.value.some(c => c.id === cat.value) ? waiting.value : waiting.value.filter(m => m.cat === cat.value))

// Needs a second look first, then Going up, then Going down (a drop can
// hide an item: the one to read), each by steps jumped, then price (Guy's
// pick group=A).
const groups = computed(() => {
  const second = inCat.value.filter(isDoubt).sort(byJump)
  const sure = inCat.value.filter(m => !isDoubt(m))
  const up = sure.filter(isUp).sort(byJump)
  const down = sure.filter(m => !isUp(m)).sort(byJump)
  return [
    ...(second.length ? [{ id: 'second', label: 'Needs a second look', hint: 'few listings or a 10x rise: never moves by itself', rows: second }] : []),
    ...(up.length ? [{ id: 'up', label: 'Going up', hint: 'biggest step jump first', rows: up }] : []),
    ...(down.length ? [{ id: 'down', label: 'Going down', hint: 'read these: a drop can hide an item', rows: down }] : [])
  ]
})
const folds = reactive<Record<string, boolean>>({ second: true, up: true, down: true, later: false, kept: true, soon: true })

// Moving soon: what moves next first.
// Biggest step first (Tink down to Hidden, the higher of the two ends), then by price (Guy 2026-12-22).
const bigFirst = (a: { from: number, to: number, live: number }, b: { from: number, to: number, live: number }) => Math.max(b.from, b.to) - Math.max(a.from, a.to) || b.live - a.live
// Column headers sort the list; a second click on the same one turns it round.
type SortKey = 'step' | 'name' | 'price' | 'when'
const SORTS: Record<SortKey, (a: StepMove, b: StepMove) => number> = {
  step: bigFirst,
  name: (a, b) => a.name.localeCompare(b.name),
  price: (a, b) => b.live - a.live,
  when: (a, b) => a.at - b.at
}
const sortBy = ref<{ key: SortKey, back: boolean }>({ key: 'step', back: false })
const SOON_COLS: Array<{ key: SortKey, label: string, align: 'left' | 'mid' | 'right' }> = [
  { key: 'name', label: 'Item', align: 'left' }, { key: 'step', label: 'Step', align: 'mid' }, { key: 'price', label: 'Price', align: 'right' }, { key: 'when', label: 'Moves', align: 'right' }
]
function sortOn (key: SortKey) { sortBy.value = { key, back: sortBy.value.key === key ? !sortBy.value.back : false } }
const sortIcon = (key: SortKey) => sortBy.value.key !== key ? '' : sortBy.value.back ? 'fa-caret-up' : 'fa-caret-down'
const soon = computed(() => {
  const by = SORTS[sortBy.value.key]
  const list = [...props.store.priceSoon.value].sort((a, b) => by(a, b) || bigFirst(a, b))
  return sortBy.value.back ? list.reverse() : list
})
const soonTips = computed(() => {
  const breakdown = props.store.prices.breakdown.value
  const min = props.config.safetyNet.minChaos
  return new Map(props.store.priceSoon.value.map(m => [m.key, m.item ? lootTipRef(m.item, breakdown, min) : { name: m.name }]))
})
const soonTip = (m: StepMove) => soonTips.value.get(m.key) ?? { name: m.name }
// "in 21 h", "in 40 min".
// Ticks once a minute while the tab is open.
const clock = ref(Date.now())
const clockTimer = setInterval(() => { clock.value = Date.now() }, 60_000)
onBeforeUnmount(() => { clearInterval(clockTimer) })
function inText (at: number) {
  const ms = Math.max(0, at - clock.value)
  return ms < 3_600_000 ? `in ${Math.max(1, Math.round(ms / 60_000))} min` : `in ${Math.round(ms / 3_600_000)} h`
}

// Recent moves, by day. The index lists the days; a day's file is read when
// you open it.
const log = props.store.moveLog
const league = computed(() => props.store.stepHold.value?.league ?? null)
const days = computed<Array<{ day: string, count: DayCount }>>(() => log.daysOf(league.value))
const openDays = ref<Record<string, boolean>>({})
const dayRows = ref<Record<string, LoggedMove[] | undefined>>({})
let openedToday = ''
// Another league: its own days, nothing open but its today.
watch(league, () => { openDays.value = {}; dayRows.value = {}; openedToday = '' })
async function readDay (day: string) {
  const at = league.value
  if (!at) return
  const rows = await log.loadDay(at, day)
  if (league.value === at) dayRows.value[day] = rows
}
function toggleDay (day: string) {
  openDays.value[day] = !openDays.value[day]
  if (openDays.value[day]) readDay(day).catch(() => {})
}
// Today opens by itself, also once its first move comes in while the tab is
// open; an open day reads again when new moves come in.
watch(days, list => {
  const today = dayOf(Date.now())
  if (openedToday !== today && list.some(d => d.day === today)) { openedToday = today; openDays.value[today] = true }
  for (const d of list) if (openDays.value[d.day]) readDay(d.day).catch(() => {})
}, { immediate: true })
log.loadIndex().catch(() => {})
const WHO: Record<LoggedMove['w'], string> = { auto: 'by itself', you: 'you applied', kept: 'you kept it' }
// The Loot tab's row of a logged item, found by its hold key like its 7-day
// line (a unique base's uniques, a gem's level); else its name.
function logTip (m: LoggedMove) {
  const item = lootItems.value.get(m.k)
  return item ? lootTipRef(item, props.store.prices.breakdown.value, props.config.safetyNet.minChaos) : { name: m.n }
}
function dayLabel (day: string) {
  const today = dayOf(nowMinute.value)
  if (day === today) return 'Today'
  const [y, mo, d] = day.split('-').map(Number)
  // By the calendar: a day the clocks change is 23 or 25 hours long.
  if (dayOf(new Date(y, mo - 1, d + 1).getTime()) === today) return 'Yesterday'
  return new Date(y, mo - 1, d).toLocaleDateString('en-GB', { weekday: 'short', day: 'numeric', month: 'short' })
}
const timeText = (at: number) => new Date(at).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit' })
const isOpen = (id: string) => folds[id] !== false
const toggle = (id: string) => { folds[id] = !isOpen(id) }
// Every row listed, folded or not: what the ticked count, Apply and a fold's
// own tick box all count (a folded list's ticked rows still apply, as its
// header's box shows). Shift + Click counts over the rows on screen.
const listed = computed(() => groups.value.flatMap(g => g.rows))
const shown = computed(() => groups.value.flatMap(g => isOpen(g.id) ? g.rows : []))
const picks = usePicks(() => listed.value, m => m.key, m => startsTicked(m, isDoubt(m)), () => shown.value)

function answer (list: readonly PriceReview[], how: ReviewAnswer) {
  if (!list.length) return
  picks.forget([...list])
  props.store.answerPrices(list.map(m => ({ key: m.key, live: m.live })), how)
}
// Moving soon, applied before its price has held (Guy 2026-12-22).
function applySoon (list: readonly StepMove[]) {
  if (list.length) props.store.answerPrices(list.map(m => ({ key: m.key, live: m.live })), 'apply', true)
}
// Apply all leaves out prices that need a second look, as Review does.
const canUndo = computed(() => props.store.canUndoPrices.value)
const canUndoSoon = computed(() => props.store.canUndoSoon.value)
function undo () { props.store.undoPrices() }

// A row's menu: its own answers, and with two or more ticked, the same for
// every ticked row (bulk Tomorrow and Keep left the bar, pick head=A).
function menu (e: MouseEvent, m: PriceReview) {
  const ticked = picks.picked.value
  openMenu(e, [
    { label: `Apply: ${stepName(m.to)} at ${priceText(m.live)}`, icon: 'fas fa-check', action: () => { answer([m], 'apply') } },
    { label: `Keep it at ${stepName(m.from)}`, icon: 'fas fa-lock', action: () => { answer([m], 'keep') } },
    { label: 'Ask me tomorrow', icon: 'fas fa-clock', action: () => { answer([m], 'snooze') } },
    ...(ticked.length > 1
      ? [
          { separator: true as const, heading: `${ticked.length} ticked` },
          { label: `Apply ${ticked.length}`, icon: 'fas fa-check', action: () => { answer(ticked, 'apply') } },
          { label: `Keep ${ticked.length} where they are`, icon: 'fas fa-lock', action: () => { answer(ticked, 'keep') } },
          { label: `Ask about ${ticked.length} tomorrow`, icon: 'fas fa-clock', action: () => { answer(ticked, 'snooze') } }
        ]
      : [])
  ])
}

// Select ▾: tick a whole list (pick head=A), counted over every row listed.
function selectMenu (e: MouseEvent) {
  const el = e.currentTarget as HTMLElement
  const r = el.getBoundingClientRect()
  const n = (want: (m: PriceReview) => boolean) => listed.value.filter(want).length
  const lists: Array<[string, string, (m: PriceReview) => boolean]> = [
    ['Going up', 'fas fa-arrow-up', m => !isDoubt(m) && isUp(m)],
    ['Going down', 'fas fa-arrow-down', m => !isDoubt(m) && !isUp(m)],
    ['Needs a second look', 'fas fa-search', isDoubt]
  ]
  openMenu({ x: r.left, y: r.bottom, from: el }, [
    { label: `All · ${listed.value.length}`, icon: 'fas fa-check-double', action: () => { picks.where(() => true) } },
    { label: 'None', icon: 'far fa-square', action: () => { picks.where(() => false) } },
    ...lists.filter(([, , want]) => n(want)).map(([label, icon, want]) => ({ label: `${label} · ${n(want)}`, icon, action: () => { picks.where(want) } }))
  ])
}
// The bar's help, on a plain icon (a WInfo draws the game's coin there).
const helpOwner = {}
function showTickHelp (e: Event) { showHelp(helpOwner, e.currentTarget as HTMLElement, TICK_HELP) }
onBeforeUnmount(() => { hideHelp(helpOwner); ro?.disconnect() })
// The fold headers stick under the bar, whatever its height (it wraps when narrow).
const barH = ref(0)
let ro: ResizeObserver | null = null
let barEl: HTMLElement | null = null
function barRef (el: unknown) {
  if (el === barEl) return
  ro?.disconnect()
  ro = null
  barEl = el instanceof HTMLElement ? el : null
  if (!barEl) return
  const at = barEl
  ro = new ResizeObserver(() => { barH.value = at.offsetHeight })
  ro.observe(at)
}
const TICK_HELP = 'Tick moves, then Apply.\n- [[Shift + Click]] a box to tick every row between it and the last one you clicked.\n- The box on each list header ticks every row in that list.\n- Doubtful rows and rows that would hide an item start unticked.\n- Right-click a ticked row to keep the ticked ones or ask about them tomorrow.'

// One tooltip per row, made once per build rather than on every tick.
const tips = computed(() => {
  const breakdown = props.store.prices.breakdown.value
  const min = props.config.safetyNet.minChaos
  return new Map(props.store.priceReview.value.map(m => [m.key, m.item ? lootTipRef(m.item, breakdown, min) : { name: m.name }]))
})
const tip = (m: PriceReview) => tips.value.get(m.key) ?? { name: m.name }
// A unique base drops in unique colour; its name says so (Guy 2026-12-15).
const isUnique = (m: PriceReview) => m.item?.type === 'uniques'
const topOf = (m: PriceReview) => topUniqueOf(m.item)
const catName = (id: string) => ALL_CATEGORIES.find(x => x.id === id)?.name ?? id
const stepName = (s: number) => CSTEP_NAMES[s] ?? 'Hidden'
// Each price in its own unit: divines once it's worth one, with the live rate
// (Guy's pick unit=A).
const divine = computed(() => lootDivine(props.store.prices.divine?.value))
const priceText = (v: number) => lootPriceDiv(v, divine.value)
// Why a price needs a second look, on the row's ! (Guy's pick reason=B):
// "3 listings on poe.ninja", and the price it had.
function whyHelp (m: PriceReview): string {
  let row = null
  try { row = ninjaRowOf(m, find) } catch {}
  return `**${doubtWhy(m, row, trust(m).doubt)}** on poe.ninja\n\nWas ${priceText(m.ref)} in your filter.`
}
function showWhy (e: Event, m: PriceReview) { showHelp(helpOwner, e.currentTarget as HTMLElement, whyHelp(m)) }
const pctText = (m: PriceReview) => { const p = movePct(m); return `${p > 0 ? '+' : ''}${p}%` }
function weekTitle (m: PriceReview) {
  const t = trust(m)
  const w = t.week
  const line = `poe.ninja, last 7 days${t.weekOf ? ` of ${t.weekOf}, its top unique` : ''}: ${priceText(w[0])} to ${priceText(w[w.length - 1])}`
  if (!weekAgainst(m)) return line
  return `${line}\n${isUp(m) ? 'Higher than your filter\'s price, but falling this week' : 'Lower than your filter\'s price, but rising this week'}: Tomorrow asks again with a newer price.`
}
// The line's colour is the week's own way (a top unique's week can differ).
const trendUp = (m: PriceReview) => { const w = trust(m).week; return w[w.length - 1] >= w[0] }
// The week runs against the move (risen since your filter saved it, but
// falling this week, or the other way): drawn amber, and the hover says so.
// Layout B (Guy's pick, 22 Dec): each Moving soon and log row draws poe.ninja's
// 7 days in the room between its price and its time.
const rowWeek = (m: Pick<PriceReview, 'key' | 'name' | 'cat' | 'ref' | 'live' | 'from' | 'to' | 'item'>) => trust(m as PriceReview).week
// A log row's item, looked up on the Loot tab by its hold key (a unique base
// needs it to find its line; Guy picked Fix, 23 Dec). Built only once a day
// is open. An item the Loot tab no longer has draws no line, not a guess.
const lootItems = computed(() => new Map(props.store.currencyItems.value.map(it => [holdKey(it), it])))
const NO_WEEK: number[] = []
const logWeek = (m: LoggedMove) => { const item = lootItems.value.get(m.k); return item ? rowWeek({ key: m.k, name: m.n, cat: m.c, ref: m.a, live: m.b, from: m.f, to: m.t, item }) : NO_WEEK }
const weekUp = (w: readonly number[]) => w[w.length - 1] >= w[0]
const weekAgainst = (m: PriceReview) => weekRunsAgainst(trust(m).week, m)
function untilText (at: number) {
  return new Date(at).toLocaleString('en-US', { weekday: 'short', hour: 'numeric', minute: '2-digit' })
}

// A step as a small label in its real drop look at full strength, named by
// the step (Small, Normal, Decent, Big, Tink), not the item: the same width on
// every row (Guy's picks label=A, 2026-12-15, twice). Hidden: a dashed box.
const style = useCssModule()
const StepTag: FunctionalComponent<{ step: number, cat: string, c: CurrencySettings, conds?: readonly FilterCondition[] }> = (p) => {
  if (!(p.step > 0)) return h('span', { 'class': [style.tag, style.tagHidden], 'data-price-review-step': 'Hidden' }, 'Hidden')
  const look = currencyFullLook(p.step as CStep, p.cat, p.c, { conds: p.conds })
  return h('span', {
    'class': style.tag,
    'data-price-review-step': stepName(p.step),
    'style': readableTag(look)
  }, stepName(p.step))
}

// The drop label of a step, the way the filter draws it (Hidden: a plain
// word). Drawn at 70%, but never under the app's smallest text (11px, the
// game's 18 at full size: LabelPreview's sizing).
const StepLabel: FunctionalComponent<{ step: number, name: string, cat: string, c: CurrencySettings, conds?: readonly FilterCondition[] }> = (p) => {
  if (!(p.step > 0)) return h('span', { class: 'text-xs w-dim', title: 'Hidden at this step' }, 'Hidden')
  const look = currencyFullLook(p.step as CStep, p.cat, p.c, { conds: p.conds })
  const px = 11 + ((look.fontSize ?? 32) - 18) * 0.28
  return h(LabelPreview, { text: p.name, actions: [], styleOverride: look, visibility: 'Show', extras: false, scale: Math.max(0.7, 11.05 / px) })
}
</script>

<style module>
.wrap {
  max-height: min(36rem, calc(70vh / var(--w-ui-scale, 1)));
  flex: 1 1 auto;
  min-height: 0;
  padding: 6px 0 10px;
  display: flex;
  flex-direction: column;
  outline: none;
}
.head {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 4px var(--w-pad) 8px;
  border-bottom: 1px solid var(--w-line-soft);
}
.bar {
  position: sticky;
  top: 0;
  z-index: 2;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 10px;
  padding: 6px var(--w-pad);
  background: var(--w-panel-3);
  border-bottom: 1px solid var(--w-line-strong);
}
.link {
  background: none;
  border: 0;
  padding: 0;
  color: var(--w-accent);
  cursor: pointer;
  text-align: left;
}
.link:hover { text-decoration: underline; }
.select {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 1px 8px;
  border: 1px solid var(--w-line-strong);
  border-radius: 2px;
  background: none;
  color: var(--w-accent);
  cursor: pointer;
  white-space: nowrap;
}
.select:hover { border-color: var(--w-accent); }
/* A plain help icon (Guy 2026-12-15: not another coin by the tick boxes). */
.help {
  color: var(--w-dim);
  font-size: calc(15px * var(--w-text-scale, 1));
  cursor: help;
  outline: none;
}
.help:hover, .help:focus-visible { color: var(--w-accent); }
/* One line of chips: All, the 5 biggest, More (Guy's pick chips=A). */
.chips {
  /* Its own height: in the tab's column it would squash (overflow hidden lets it shrink). */
  flex: none;
  display: flex;
  flex-wrap: nowrap;
  gap: 4px;
  padding: 6px var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
  overflow: hidden;
}
.chips > * { flex: none; }
.note { padding: 8px var(--w-pad); }
/* Fold headers: gold 16px small caps with a count badge (Guy's pick head=A). */
.fold {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 6px var(--w-pad);
  background: linear-gradient(var(--w-panel-3), var(--w-panel-3)), var(--w-panel-solid-base);
  border-top: 1px solid var(--w-line-strong);
  border-bottom: 1px solid var(--w-line-strong);
  font-family: FontinSmallCaps, Georgia, serif;
  font-size: calc(16px * var(--w-text-scale, 1));
  color: var(--w-gold-hi);
  cursor: pointer;
  user-select: none;
  min-width: 0;
}
.warnFold { color: var(--w-warn, #e8b46e); }
/* Stays under the bar while its fold's rows scroll by. */
.stick {
  position: sticky;
  top: var(--bar-h, 0px);
  z-index: 1;
  box-shadow: 0 3px 8px rgba(0, 0, 0, 0.6);
}
.group { position: relative; }
.count {
  font-family: var(--w-body);
  font-size: calc(12px * var(--w-text-scale, 1));
  line-height: calc(17px * var(--w-text-scale, 1));
  padding: 0 7px;
  border-radius: 9px;
  color: var(--w-panel-solid-base);
  background: var(--w-gold);
  font-variant-numeric: tabular-nums;
}
.warnFold .count { background: var(--w-warn, #e8b46e); }
.hint { font-family: var(--w-body); min-width: 0; }
.foldBtn {
  flex: none;
  padding: 1px 12px;
  border: 1px solid var(--w-frame-hi);
  border-radius: 2px;
  background: none;
  color: var(--w-gold-hi);
  font-family: FontinSmallCaps, Georgia, serif;
  font-size: calc(13px * var(--w-text-scale, 1));
  white-space: nowrap;
  cursor: pointer;
}
.foldBtn:hover { border-color: var(--w-accent); color: var(--w-accent); }
.row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 3px var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
  min-width: 0;
}
/* A waiting move: one 32px line, every column on one grid (Guy's pick
   density=A): tick, art and name with its !, labels, old → new, change,
   week, buttons. */
.move {
  position: relative;
  display: grid;
  grid-template-columns:
    calc(16px * var(--w-text-scale, 1)) minmax(0, 1fr) calc(150px * var(--w-text-scale, 1))
    calc(72px * var(--w-text-scale, 1)) 14px calc(72px * var(--w-text-scale, 1))
    calc(62px * var(--w-text-scale, 1)) 56px auto;
  align-items: center;
  column-gap: 8px;
  min-height: calc(32px * var(--w-text-scale, 1));
  padding: 0 var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
  min-width: 0;
}
/* Ticked: a gold box with a check, a faint gold row, a gold left edge (Guy's pick tick=A). */
.sel {
  background: color-mix(in srgb, var(--w-accent) 10%, transparent);
  box-shadow: inset 3px 0 0 var(--w-accent);
}
.tick {
  flex: none;
  width: calc(16px * var(--w-text-scale, 1));
  height: calc(16px * var(--w-text-scale, 1));
  padding: 0;
  border: 1px solid var(--w-line-strong);
  border-radius: 2px;
  background: transparent center / 80% no-repeat;
  cursor: pointer;
}
.tickBox { display: inline-flex; align-items: center; }
.tick:hover:not(:disabled) { border-color: var(--w-accent); }
.tick:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 1px; }
.tick:disabled { opacity: 0.45; cursor: default; }
.ticked {
  border-color: var(--w-accent);
  background-color: var(--w-accent);
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 12 12'%3E%3Cpath d='M2 6.5l2.6 2.6L10 3.4' fill='none' stroke='%231a1209' stroke-width='2.2'/%3E%3C/svg%3E");
}
.mixed {
  border-color: var(--w-accent);
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 12 12'%3E%3Cpath d='M3 6h6' stroke='%23e3b75f' stroke-width='2.2'/%3E%3C/svg%3E");
}
.nameCell {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}
/* The name block takes only its text, so the ! sits right after the name
   (a WItemRow is 100% wide). */
.nameCell > .moveItem { width: auto; flex: 0 1 auto; }
.top { flex: 0 1000 auto; min-width: 0; }
.moveItem {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  /* Art at 24px, full colour. */
  --w-icon-sm: 24px;
}
.moveItem :global(.w-game-icon) { opacity: 1; filter: none; }
/* Why a row needs a second look: hover the ! (Guy's pick reason=B). */
.why {
  flex: none;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: calc(16px * var(--w-text-scale, 1));
  height: calc(16px * var(--w-text-scale, 1));
  border: 1px solid var(--w-warn, #e8b46e);
  border-radius: 50%;
  color: var(--w-warn, #e8b46e);
  font-size: var(--w-fs-xs);
  font-weight: 700;
  cursor: help;
  outline: none;
}
.why:hover, .why:focus-visible { background: color-mix(in srgb, var(--w-warn, #e8b46e) 20%, transparent); }
.steps {
  position: relative;
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto minmax(0, 1fr);
  align-items: center;
  gap: 4px;
}
/* The step's look at full strength, 13px small caps, named by the step:
   the same width on every row (Guy's pick label=A). */
.tag {
  display: block;
  padding: 0 3px;
  border: 1px solid transparent;
  font-family: FontinSmallCaps, Georgia, serif;
  font-size: calc(13px * var(--w-text-scale, 1));
  line-height: calc(18px * var(--w-text-scale, 1));
  text-align: center;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  text-shadow: none;
}
.tagHidden { color: var(--w-dim); background: transparent; border: 1px dashed var(--w-line-strong); }
/* Hovering the step labels shows the full drop labels with the name. */
.full {
  display: none;
  position: absolute;
  left: 0;
  bottom: calc(100% + 4px);
  z-index: 3;
  align-items: center;
  gap: 6px;
  padding: 5px 8px;
  white-space: nowrap;
  background: var(--w-panel-3);
  border: 1px solid var(--w-line-strong);
  box-shadow: 0 4px 14px #000;
  pointer-events: none;
}
.steps:hover .full { display: flex; }
.old { text-align: right; white-space: nowrap; }
.arrow { text-align: center; }
.new { white-space: nowrap; }
.noWeek { width: 56px; text-align: center; color: var(--w-faint); }
.check {
  width: 14px;
  flex: none;
}
.item {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 1 1 12rem;
  min-width: 0;
}
.nameCol {
  display: flex;
  flex-direction: column;
  min-width: 0;
  line-height: 1.2;
}
.price { flex: 0 0 auto; white-space: nowrap; }
.pct {
  justify-self: center;
  text-align: center;
  padding: 0 6px;
  border-radius: 2px;
  white-space: nowrap;
}
.pctUp { color: var(--w-up); background: color-mix(in srgb, var(--w-up) 12%, transparent); }
.pctDown { color: var(--w-down); background: color-mix(in srgb, var(--w-down) 12%, transparent); }
.spark { width: 56px; height: 18px; flex: none; }
.doubt {
  justify-self: start;
  white-space: nowrap;
  color: var(--w-warn, #e8b46e);
  border: 1px solid color-mix(in srgb, var(--w-warn, #e8b46e) 45%, transparent);
  padding: 0 5px;
  border-radius: 2px;
}
.looks {
  flex: 0 1 auto;
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  overflow: hidden;
}
.acts {
  flex: none;
  display: flex;
  gap: 2px;
}
.apply { color: var(--w-accent); }
.up { color: var(--w-up); }
.down { color: var(--w-down); }
.title {
  font-family: FontinSmallCaps, Georgia, serif;
  font-size: calc(15px * var(--w-text-scale, 1));
  color: var(--w-gold);
}
/* The three ways prices update, side by side, the picked one lit (Guy's pick layout=A). */
.modes {
  flex: none;
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 6px;
  padding: 8px var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
}
.mode {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 5px 8px;
  text-align: left;
  border: 1px solid var(--w-line-strong);
  border-radius: 2px;
  background: var(--w-chip-ground, transparent);
  color: var(--w-text);
  cursor: pointer;
  min-width: 0;
}
.mode:hover { border-color: var(--w-frame-hi, var(--w-accent)); }
.modeOn { border-color: var(--w-accent); background: var(--w-chip-on, color-mix(in srgb, var(--w-accent) 12%, transparent)); }
.modeName {
  font-family: FontinSmallCaps, Georgia, serif;
  font-size: calc(14px * var(--w-text-scale, 1));
  color: var(--w-gold);
}
.modeOn .modeName { color: var(--w-gold-hi); }
.modeHint { font-size: calc(11px * var(--w-text-scale, 1)); color: var(--w-dim); line-height: 1.3; }
.logHead {
  padding: 10px var(--w-pad) 4px;
  font-family: FontinSmallCaps, Georgia, serif;
  font-size: calc(15px * var(--w-text-scale, 1));
  color: var(--w-gold);
}
/* A logged or coming move: name, step labels, old → new, who or when. */
.wide { width: 100%; height: calc(16px * var(--w-text-scale, 1)); }
.colHead { min-height: calc(22px * var(--w-text-scale, 1)); color: var(--w-text-dim); }
.colBtn { background: none; border: 0; padding: 0; color: inherit; cursor: pointer; font: inherit; }
.colBtn:hover { color: var(--w-accent); }
.left { text-align: left; }
.mid { text-align: center; }
.right { text-align: right; }
.logRow {
  display: grid;
  grid-template-columns: minmax(0, calc(300px * var(--w-text-scale, 1))) calc(150px * var(--w-text-scale, 1)) calc(150px * var(--w-text-scale, 1)) minmax(calc(48px * var(--w-text-scale, 1)), 1fr) calc(76px * var(--w-text-scale, 1)) calc(24px * var(--w-text-scale, 1));
  align-items: center;
  column-gap: 8px;
  min-height: calc(28px * var(--w-text-scale, 1));
  padding: 0 var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
  min-width: 0;
}
.logPrice { text-align: right; white-space: nowrap; }
.soonAt { text-align: right; color: var(--w-warn, #e8b46e); white-space: nowrap; }
.who { text-align: right; color: var(--w-dim); white-space: nowrap; }
.whoYou { color: var(--w-accent); }
.keptRow { opacity: 0.8; }
</style>
