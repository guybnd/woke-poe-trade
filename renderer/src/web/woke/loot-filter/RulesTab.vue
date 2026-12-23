<template>
  <div ref="root" :class="$style.rulesPage">
    <LookStrip v-if="store.doc.value" :store="store" :config="config" />
  <div :class="$style.layout">
    <!-- groups -->
    <div :class="$style.tree">
      <div class="flex items-center gap-2" :class="$style.rulesHead">
        <span class="w-group-label">Your rules</span>
        <span class="grow" />
        <WButton size="sm" variant="ghost" icon="fas fa-plus" title="Make a rule from any conditions, above NeverSink's" @click="newOwnRule">New rule</WButton>
      </div>
      <WListItem v-if="config.rules.length" :active="selType === RULE_TYPE" @select="selectRules()">
        <span class="flex justify-between gap-2 w-full min-w-0">
          <span class="w-trunc">Rules you made</span>
          <span class="w-faint text-xs w-num">{{ config.rules.length }}</span>
        </span>
      </WListItem>
      <RuleNav ref="ruleNav" :class="$style.ruleNav" :tree="navTree" :sel-type="selType" :config="config" :changed-in="changedIn" :name-of="shortName"
        @select="selectGroup" @group-menu="groupMenu" />
    </div>

    <!-- tiers -->
    <div :class="$style.mid" class="w-scroll">
      <template v-if="selType === RULE_TYPE">
        <div class="flex items-center gap-2" :class="$style.groupHead">
          <span :class="$style.groupTitle">Rules you made</span>
          <span class="w-faint text-xs">top of the filter, first one wins</span>
        </div>
        <button v-for="r in config.rules" :key="r.id" class="w-focusable" :class="[$style.tierRow, { [$style.active]: r.id === editingRuleId, [$style.off]: !r.on || ruleProblem(r, ruleNames, kinds) }]"
          @click="editingRuleId = r.id" @contextmenu="ruleMenu($event, r)">
          <span :class="$style.tierName" :title="r.name">{{ r.name }}</span>
          <LabelPreview :text="r.conditions.find(c => c.key === 'BaseType')?.values[0] ?? r.name" :style-override="r.patch" :visibility="r.visibility" style="max-width: 100%; overflow: hidden;" />
          <span :class="$style.bases" class="w-trunc">
            <span v-if="ruleProblem(r, ruleNames, kinds)" style="color: var(--w-warn);">{{ ruleProblem(r, ruleNames, kinds) }}</span>
            <template v-else>{{ r.on ? '' : 'off · ' }}{{ ruleSummary(r, kinds) }}</template>
          </span>
        </button>
      </template>

      <template v-else-if="group">
        <div class="flex items-center gap-2" :class="$style.groupHead">
          <span :class="$style.groupTitle" class="w-trunc">{{ groupName(group.type) }}</span>
          <span class="w-faint text-xs">{{ group.tiers.length }} tiers · {{ group.blockCount }} rules</span>
          <span class="grow" />
          <WButton v-if="!isOwnGroup" size="sm" variant="ghost" @click="toggleGroup">{{ groupHiddenByMe ? 'Show group again' : 'Hide whole group' }}</WButton>
        </div>
        <StackScale v-if="ladder" :ladder="ladder" :colour-of="stackColour" :name-of="stackTierName" @preview="previewStack" @commit="setStack" />
        <div v-if="stuckTiers.length" class="text-xs" style="color: var(--w-warn);">{{ stuckTiers.join(', ') }} can't catch anything: a tier above takes those stacks first.</div>
        <template v-if="isSwitchGroup">
          <div class="text-xs w-dim">Each rule here only hides things. Turn one on and what it catches stops showing.</div>
          <div v-for="t in group.tiers" :key="t.tier" :class="[$style.switchRow, { [$style.active]: t.tier === selTier }]" @click="pickRow([t])">
            <WToggle :model-value="!t.disabled" :aria-label="tierName(firstLive(t))" @click.stop @update:model-value="setRuleOn(t, $event)" />
            <span class="flex flex-col" style="min-width: 0;">
              <span>{{ tierName(firstLive(t)) }}<span v-if="tierChanged(t.tier)" :class="$style.edited" title="You changed this">edited</span></span>
              <span class="w-faint text-xs w-trunc" :title="rowTitle(t)">{{ rowConditions(t) || rowTitle(t).split('\n').join(' · ') }}</span>
            </span>
          </div>
        </template>
        <template v-else>
        <ClusterPriceBand v-if="selType === CLUSTER_GROUP && store.doc.value" :doc="store.doc.value" :settings="config.presets.clusterPrices" :prices="clusterPricesFor(store.prices.currentLeague.value)"
          :updated-at="clusterPrices?.ts ?? null" :error="clusterPricesError" @open-rule="emit('open-rule', CLUSTER_PRICE_TYPE, $event)" />
        <div v-if="lad.marks.length" :class="$style.marks">
          <div class="text-xs"><span style="font-weight: 600;">Marks</span> <span class="w-dim">paint on top of a tier's look. They never show or hide anything.</span></div>
          <div class="flex flex-wrap gap-1">
            <button v-for="m in lad.marks" :key="m.key" type="button" class="w-focusable" :class="[$style.mark, { [$style.active]: m.tiers.some(t => t.tier === selTier), [$style.hiddenRow]: m.off }]"
              :title="m.tiers.map(t => `${tierName(firstLive(t))}${t.disabled ? ' (off)' : ''}`).join(' · ')" :data-tiers="m.tiers.map(t => t.tier).join(' ')" @click="pickRow(m.tiers)" @contextmenu="tierMenu($event, m.tiers[0])">
              <span :class="$style.markSwatch" :style="markSwatch(m.look)" />
              <span class="flex flex-col" style="min-width: 0; text-align: left;">
                <span>{{ markName(m.look) }}<span v-if="m.tiers.some(t => tierChanged(t.tier))" :class="$style.edited" title="You changed this mark">edited</span></span>
                <span class="w-faint text-xs">{{ markWhen(lad.axis, m) }}</span>
              </span>
            </button>
          </div>
        </div>
        <div v-if="lad.axis && !isOwnGroup && showFromList.tiers.length > 1" class="flex items-center gap-2" :class="$style.showFrom">
          <span>Show from</span>
          <WSelect :model-value="String(showFromList.at ?? 'mixed')" :options="showFromOptions" aria-label="Lowest tier to show" style="max-width: 11rem;" @update:model-value="setShowFrom" />
          <span class="w-faint text-xs">{{ showFromList.at == null ? 'some tiers in between are hidden' : 'every tier below hides' }}</span>
        </div>
        <div v-if="lad.rows.length" :class="$style.key" class="text-xs">
          <span>After each label:</span>
          <span><span :class="$style.keyBeam" /> beam</span>
          <span><span :class="$style.keyIcon">&#9733;</span> map icon</span>
          <span><i class="fas fa-volume-up" aria-hidden="true" /> 2 sound and its number</span>
          <span><span :class="$style.edited">edited</span> you changed it</span>
        </div>
        <div v-if="lad.rows.length" :class="[$style.ladderHead, { [$style.numbersMode]: !lad.axis && hasNumbers, [$style.ladderStack]: hasStacks }]">
          <span>{{ lad.axis ? axisName(lad.axis) : 'Rule' }}</span><span v-if="hasStacks">Stack</span><span>Looks like</span><span>{{ lad.axis || hasNumbers ? 'Also needs' : 'Catches' }}</span><span style="text-align: right;">Shown</span>
        </div>
        <template v-for="(r, i) in lad.rows" :key="r.tiers[0].tier">
          <div v-if="lad.cut === i" :class="$style.cut"><span />Hidden below this line<span /></div>
          <div v-if="r.section && r.section !== lad.rows[i - 1]?.section" v-item-tip="itemRefFromName(r.section)" :class="$style.sectionHead">{{ r.section }}</div>
          <div class="w-focusable" role="button" tabindex="0" :class="[$style.ladderRow, { [$style.numbersMode]: !lad.axis && hasNumbers, [$style.ladderStack]: hasStacks, [$style.active]: r.tiers.some(t => t.tier === selTier), [$style.off]: r.tiers.every(t => t.disabled), [$style.hiddenRow]: !r.shown, [$style.dropOk]: dragOver === r.tiers[0].tier }]"
            :data-tiers="r.tiers.map(t => t.tier).join(' ')" @click="pickRow(r.tiers)" @contextmenu="tierMenu($event, r.tiers[0])" @keydown.enter.self="pickRow(r.tiers)" @keydown.space.self.prevent="pickRow(r.tiers)"
            @dragover="r.tiers.length === 1 && onDragOver(r.tiers[0], $event)" @dragleave="dragOver = dragOver === r.tiers[0].tier ? null : dragOver" @drop="r.tiers.length === 1 && onDrop(r.tiers[0], $event)">
            <span :class="$style.tierName" :title="r.tiers.map(t => tierName(firstLive(t))).join(' · ')">
              <span v-if="!lad.axis && hasNumbers" :class="$style.rowHead" style="white-space: normal;">
                <NumberLine v-if="numbersEditable(r.tiers[0])" :conditions="firstLive(r.tiers[0]).conditions" :disabled="r.tiers[0].disabled" :name="tierName(firstLive(r.tiers[0]))" @set="(k, b, v) => setNumber(r.tiers[0], k, b, v)" />
                <template v-else>{{ catchAllText(lad, r) }}</template>
                <span v-if="r.tiers.some(t => tierChanged(t.tier))" :class="$style.edited" title="You changed this tier">edited</span>
              </span>
              <span v-else :class="$style.rowHead">{{ lad.axis ? rangeText(lad.axis, r.range) : tierName(firstLive(r.tiers[0])) }}<span v-if="r.tiers.some(t => tierChanged(t.tier))" :class="$style.edited" title="You changed this tier">edited</span></span>
              <span v-if="!lad.axis && hasNumbers" class="w-faint text-xs w-trunc">{{ tierName(firstLive(r.tiers[0])) }}</span>
              <span v-if="lad.axis && r.tiers.length > 1" class="w-faint text-xs w-trunc">{{ r.tiers.length }} tiers, same look</span>
              <span v-else-if="lad.axis && sameRangeRows.has(rangeText(lad.axis, r.range))" class="w-faint text-xs w-trunc">{{ tierName(firstLive(r.tiers[0])) }}</span>
            </span>
            <span v-if="hasStacks" :class="$style.stack">
              <template v-if="r.tiers.length === 1 && tierStack(r.tiers[0]) != null && !r.tiers[0].disabled">
                &ge; <input class="w-input" type="number" min="1" :max="STACK_MAX" :class="$style.stackInput" :value="stackSizeOf(r.tiers[0])" :aria-label="`Stack size for ${stackTierName(r.tiers[0].tier)}`"
                  @click.stop @input="onStackInput(r.tiers[0], $event)" @change="onStackChange(r.tiers[0], $event)" @blur="dropStackDraft(r.tiers[0].tier)" @keydown.enter="($event.target as HTMLInputElement).blur()" @keydown.esc="cancelStack(r.tiers[0], $event)">
              </template>
              <span v-else-if="ladder?.floor === r.tiers[0].tier" class="w-faint">smaller</span>
            </span>
            <LabelPreview :text="r.tiers[0].bases[0] ?? previewName(store.doc.value, r.tiers[0])" :actions="firstLive(r.tiers[0]).actions" :style-override="r.markLook" :visibility="r.tiers[0].disabled ? 'Hide' : r.tiers[0].visibility" style="max-width: 100%; overflow: hidden;" />
            <span :class="$style.icons" :title="rowTitle(r.tiers[0])">
              <template v-if="rowBases(r.tiers).length">
                <template v-for="b in rowBases(r.tiers).slice(0, 6)" :key="b"><img v-if="baseIcon(b)" v-item-tip="baseTip(b)" :src="baseIcon(b)!" :class="$style.rowArt" alt=""></template>
                <span class="w-dim text-xs w-trunc">{{ basesText(rowBases(r.tiers)) }}</span>
              </template>
              <span v-else class="w-dim text-xs w-trunc">{{ rowConditions(r.tiers[0]) }}</span>
              <span v-if="r.maybeMarks.length" :class="$style.maybe" :title="r.maybeMarks.map(m => `${markName(m.look)}: ${markWhen(lad.axis, m)}`).join(' · ')">
                <span v-for="m in r.maybeMarks" :key="m.key" :class="$style.markSwatch" :style="markSwatch(m.look)" />sometimes
              </span>
            </span>
            <span v-if="r.tiers.every(t => t.disabled) && r.tiers.every(emptied)" class="w-chip" :class="$style.shownBtn" :title="offWhy(config, selType, r.tiers[0])">Off</span>
            <button v-else-if="r.tiers.every(t => t.disabled)" type="button" class="w-chip w-focusable" :class="[$style.shownBtn, $style.turnOn]" :title="`${offWhy(config, selType, r.tiers[0])}. Click to turn it on.`" @click.stop="setRowOn(r.tiers)">Turn on</button>
            <button v-else type="button" class="w-chip w-focusable" :class="[$style.shownBtn, { on: r.shown }]" :title="r.shown ? 'Hide in game' : 'Show in game'" @click.stop="setRowShown(r.tiers, !r.shown)">{{ r.shown ? 'Shown' : 'Hidden' }}</button>
          </div>
        </template>
        <template v-if="lad.specials.length || subGroups.length">
          <div class="text-xs" :class="$style.specialHead"><span style="font-weight: 600;">Special rules</span> <span class="w-dim">{{ lad.axis ? `win over the ${axisName(lad.axis)} order` : 'that sit with this group' }}</span></div>
          <div :class="$style.specials">
            <button v-for="t in lad.specials" :key="t.tier" type="button" class="w-focusable" :class="[$style.special, { [$style.active]: t.tier === selTier, [$style.hiddenRow]: t.disabled || t.visibility === 'Hide', [$style.dropOk]: dragOver === t.tier }]" :data-tiers="t.tier" :title="rowTitle(t)" @click="pickRow([t])" @contextmenu="tierMenu($event, t)"
              @dragover="onDragOver(t, $event)" @dragleave="dragOver = dragOver === t.tier ? null : dragOver" @drop="onDrop(t, $event)">
              <LabelPreview :text="t.bases[0] ?? previewName(store.doc.value, t)" :actions="firstLive(t).actions" :visibility="t.disabled ? 'Hide' : t.visibility" :extras="false" style="max-width: 9rem; overflow: hidden; flex: none;" />
              <span class="w-trunc">{{ tierName(firstLive(t)) }}</span>
            </button>
            <button v-for="g in subGroups" :key="g.type" type="button" class="w-focusable" :class="[$style.special, { [$style.hiddenRow]: g.hidden }]" :title="`Open ${groupName(g.type)}`" @click="selectGroup(g.type)">
              <i class="fas fa-level-down-alt w-faint" aria-hidden="true" />
              <span class="w-trunc">{{ groupName(g.type) }}</span>
              <span class="w-faint text-xs w-num" style="margin-left: auto;">{{ g.tiers.length }}</span>
            </button>
          </div>
        </template>
        </template>
      </template>
    </div>

    <!-- selected tier -->
    <div :class="$style.side" class="w-scroll">
      <template v-if="selType === RULE_TYPE">
        <RuleBuilder v-if="editingRule" :key="editingRule.id" :store="store" :rule="editingRule" @delete="deleteRule(editingRule)" />
        <WEmpty v-else icon="fas fa-sliders-h">Pick a rule to change it, or make a new one.</WEmpty>
      </template>
      <template v-else-if="tier && isSwitchGroup">
        <span :class="$style.groupTitle">{{ tierName(firstLive(tier)) }}</span>
        <WToggle :model-value="!tier.disabled" @update:model-value="setRuleOn(tier, $event)">{{ tier.disabled ? 'Off' : 'On: these stop showing' }}</WToggle>
        <div class="text-xs w-dim">Catches</div>
        <div v-for="(c, i) in firstLive(tier).conditions" :key="i" class="text-xs">{{ conditionWords(c) }}</div>
        <div class="text-xs w-faint">{{ tier.disabled ? 'Off: these items go on to the rules below.' : 'On: these items are hidden here, before any rule below sees them.' }}</div>
      </template>
      <template v-else-if="tier">
        <div class="flex items-center gap-2">
          <span :class="$style.groupTitle" class="w-trunc" :title="tier.tier">{{ tierName(firstLive(tier)) }}</span>
          <span class="grow" />
          <WButton v-if="tierChanged(tier.tier) && !isOwnGroup" size="sm" variant="ghost" icon="fas fa-undo" title="Take back your changes to this tier" @click="resetTier(tier.tier)">Reset tier</WButton>
        </div>
        <div class="text-xs w-faint" :title="tier.blocks.map(b => `Line ${b.line} in the file`).join('\n')">{{ placeText(store.doc.value, selType, tier) }}</div>
        <div v-if="numberPanel" :class="$style.numberPanel">
          <div class="w-group-label">Numbers it checks</div>
          <div v-for="c in numberChecks(firstLive(tier).conditions)" :key="`${c.key}|${c.bound}`" :class="$style.numberField">
            <span class="text-sm">{{ NUMBER_KEYS[c.key].label }}</span>
            <WSelect :model-value="c.bound" :options="BOUND_OPTIONS" :aria-label="`${NUMBER_KEYS[c.key].label}: how it compares`" @update:model-value="changeBound(tier, c.key, c.bound, c.value, $event as NumberBound)" />
            <input class="w-input w-num" type="number" :class="$style.stackInput" :min="NUMBER_KEYS[c.key].min" :max="NUMBER_KEYS[c.key].max" :value="c.value" :aria-label="NUMBER_KEYS[c.key].label"
              @keydown.enter="($event.target as HTMLInputElement).blur()" @keydown.esc.stop="resetField($event, c.value)" @change="onNumberField(tier, c.key, c.bound, c.value, $event)">
            <button type="button" class="w-icon-btn w-focusable" :title="`Stop checking ${NUMBER_KEYS[c.key].label.toLowerCase()} here`" :aria-label="`Stop checking ${NUMBER_KEYS[c.key].label.toLowerCase()}`" @click="setNumber(tier, c.key, c.bound, null)"><i aria-hidden="true" class="fas fa-times" /></button>
          </div>
          <WSelect model-value="" :options="addNumberOptions" aria-label="Add a number to check" style="max-width: 14rem;" @update:model-value="addNumber(tier, $event)" />
        </div>
        <div v-if="tier.disabled" :class="$style.offNote" class="text-xs">
          <span class="grow">{{ offWhy(config, selType, tier) }}. It catches nothing; its items go on to the rules below.</span>
          <WButton v-if="!emptied(tier)" size="sm" variant="primary" @click="setRowOn([tier])">Turn on</WButton>
        </div>
        <div v-if="shownElsewhere.length" :class="$style.bulkNote" class="text-xs" role="note">
          <span class="grow">Still showing: {{ shownElsewhere.length === 1 ? 'this rule shows' : 'these rules show' }} some of these items anyway.</span>
        </div>
        <div v-for="o in shownElsewhere" :key="`${o.type}|${o.tier}`" class="flex items-center gap-2 text-xs">
          <button type="button" class="w-focusable grow w-trunc" style="text-align: left; background: none; border: 0; padding: 0; color: var(--w-accent); cursor: var(--w-cur-hand, pointer); font: inherit;" :title="o.bases.join(' · ')" @click="emit('open-rule', o.type, o.tier)">{{ groupName(o.type) }} › {{ tierName(o.block) }} · {{ o.bases.length }} item{{ o.bases.length === 1 ? '' : 's' }}</button>
        </div>
        <WButton v-if="shownElsewhere.length" size="sm" variant="ghost" icon="fas fa-eye-slash" @click="hideElsewhere">Hide {{ shownElsewhere.length === 1 ? 'that tier' : 'those tiers' }} too</WButton>
        <div v-if="band && !bulkLook" :class="$style.bulkNote" class="text-xs">
          <span class="grow">Changes here go to all {{ band.length }} tiers of this {{ bandIsMark ? 'mark' : 'band' }}. Pick one to change it alone:</span>
          <span class="flex flex-wrap gap-1">
            <WChip v-for="t in band" :key="t.tier" clickable @click="pickSolo(t)">{{ tierName(firstLive(t)) }}</WChip>
          </span>
        </div>
        <div v-if="bulkLook" :class="$style.bulkNote" class="text-xs">
          <span class="grow">Changes here go to the {{ picked.length }} item{{ picked.length === 1 ? '' : 's' }} you picked, not the tier.</span>
          <WButton size="sm" variant="ghost" @click="bulkLook = false">Whole tier</WButton>
        </div>
        <StyleEditor :source="bulkLook || isOwnGroup || !selType ? null : store.sourceLook(selType, tier.tier)" :look="readStyle(ownActions(firstLive(tier)))" :visibility="firstLive(tier).visibility"
          :preview-text="(bulkLook ? picked[0] : tier.bases[0]) ?? previewName(store.doc.value, tier)" :copy-from="copyFrom"
          @patch="patchTier" @visibility="setTierVisibility" />

        <template v-if="!isOwnGroup && (tier.bases.length || targets.includes(tier.tier))">
          <div class="w-group-label" style="padding: 8px 0 2px;">Items in this tier · {{ tier.bases.length }}</div>
          <TierItemChips :items="tierItems" :picked="picked" :price-of="priceOf" :min-chaos="config.safetyNet.minChaos" :tip="baseTip" :locked="movedHere" draggable removable
            chip-title="Click to pick it, shift-click to pick a run. Drag onto a tier to move it, with any others you've picked. Right-click for Move to."
            @pick="pickBase" @menu="baseMenu" @dragstart="onDragStart" @dragend="dragOver = null" @remove="takeOff"
            @pickset="picked = $event" @removeset="bulkTakeOff" />
          <div v-if="picked.length" :class="[$style.bulkBar, 'w-actions']" role="toolbar" aria-label="Picked items">
            <b class="text-xs">{{ picked.length }} picked</b>
            <span class="grow" />
            <WButton v-if="targets.length > 1" size="sm" variant="primary" @click="bulkMoveMenu">Move to</WButton>
            <WButton size="sm" variant="ghost" icon="fas fa-eye-slash" aria-label="Hide" title="Hide these" @click="bulkHide" />
            <WButton size="sm" variant="ghost" icon="fas fa-paint-brush" aria-label="Custom look" title="Change the look of just these, using the controls above" @click="bulkLook = true" />
            <WButton size="sm" variant="ghost" icon="fas fa-minus-circle" aria-label="Take off" title="Take these off this tier" @click="bulkTakeOff" />
            <WButton size="sm" variant="ghost" icon="fas fa-times" title="Clear" aria-label="Clear picked items" @click="picked = []" />
          </div>
          <AddItemField v-if="store.doc.value && selType && targets.includes(tier.tier)" :tip-for="baseTip" :key="`${selType}|${tier.tier}`" :doc="store.doc.value" :type="selType" :tier="tier.tier" @add="addItem" @addset="addItems" />
        </template>
        <!-- A rule that picks items by what they are (class, item level,
             Fated...) has no list of names to edit: say what it catches. -->
        <template v-else-if="!isOwnGroup">
          <div class="w-group-label" style="padding: 8px 0 2px;">Catches</div>
          <div v-for="(w, i) in firstLive(tier).conditions.map(conditionWords)" :key="i" class="text-xs">{{ w }}</div>
          <template v-if="classBases.length">
            <div class="w-group-label" style="padding: 8px 0 2px;">Pick which ones · {{ classBases.length }}</div>
            <div class="flex flex-wrap gap-1">
              <WChip v-for="b in classBases" :key="b" clickable :active="ownVisibility(selType!, tier.tier, b) !== 'Hide'"
                :title="ownVisibility(selType!, tier.tier, b) === 'Hide' ? 'Hidden by you: click to let this rule show it again' : 'Click to hide just this one'" @click="toggleClassBase(b)">
                <span v-item-tip="baseTip(b)" class="flex items-center gap-1">
                  <img v-if="baseIcon(b)" :src="baseIcon(b)!" :class="$style.chipArt" alt="">
                  <span :style="ownVisibility(selType!, tier.tier, b) === 'Hide' ? 'text-decoration: line-through; opacity: 0.6;' : ''">{{ b }}</span>
                </span>
              </WChip>
            </div>
            <div class="text-xs w-faint">This rule picks items by what they are, not by name. Click one to hide just that one; the rest keep the look above.</div>
          </template>
          <div v-else class="text-xs w-faint">This rule picks items by what they are, not by name, so there's no item list to edit. Change its look or hide it above.</div>
        </template>
        <WButton v-if="isOwnGroup && ownEditFor(tier)" size="sm" variant="ghost" icon="fas fa-trash" @click="emit('drop-edit', ownEditFor(tier)!)">Remove this custom rule</WButton>
      </template>
      <WEmpty v-else icon="fas fa-layer-group">Pick a tier to restyle it or move its items.</WEmpty>
    </div>
  </div>
  </div>
</template>

<script setup lang="ts">
// The filter editor's Rules tab, for a filter file that isn't ours: every rule
// group in the file, its tiers as a ladder, and the picked tier's look,
// numbers and items. What's picked lives in the editor (rule-select.ts).
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { WButton, WChip, WEmpty, WListItem, WSelect, WToggle, itemRefFromName, openMenu, toast, vItemTip } from '../ui'
import { copyText } from '../ui/copy'
import AddItemField from './AddItemField.vue'
import ClusterPriceBand from './ClusterPriceBand.vue'
import LabelPreview from './LabelPreview.vue'
import LookStrip from './LookStrip.vue'
import NumberLine from './NumberLine.vue'
import RuleBuilder from './RuleBuilder.vue'
import RuleNav from './RuleNav.vue'
import StackScale from './StackScale.vue'
import StyleEditor from './StyleEditor.vue'
import TierItemChips from './TierItemChips.vue'
import { baseTipRef } from './base-tip'
import { clusterPrices, clusterPricesError, clusterPricesFor } from './cluster-ninja'
import { CLUSTER_PRICE_TYPE } from './cluster-prices'
import { OWN_RULE_TYPE, nextEditId, readStyle } from './edits'
import type { FilterEdit, NumberBound } from './edits'
import { groupName } from './groups'
import type { GroupNode, TierNode } from './groups'
import { baseIcon } from './label-style'
import { axisName, conditionWords, distinctWords, markName, markWhen, rangeText, sharedConditions } from './ladder'
import { ownActions } from './look'
import { NUMBER_KEYS, boundOf, numberChecks } from './numbers'
import { tierName } from './parse'
import type { FilterCondition } from './parse'
import { useRuleItems } from './rule-items'
import { BOUND_OPTIONS, useRuleNumbers } from './rule-numbers'
import { basesText, catchAllText, copyLooks, emptied, firstLive, markSwatch, offWhy, placeText, previewName, rangeTwins, rowBases, rowTitle } from './rule-rows'
import { CLUSTER_GROUP } from './rule-select'
import type { RuleSelect, RulesCtx } from './rule-select'
import { useRuleStacks } from './rule-stacks'
import { useRuleTiers } from './rule-tiers'
import { RULE_TYPE, gameKinds, nameCheck, newRule, ruleProblem, ruleSummary } from './rules'
import type { OwnRule } from './rules'
import { STACK_MAX, tierStack } from './stack'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  sel: RuleSelect
  // Where notes show.
  anchor?: HTMLElement | null
}>()

const emit = defineEmits<{
  (e: 'open-rule', type: string, tier: string): void
  (e: 'drop-edit', edit: FilterEdit): void
  (e: 'clear-search'): void
}>()

const ctx: RulesCtx = { store: props.store, config: () => props.config, sel: props.sel, anchor: () => props.anchor }
const { selType, selTier, picked, bulkLook, editingRuleId, reveal, hasClusterPage, navTree, group, tier, isOwnGroup, lad, band, bandIsMark, pickRow, pickSolo, selectGroup } = ctx.sel
const { priceOf, tierItems, targets, pickBase, classBases, toggleClassBase, ownVisibility, bulkOwnRules, bulkHide, bulkTakeOff, bulkMoveMenu, movedHere, takeOff, addItem, addItems, baseMenu, dragOver, onDragStart, onDragOver, onDrop } = useRuleItems(ctx)
const { isSwitchGroup, setRuleOn, showFromList, showFromOptions, setShowFrom, setRowOn, setRowShown, ownEditFor, patchTier, setTierVisibility, shownElsewhere, hideElsewhere, tierChanged, resetTier, groupHiddenByMe, toggleGroup } = useRuleTiers(ctx, bulkOwnRules)
const { hasNumbers, numbersEditable, numberPanel, addNumberOptions, addNumber, changeBound, resetField, onNumberField, setNumber } = useRuleNumbers(ctx, isSwitchGroup)
const { stackSizeOf, hasStacks, ladder, stuckTiers, stackTierName, stackColour, previewStack, dropStackDraft, setStack, onStackInput, cancelStack, onStackChange } = useRuleStacks(ctx)

// ---- a jump's row, on screen ----
const root = ref<HTMLElement | null>(null)
function showRow () {
  const t = reveal.value
  if (t == null) return
  reveal.value = null
  if (t === selTier.value) root.value?.querySelector(`[data-tiers~="${CSS.escape(t)}"]`)?.scrollIntoView({ block: 'nearest' })
}
onMounted(showRow)
watch(reveal, () => { nextTick(showRow).catch(() => {}) })

// The mouse's back and forward buttons step the rule list's folders.
const ruleNav = ref<InstanceType<typeof RuleNav> | null>(null)
defineExpose({
  lastStep: () => ruleNav.value?.lastStep() ?? 0,
  back: () => { ruleNav.value?.back() },
  forward: () => { ruleNav.value?.forward() }
})

// ---- the rule list ----

function shortName (g: GroupNode): string {
  if (g.type.startsWith('untagged:')) return g.tiers.length > 1 ? `${g.tiers.length} rules` : 'Rule'
  return groupName(g.type)
}

function changedIn (type: string): number {
  // The Cluster page holds the cluster price rules too.
  const also = type === CLUSTER_GROUP && hasClusterPage.value ? CLUSTER_PRICE_TYPE : null
  return props.config.edits.filter(e => e.type === type || e.type === also).length
}

function groupMenu (ev: MouseEvent, type: string) {
  const hidden = props.config.edits.some(e => e.kind === 'group' && e.type === type)
  openMenu(ev, [
    { label: 'Open', icon: 'fas fa-layer-group', keys: 'Enter', action: () => selectGroup(type) },
    ...(type === OWN_RULE_TYPE
      ? []
      : [{ label: hidden ? 'Show group again' : 'Hide whole group', icon: hidden ? 'fas fa-eye' : 'fas fa-eye-slash', action: () => props.store.edit({ kind: 'group', type, hidden: !hidden }) }])
  ])
}

function tierMenu (ev: MouseEvent, t: TierNode) {
  if (!selType.value) return
  const type = selType.value
  const shown = firstLive(t).visibility !== 'Hide' && !t.disabled
  const own = isOwnGroup.value ? ownEditFor(t) : undefined
  openMenu(ev, [
    {
      label: shown ? (own ? 'Hide this item' : 'Hide this tier') : (own ? 'Show this item' : 'Show this tier'),
      icon: shown ? 'fas fa-eye-slash' : 'fas fa-eye',
      action: () => props.store.edit(own ? { ...own, visibility: shown ? 'Hide' : 'Show', patch: {} } : { kind: 'visibility', type, tier: t.tier, visibility: shown ? 'Hide' : 'Show' })
    },
    ...(t.bases.length ? [{ label: 'Copy item names', icon: 'far fa-copy', action: () => { copyText(t.bases.join('\n')) } }] : [])
  ])
}

// ---- the ladder's words ----

const sharedConds = computed(() => group.value ? sharedConditions(group.value.tiers) : new Set<string>())
// NeverSink's sub-groups (maps->influenced under maps), linked under specials.
const subGroups = computed(() => group.value ? props.sel.allGroups.value.filter(g => g.type.startsWith(`${group.value!.type}->`)) : [])
const sameRangeRows = computed(() => rangeTwins(lad.value))
const copyFrom = computed(() => copyLooks(group.value, selTier.value))

function rowConditions (t: TierNode): string {
  // Rules listed with their numbers up front: those and, under a heading for
  // its items, the item names aren't said twice.
  const row = lad.value.rows.find(r => r.tiers.includes(t))
  const skip = !lad.value.axis && hasNumbers.value && numbersEditable(t)
    ? (c: FilterCondition) => boundOf(c) != null || (Boolean(row?.section) && c.key === 'BaseType')
    : undefined
  return distinctWords(t, sharedConds.value, lad.value.axis, skip).join(' · ')
}

function baseTip (base: string) {
  return baseTipRef(props.store.prices.breakdown.value, props.config.safetyNet.minChaos, selType.value ?? '', base)
}

// ---- own rules ----

const editingRule = computed(() => props.config.rules.find(r => r.id === editingRuleId.value) ?? null)
// What a rule may name: the game refuses a whole filter over a name it doesn't know.
const ruleNames = computed(() => nameCheck(props.store.doc.value))
const kinds = gameKinds()

function selectRules () {
  emit('clear-search')
  selType.value = RULE_TYPE
  selTier.value = null
  editingRuleId.value = editingRuleId.value ?? props.config.rules[0]?.id ?? null
}

function newOwnRule () {
  const rule = newRule(nextEditId(), props.config.rules.length + 1)
  const undo = props.store.changeWithUndo(c => { c.rules = [rule, ...c.rules] })
  selectRules()
  editingRuleId.value = rule.id
  toast('New rule at the top of your filter', { anchor: props.anchor, undo })
}

function deleteRule (r: OwnRule) {
  const undo = props.store.changeWithUndo(c => { c.rules = c.rules.filter(x => x.id !== r.id) })
  if (editingRuleId.value === r.id) editingRuleId.value = props.config.rules[0]?.id ?? null
  toast(`Deleted ${r.name}`, { anchor: props.anchor, undo })
}

function moveRule (r: OwnRule, dir: -1 | 1) {
  const list = [...props.config.rules]
  const i = list.findIndex(x => x.id === r.id)
  const j = i + dir
  if (i < 0 || j < 0 || j >= list.length) return
  ;[list[i], list[j]] = [list[j], list[i]]
  props.config.rules = list
}

function ruleMenu (e: MouseEvent, r: OwnRule) {
  openMenu(e, [
    { label: r.on ? 'Switch off' : 'Switch on', icon: r.on ? 'fas fa-toggle-off' : 'fas fa-toggle-on', action: () => { r.on = !r.on } },
    { label: 'Move up (wins over the ones below)', icon: 'fas fa-arrow-up', action: () => moveRule(r, -1) },
    { label: 'Move down', icon: 'fas fa-arrow-down', action: () => moveRule(r, 1) },
    { label: 'Duplicate', icon: 'far fa-clone', action: () => { const copy: OwnRule = { ...JSON.parse(JSON.stringify(r)), id: nextEditId(), name: `${r.name} (copy)` }; props.config.rules = [...props.config.rules, copy]; editingRuleId.value = copy.id } },
    { separator: true },
    { label: 'Remove', icon: 'fas fa-trash', danger: true, action: () => deleteRule(r) }
  ])
}
</script>

<style module>
.rulesPage {
  display: flex;
  flex-direction: column;
  flex: 1 1 min(36rem, calc(70vh / var(--w-ui-scale, 1)));
  min-height: 0;
}
.layout {
  display: grid;
  grid-template-columns: 14rem minmax(0, 1fr) 19rem;
  flex: 1 1 min(36rem, calc(70vh / var(--w-ui-scale, 1)));
  min-height: 0;
}
.rulesPage > .layout {
  flex: 1 1 0;
}
.tree {
  border-right: 1px solid var(--w-line);
  display: flex;
  flex-direction: column;
  min-height: 0;
  overflow: hidden;
}
.ruleNav {
  flex: 1;
  min-height: 0;
}
.rulesHead {
  padding: 4px 6px 0 0;
}
.dropOk {
  border-color: var(--w-accent) !important;
  background: var(--w-accent-soft);
}
.mid {
  padding: 8px var(--w-pad);
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.side {
  border-left: 1px solid var(--w-line);
  padding: 10px var(--w-pad);
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.groupHead {
  padding-bottom: 4px;
}
.groupTitle {
  font-family: var(--w-head);
  font-size: var(--w-fs-lg);
}
.tierRow, .ladderRow {
  display: grid;
  grid-template-columns: 8rem 11rem minmax(0, 1fr);
  gap: 10px;
  align-items: center;
  padding: 6px 8px;
  background: var(--w-panel-2);
  border: 1px solid transparent;
  border-radius: var(--w-r-sm);
  color: var(--w-fg);
  text-align: left;
  cursor: pointer;
}
.ladderRow, .ladderHead { grid-template-columns: 7rem 11rem minmax(0, 1fr) minmax(4rem, max-content); }
.ladderRow.numbersMode, .ladderHead.numbersMode { grid-template-columns: minmax(12rem, 15rem) 11rem minmax(0, 1fr) minmax(4rem, max-content); }
.ladderRow.ladderStack, .ladderHead.ladderStack { grid-template-columns: 6rem 4.5rem 11rem minmax(0, 1fr) minmax(4rem, max-content); }
.ladderHead {
  display: grid;
  gap: 10px;
  padding: 2px 9px 0;
  font-size: var(--w-fs-xs, 11px);
  color: var(--w-faint);
}
.ladderHead > span:first-child::first-letter { text-transform: uppercase; }
.hiddenRow { opacity: 0.62; }
.rowHead { display: block; color: var(--w-fg); font-weight: 600; overflow: hidden; text-overflow: ellipsis; }
.ladderRow .tierName { display: flex; flex-direction: column; min-width: 0; }
.switchRow {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px;
  background: var(--w-panel-2);
  border: 1px solid transparent;
  border-radius: var(--w-r-sm);
  cursor: pointer;
}
.showFrom {
  font-size: var(--w-fs-sm);
  padding: 2px 0;
}
.cut {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: var(--w-fs-sm);
  color: var(--w-warn);
}
.cut > span { flex: 1; border-top: 2px dashed var(--w-warn); }
.marks {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 8px;
  background: var(--w-panel-2);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
}
.mark {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 4px 8px;
  background: var(--w-panel);
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
  color: var(--w-fg);
  font: inherit;
  font-size: var(--w-fs-sm);
  cursor: pointer;
  max-width: 100%;
}
.markSwatch {
  display: inline-block;
  flex: none;
  width: 14px;
  height: 14px;
  box-sizing: border-box;
  border: 3px solid transparent;
  border-radius: 1px;
}
.maybe {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  flex: none;
  font-size: var(--w-fs-xs, 11px);
  color: var(--w-dim);
}
.maybe .markSwatch { width: 11px; height: 11px; border-width: 2px; }
.shownBtn {
  /* The look is .w-chip's (ui/controls.css): lit when the row shows in game. */
  justify-self: end;
  justify-content: center;
  min-width: 4.5em;
  cursor: pointer;
}
/* An Off row fades and strikes its content, but its Turn on button stays readable. */
.ladderRow.off, .ladderRow.off.hiddenRow { opacity: 1; text-decoration: none; }
.ladderRow.off > :not(.turnOn) { opacity: 0.5; text-decoration: line-through; }
.ladderRow .shownBtn.turnOn.turnOn { border-style: dashed; color: var(--w-accent); white-space: nowrap; }
.ladderRow .shownBtn.turnOn:hover { border-style: solid; }
.offNote {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 4px 6px;
  border: 1px dashed var(--w-line-strong);
  border-radius: var(--w-r-sm);
  color: var(--w-dim);
}
.specialHead { padding-top: 8px; }
.sectionHead {
  padding: 8px 2px 0;
  font-family: var(--w-font-title, inherit);
  color: var(--w-accent);
  font-size: var(--w-fs-sm);
}
.numberPanel { display: flex; flex-direction: column; gap: 4px; padding: 6px 0 2px; }
.numberField { display: grid; grid-template-columns: minmax(0, 1fr) 7rem 4rem auto; gap: 6px; align-items: center; }
.specials {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(13rem, 1fr));
  gap: 4px;
}
.special {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  padding: 4px 8px;
  background: var(--w-panel-2);
  border: 1px solid transparent;
  border-radius: var(--w-r-sm);
  color: var(--w-fg);
  font: inherit;
  font-size: var(--w-fs-sm);
  text-align: left;
  cursor: pointer;
}
.stack {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  font-size: var(--w-fs-sm);
  color: var(--w-dim);
  white-space: nowrap;
}
.stackInput {
  width: 3.6rem;
  padding: 1px 3px;
  background: var(--w-panel);
  color: var(--w-fg);
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
  font: inherit;
  font-variant-numeric: tabular-nums;
  -moz-appearance: textfield;
}
.stackInput::-webkit-inner-spin-button { display: none; }
.tierRow:hover, .ladderRow:hover, .special:hover, .mark:hover {
  border-color: var(--w-line);
}
.active {
  background: var(--w-accent-soft);
  border-color: var(--w-line-strong);
}
.tierName {
  font-size: var(--w-fs-sm);
  color: var(--w-dim);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.icons {
  display: flex;
  align-items: center;
  gap: 2px;
  min-width: 0;
  overflow: hidden;
}
.rowArt { width: 18px; height: 18px; object-fit: contain; flex: none; }
.chipArt { width: 16px; height: 16px; object-fit: contain; flex: none; }
.bulkBar {
  margin-top: 6px;
  padding: 4px 6px;
  background: var(--w-panel-3);
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
}
.bulkNote {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 3px 6px;
  background: var(--w-accent-soft);
  border-radius: var(--w-r-sm);
}
.edited {
  display: inline-block;
  margin-left: 6px;
  padding: 0 4px;
  border: 1px solid var(--w-warn);
  border-radius: var(--w-r-sm);
  color: var(--w-warn);
  font-size: var(--w-fs-xs);
  font-weight: 600;
  line-height: calc(14px * var(--w-text-scale, 1));
  letter-spacing: 0.04em;
  text-transform: uppercase;
  vertical-align: 1px;
  text-decoration: none;
}
.key {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 4px 14px;
  padding: 2px 8px 4px;
  color: var(--w-faint);
}
.key .edited { margin-left: 0; }
.keyBeam { display: inline-block; width: 3px; height: 11px; border-radius: 1px; background: var(--w-bad, #d0614d); vertical-align: -1px; }
.keyIcon { color: var(--w-bad, #d0614d); }
.off {
  opacity: 0.5;
  text-decoration: line-through;
}
</style>
