<template>
  <WPanel ref="panel" data-w-switches :keys="windowKeys.help" :title="config.wmTitle || 'Loot filter'" icon="wisdom" width="68rem" max-height="85vh" :scroll="false" fill :class="{ [$style.dirtyFrame]: unsaved }"
    :busy="store.loading.value && !!store.doc.value" :hotkey="config.editorHotkey ?? undefined">
    <template #actions>
      <ProfileSwitcher :config="config" :store="store" />
      <!-- How the filter works (Guy's pick C): lit until first opened. -->
      <button v-if="ours && store.doc.value" type="button" :class="[$style.helpBtn, { [$style.helpLit]: helpLit }]" :aria-pressed="helpOpen" title="How the filter works"
        aria-label="How the filter works" :data-lit="helpLit ? '' : undefined" data-filter-help-btn data-goto-spot="filter-help" @click="toggleHelp">?</button>
    </template>
    <template #tabs>
      <WTabs v-model="tab" :options="tabOptions" badges data-goto-spot="editor-tabs" />
    </template>
    <template #toolbar>
      <WBackLink v-if="trail.length" :to="backTo" title="Back to where you were (mouse back button)" @back="goBack" />
      <span :title="config.sampleHotkey ? `In game, hover an item and press ${config.sampleHotkey} to find its rule: inventory, stash or ground labels. Hold Alt for items your filter hides.` : undefined" @paste.capture="onSearchPaste">
        <ItemSearchField v-model="search" :doc="store.doc.value" :area-level="searchAreaLevel" :drop="tab === 'preview'" @open-rule="openRule" @drop-item="dropPick" />
      </span>
    </template>
    <template v-if="store.error.value || banner" #banner>
      <WBanner v-if="store.error.value">{{ store.error.value }}
        <template #actions><WButton size="sm" @click="refresh">Retry</WButton></template>
      </WBanner>
      <WBanner v-else-if="banner" :tone="banner.tone">{{ banner.text }}
        <template #actions><WButton v-for="a in banner.actions" :key="a.label" size="sm" :variant="a.primary ? 'primary' : 'ghost'" @click="a.run()">{{ a.label }}</WButton></template>
      </WBanner>
    </template>

    <div v-if="!store.doc.value && store.loading.value" :class="$style.layout" aria-busy="true">
      <WSkeleton :rows="10" :value="true" />
      <WSkeleton :rows="8" :value="false" />
      <WSkeleton :rows="5" :value="false" />
    </div>
    <WEmpty v-else-if="!store.doc.value" :art="{ item: 'Orb of Scouring' }">
      <template v-if="store.error.value">The filter couldn't be read. Pick another one above, or fix the file and press Retry.</template>
      <template v-else>Start with Woke's filter, or pick a filter file from the list above.</template>
      <template #actions>
        <WButton v-if="!store.error.value" size="sm" variant="primary" icon="fas fa-filter" @click="pickSource('own')">Use Woke's filter</WButton>
        <WButton size="sm" icon="fas fa-folder-open" @click="openFolder">Open filter folder</WButton>
      </template>
    </WEmpty>

    <div v-else-if="tab === 'rules'" :class="$style.rulesPage">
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
          <button v-for="r in config.rules" :key="r.id" class="w-focusable" :class="[$style.tierRow, { [$style.active]: r.id === editingRuleId, [$style.off]: !r.on || ruleProblem(r, ruleNames) }]"
            @click="editingRuleId = r.id" @contextmenu="ruleMenu($event, r)">
            <span :class="$style.tierName" :title="r.name">{{ r.name }}</span>
            <LabelPreview :text="r.conditions.find(c => c.key === 'BaseType')?.values[0] ?? r.name" :style-override="r.patch" :visibility="r.visibility" style="max-width: 100%; overflow: hidden;" />
            <span :class="$style.bases" class="w-trunc">
              <span v-if="ruleProblem(r, ruleNames)" style="color: var(--w-warn);">{{ ruleProblem(r, ruleNames) }}</span>
              <template v-else>{{ r.on ? '' : 'off · ' }}{{ ruleSummary(r) }}</template>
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
            :updated-at="clusterPrices?.ts ?? null" :error="clusterPricesError" @open-rule="jumpTo(CLUSTER_PRICE_TYPE, $event)" />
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
                  <template v-else>{{ catchAllText(r) }}</template>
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
              <LabelPreview :text="r.tiers[0].bases[0] ?? previewName(r.tiers[0])" :actions="firstLive(r.tiers[0]).actions" :style-override="r.markLook" :visibility="r.tiers[0].disabled ? 'Hide' : r.tiers[0].visibility" style="max-width: 100%; overflow: hidden;" />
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
              <span v-if="r.tiers.every(t => t.disabled) && r.tiers.every(emptied)" class="w-chip" :class="$style.shownBtn" :title="offWhy(r.tiers[0])">Off</span>
              <button v-else-if="r.tiers.every(t => t.disabled)" type="button" class="w-chip w-focusable" :class="[$style.shownBtn, $style.turnOn]" :title="`${offWhy(r.tiers[0])}. Click to turn it on.`" @click.stop="setRowOn(r.tiers)">Turn on</button>
              <button v-else type="button" class="w-chip w-focusable" :class="[$style.shownBtn, { on: r.shown }]" :title="r.shown ? 'Hide in game' : 'Show in game'" @click.stop="setRowShown(r.tiers, !r.shown)">{{ r.shown ? 'Shown' : 'Hidden' }}</button>
            </div>
          </template>
          <template v-if="lad.specials.length || subGroups.length">
            <div class="text-xs" :class="$style.specialHead"><span style="font-weight: 600;">Special rules</span> <span class="w-dim">{{ lad.axis ? `win over the ${axisName(lad.axis)} order` : 'that sit with this group' }}</span></div>
            <div :class="$style.specials">
              <button v-for="t in lad.specials" :key="t.tier" type="button" class="w-focusable" :class="[$style.special, { [$style.active]: t.tier === selTier, [$style.hiddenRow]: t.disabled || t.visibility === 'Hide', [$style.dropOk]: dragOver === t.tier }]" :data-tiers="t.tier" :title="rowTitle(t)" @click="pickRow([t])" @contextmenu="tierMenu($event, t)"
                @dragover="onDragOver(t, $event)" @dragleave="dragOver = dragOver === t.tier ? null : dragOver" @drop="onDrop(t, $event)">
                <LabelPreview :text="t.bases[0] ?? previewName(t)" :actions="firstLive(t).actions" :visibility="t.disabled ? 'Hide' : t.visibility" :extras="false" style="max-width: 9rem; overflow: hidden; flex: none;" />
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
          <div class="text-xs w-faint" :title="tier.blocks.map(b => `Line ${b.line} in the file`).join('\n')">{{ placeText(tier) }}</div>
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
            <span class="grow">{{ offWhy(tier) }}. It catches nothing; its items go on to the rules below.</span>
            <WButton v-if="!emptied(tier)" size="sm" variant="primary" @click="setRowOn([tier])">Turn on</WButton>
          </div>
          <div v-if="shownElsewhere.length" :class="$style.bulkNote" class="text-xs" role="note">
            <span class="grow">Still showing: {{ shownElsewhere.length === 1 ? 'this rule shows' : 'these rules show' }} some of these items anyway.</span>
          </div>
          <div v-for="o in shownElsewhere" :key="`${o.type}|${o.tier}`" class="flex items-center gap-2 text-xs">
            <button type="button" class="w-focusable grow w-trunc" style="text-align: left; background: none; border: 0; padding: 0; color: var(--w-accent); cursor: var(--w-cur-hand, pointer); font: inherit;" :title="o.bases.join(' · ')" @click="jumpTo(o.type, o.tier)">{{ groupName(o.type) }} › {{ tierName(o.block) }} · {{ o.bases.length }} item{{ o.bases.length === 1 ? '' : 's' }}</button>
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
            :preview-text="(bulkLook ? picked[0] : tier.bases[0]) ?? previewName(tier)" :copy-from="copyFrom"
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
          <WButton v-if="isOwnGroup && ownEditFor(tier)" size="sm" variant="ghost" icon="fas fa-trash" @click="removeEdit(ownEditFor(tier)!)">Remove this custom rule</WButton>
        </template>
        <WEmpty v-else icon="fas fa-layer-group">Pick a tier to restyle it or move its items.</WEmpty>
      </div>
    </div>
    </div>

    <!-- Rendered below, kept alive so Back returns to the same pile. -->
    <template v-else-if="tab === 'preview'" />
    <LootLegend v-else-if="tab === 'legend'" :key="legendKind ?? 'all'" :class="$style.legendTab" :config="config" :store="store" :start="legendKind" data-legend-tab data-goto-spot="loot-legend" />
    <LootTab v-else-if="tab === 'currency'" ref="lootTab" :store="store" :config="config" :focus="tabFocus" @open-rule="r => jumpTo(r.type, r.tier)" />
    <EquipmentTab v-else-if="tab === 'weights'" :store="store" :config="config" :focus="tabFocus" @open-rule="openRule" />
    <LookPage v-else-if="tab === 'style'" :store="store" :config="config" />
    <!-- A filter file that isn't ours: its own rules, presets and price moves. -->
    <PresetsTab v-else-if="tab === 'presets'" :store="store" :config="config" />
    <GearTab v-else-if="tab === 'gear'" :store="store" :config="config" view="table" @open-rule="openRule" />
    <!-- Our own filter: price moves to review (step-hold.ts review mode). -->
    <PriceReviewTab v-else-if="tab === 'prices' && ours" :store="store" :config="config" />
    <PricesTab v-else-if="tab === 'prices'" :store="store" :config="config" :anchor="panel?.el" @open-rule="r => jumpTo(r.type, r.tier, r.base)" @open-loot="tab = 'currency'" />

    <!-- changes -->
    <div v-else :class="$style.changes" class="w-scroll" data-filter-history-tab>
      <div v-if="store.problems.value.length" :class="$style.problems">
        <div v-for="(p, i) in store.problems.value.slice(0, 6)" :key="i" class="text-sm">
          <i class="fas fa-exclamation-triangle" style="color: var(--w-down);" /> {{ describeProblem(p) }}
          <WButton v-if="p.block.type && p.block.tier" size="sm" variant="ghost" @click="jumpTo(p.block.type!, p.block.tier!)">Open rule</WButton>
        </div>
      </div>
      <div :class="$style.changeRow">
        <i class="fas fa-bell w-dim" />
        <WToggle :model-value="dockNotice" @update:model-value="setDockNotice">Tell me on the dock icon</WToggle>
      </div>
      <HistoryList :store="store" data-goto-spot="history" />
      <div class="w-group-label" v-if="config.edits.length || activePriceMoves" :class="$style.historyLabel">In effect now</div>
      <div v-if="activePriceMoves" :class="$style.changeRow">
        <i class="fas fa-chart-line w-dim" />
        <span class="grow min-w-0">{{ activePriceMoves }} item{{ activePriceMoves === 1 ? '' : 's' }} moved by prices</span>
      </div>
      <WEmpty v-if="!config.edits.length && !activePriceMoves" icon="fas fa-pen">No changes yet. Sample an item with <WKbd v-if="config.sampleHotkey" :keys="config.sampleHotkey" /> or edit a tier here.</WEmpty>
      <div v-for="s in store.statuses.value" :key="s.edit.id" :class="[$style.changeRow, { [$style.failed]: !s.ok }]">
        <i :class="iconFor(s.edit.kind)" class="w-dim" />
        <span class="grow min-w-0">
          <span class="w-trunc">{{ describeEdit(s.edit) }}</span>
          <span v-if="!s.ok" class="text-xs" style="color: var(--w-warn);"> · {{ s.message }}</span>
        </span>
        <WSelect v-if="!s.ok && homes(s.edit).length" :model-value="''" style="max-width: 16rem;"
          :options="[{ value: '', label: 'Give it a new home…' }, ...homes(s.edit).map((o, i) => ({ value: String(i), label: o.label }))]"
          @update:model-value="v => v !== '' && store.replaceEdit(rehome(s.edit, homes(s.edit)[Number(v)]))" />
        <WButton size="sm" variant="ghost" icon="fas fa-undo" title="Drop this change (you can bring it back from the note)" @click="removeEdit(s.edit)">Drop</WButton>
      </div>
      <div class="w-group-label" :class="$style.historyLabel">Share</div>
      <div :class="$style.changeRow">
        <i class="fas fa-share-alt w-dim" />
        <span class="grow min-w-0 text-sm w-dim">To share this profile or bring one in, open the profile menu at the top: Share… or Import a shared filter….</span>
      </div>
      <template v-if="store.saves.value.length">
        <div class="w-group-label" :class="$style.historyLabel">Earlier saves</div>
        <div v-for="h in store.saves.value" :key="h.ts" :class="$style.changeRow">
          <i class="fas fa-history w-dim" />
          <span class="grow min-w-0 w-trunc">{{ h.label }}</span>
          <span class="w-faint text-xs w-num" :title="new Date(h.ts).toLocaleString()">{{ agoPhrase(h.ts) }}</span>
          <WButton size="sm" variant="ghost" title="Put your changes back the way they were at this save" @click="restoreSave(h.ts)">Go back to this</WButton>
        </div>
      </template>
    </div>

    <KeepAlive>
      <PreviewTab v-if="store.doc.value && tab === 'preview'" :store="store" :config="config" :anchor="panel?.el" :picks="previewPicks" @open-rule="openRule"
        @drop-pick="key => previewPicks = previewPicks.filter(p => p.key !== key)" />
    </KeepAlive>

    <!-- The tutorial (filter-tour.ts): the first-open tour, and the ? page. -->
    <TourCard v-if="tourOn" :key="tourRun" :steps="FILTER_TOUR_STEPS" :tour="FILTER_TOUR" label="Loot filter tour" :scope="`#widget-${config.wmId} `"
      :replay="tourReplay" spot need-first data-filter-tour @end="endTour" />
    <FilterHelp v-if="helpOpen" :config="config" :store="store" :top="headHeight" @close="helpOpen = false" @replay="replayTour" @show="showMe" />

    <template #footer>
      <!-- Unsaved (as on the Atlas tree): a gold frame, a stamp and a bigger
           Save, because changes do nothing in game until they're saved. -->
      <div class="flex items-center gap-2" :class="unsaved ? $style.unsavedRow : 'w-full'" data-goto-spot="editor-footer">
        <template v-if="unsaved"><span :class="$style.unsavedDot" /><span :class="$style.unsavedStamp" role="status">Unsaved</span></template>
        <!-- Short (Guy 2026-11-29): what's unsaved, hover for the list. -->
        <span v-if="unsaved && store.unsavedSteps.value.length" ref="chgEl" :class="[$style.chg, 'text-xs']" tabindex="0" data-filter-unsaved-count
          @mouseenter="openChg" @mouseleave="closeChgSoon" @focus="openChg" @blur="closeChgSoon">{{ countOf(store.unsavedSteps.value.length, 'change') }}</span>
        <Teleport to="body">
          <div v-if="chgOpen && unsaved" :class="$style.chgList" :style="chgPos" data-filter-unsaved-list data-no-item-tip="the names of your changes, not items" @mouseenter="keepChg" @mouseleave="closeChgSoon">
            <b>Since your last save</b>
            <button v-for="x in store.unsavedSteps.value.slice(0, 12)" :key="x.ts" type="button" :class="$style.chgLine" title="Open History" @click="tab = 'changes'; chgOpen = false">{{ x.label }}</button>
            <span v-if="store.unsavedSteps.value.length > 12" class="w-faint">…{{ store.unsavedSteps.value.length - 12 }} more in History</span>
          </div>
        </Teleport>
        <span class="text-xs grow w-trunc" :style="store.error.value ? 'color: var(--w-down)' : ''" :class="store.error.value ? '' : 'w-dim'">
          <template v-if="store.error.value">{{ store.error.value }}</template>
          <template v-else-if="noAppDone"><span data-filter-noapp-saved>Saved <span class="w-num">{{ noAppDone.name }}</span>{{ noAppDone.level != null ? `, ${LEVEL_NAMES[noAppDone.level]}` : '' }}{{ noAppDone.leagueStart ? ' · League start: not included' : '' }}</span></template>
          <template v-else>
            <span class="w-num" title="The file Save writes">{{ outName }}</span>
            <span v-if="config.sourceOnline" style="color: var(--w-warn);" title="Online filters can't be edited, so edits go into a local copy: pick it in game. When the online filter updates, open the editor and save again."> (local copy: won't auto-update)</span>
            <template v-if="!store.dirty.value && store.lastSaved.value"> · saved</template>
            <template v-if="store.pendingReload.value && !unsaved"> · press Reload now to use it</template>
          </template>
        </span>
        <WButton v-if="store.lastStep.value" size="sm" variant="ghost" icon="fas fa-undo" :title="`Undo: ${store.lastStep.value} (Ctrl + Z)`" data-filter-undo @click="store.undoStep()">Undo <span :class="$style.lastStep">{{ store.lastStep.value }}</span><span :class="$style.keys">Ctrl Z</span></WButton>
        <WButton v-if="unsaved && config.savedSettings" size="sm" variant="ghost" icon="fas fa-trash-alt" :class="$style.discard" title="Back to what your last save wrote; Undo brings it all back" data-filter-discard @click="discard">Discard</WButton>
        <WButton size="sm" variant="ghost" icon="fas fa-folder-open" title="Open the filter folder" aria-label="Open the filter folder" @click="openFolder" />
        <WButton v-if="noAppDone && !noAppDone.created" size="sm" variant="ghost" title="Type /itemfilter in chat now to play on the offline copy" data-filter-noapp-use @click="useNoApp">Use it now</WButton>
        <WButton v-else-if="!noAppDone" size="sm" variant="ghost" icon="fas fa-file-export" :disabled="!store.doc.value || store.exportingNoApp.value" data-goto-spot="noapp-copy" data-filter-noapp
          title="Save a copy: pick its Strictness" @click="pickNoApp">Offline copy</WButton>
        <WInfo v-if="!noAppDone" :text="NO_APP_HELP" data-filter-noapp-info />
        <WButton v-if="config.reloadViaChat && store.outputSaved.value && !unsaved" size="sm" variant="ghost" title="Type /itemfilter in chat now to reload the saved filter" @click="store.reloadInGame(true)">Reload now</WButton>
        <WButton size="sm" variant="primary" :disabled="store.saving.value || !store.doc.value" title="Ctrl + S" @click="store.save({ reloadNow: true })">{{ config.reloadViaChat ? 'Save + reload' : 'Save' }}<span v-if="unsaved" :class="$style.keys">Ctrl S</span></WButton>
      </div>
    </template>
  </WPanel>
</template>

<script setup lang="ts">
import { isPoe2Loot } from './loot-game'
import { computed, defineAsyncComponent, nextTick, onBeforeUnmount, onUnmounted, provide, ref, shallowRef, watch } from 'vue'
import { closeOnHide } from './close-on-hide'
import { WPanel, WButton, WSelect, WTabs, WToggle, WListItem, WChip, WEmpty, WKbd, WBanner, WSkeleton, WInfo, agoPhrase, openMenu, toast, vItemTip, itemRefFromName } from '../ui'
import WBackLink from '../ui/WBackLink.vue'
import ProfileSwitcher from './ProfileSwitcher.vue'
import { useWindowKeys } from '../ui/window-keys'
import { copyText } from '../ui/copy'
import LabelPreview from './LabelPreview.vue'
import ItemSearchField from './ItemSearchField.vue'
import type { SearchItem } from './item-search'
import { itemCatalog } from './item-search'
import type { FilterRarity, ItemFacts } from './item-facts'
import PreviewTab from './PreviewTab.vue'
import EquipmentTab from './EquipmentTab.vue'
import PresetsTab from './PresetsTab.vue'
import GearTab from './GearTab.vue'
import PricesTab from './PricesTab.vue'
import PriceReviewTab from './PriceReviewTab.vue'
import LookPage from './LookPage.vue'
import { CURRENCY_TYPE } from './currency-settings'
import { TURN_OFF_IDS } from './notices'
// The Loot tab loads when opened: the price check's score card shares this
// chunk, and the Loot tab's pages and grounds would ride along into memory.
const LootTab = defineAsyncComponent(() => import('./LootTab.vue'))
// The tutorial loads when it shows.
const TourCard = defineAsyncComponent(() => import('../shared/TourCard.vue'))
const FilterHelp = defineAsyncComponent(() => import('./FilterHelp.vue'))
const LootLegend = defineAsyncComponent(() => import('./LootLegend.vue'))
import { legendAsk } from './legend-ask'
import { FILTER_HELP, FILTER_TOUR, FILTER_TOUR_STEPS, SAMPLE_ITEM } from './filter-tour'
import type { HelpTile } from './filter-tour'
import { hintsOff, isHintDone, overlayOpen, retireHint } from '../shared/hints'
import { allOpen } from './all-open'
import { WEIGHT_TYPE } from './weights'
import { gearRanksAsk, takeRanksAsk } from './gear-drag'
import { GEAR_TYPE } from './gear'
import LookStrip from './LookStrip.vue'
import { LOOK_RULE_TYPE, ownActions } from './look'
import RuleBuilder from './RuleBuilder.vue'
import { RULE_TYPE, nameCheck, newRule, ruleProblem, ruleSummary } from './rules'
import type { OwnRule } from './rules'
import { LEVEL_NAMES } from './strictness'
import { choiceLabel, copyChoices } from './noapp'
import HistoryList from './HistoryList.vue'
import { exampleItem } from './example-item'
import { describeProblem } from './validate'
import StyleEditor from './StyleEditor.vue'
import type { LootFilterStore } from './store'
import { countOf } from './store'
import { levelsOn, outputName } from './widget'
import type { LootFilterWidget } from './widget'
import { OWN_RULE_TYPE, addEdit, conditionSignature, describeEdit, moveTargets, nextEditId, readStyle, rehome, rehomeOptions } from './edits'
import { basePrice, livePriceMoves } from './economy'
import { baseTipRef } from './base-tip'
import type { RehomeOption } from './edits'
import type { FilterEdit, StylePatch } from './edits'
import { ruleLabel, tierName } from './parse'
import type { FilterBlock, FilterCondition, Visibility } from './parse'
import { tierLabel } from './names'
import { tierMoveEntries as sharedTierMoveEntries, useTierMove } from './tier-move'
import AddItemField from './AddItemField.vue'
import TierItemChips from './TierItemChips.vue'
import RuleNav from './RuleNav.vue'
import { navStamp } from './nav'
import StackScale from './StackScale.vue'
import { STACK_MAX, cleanStackSize, stackLadder, tierStack, unreachableTiers } from './stack'
import { baseIcon, cssColour } from './label-style'
import NumberLine from './NumberLine.vue'
import ClusterPriceBand from './ClusterPriceBand.vue'
import { CLUSTER_PRICE_TYPE } from './cluster-prices'
import { clusterPrices as clusterPricesRef, clusterPricesError as clusterPricesErrorRef, clusterPricesFor } from './cluster-ninja'
import { NUMBER_KEYS, boundOf, numberChecks } from './numbers'
import type { NumberBound } from './edits'
import { axisName, buildLadder, conditionWords, distinctWords, markName, markWhen, rangeText, sharedConditions, showFrom, showFromChanges } from './ladder'
import type { Ladder } from './ladder'
import type { AddResult } from './groups'
import { alsoShownBy, buildTree, byPrice, groupName, pickBases } from './groups'
import type { GroupNode, TierNode } from './groups'
import { hostRequest } from '../shared/host'
import { flashLevellingSpot } from './levelling-spot'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  // Group/tier to show first (from the sample card).
  focus?: { type: string, tier: string, itemClass?: string } | null
  // A tab to show (from the dock card). A new object each time.
  openTab?: { tab: 'prices' | 'currency' | 'changes' | 'gear' | 'weights' | 'preview' } | null
}>()

const emit = defineEmits<{ (e: 'close' | 'tab-opened'): void, (e: 'paste-item', text: string): void }>()

// Pasting a copied item finds its rule, like the hotkey does in game.
function onSearchPaste (e: ClipboardEvent) {
  const text = e.clipboardData?.getData('text') ?? ''
  if (!text.startsWith('Item Class:')) return
  e.preventDefault()
  emit('paste-item', text)
}

const tabFocus = ref<string | null>(null)
// The tab a jump's focus is for. Kept until another tab opens: the Loot tab
// is a lazy chunk that mounts after the next tick, so a focus cleared then
// never reached it (Guy 2026-11-28: Go to rule opened Currency, not Gems).
let focusTab: string | null = null
// Loot, Gear, Style, Preview and History (Guy's layout A, 2026-11-28). With
// our own filter "rules" has no tab: it is the file's own rule list, where a
// jump lands only when no page owns the rule. A filter file that isn't ours
// also gets Rules, Drop tiers, Presets and Prices, which edit that file.
const tab = ref<'rules' | 'preview' | 'legend' | 'currency' | 'weights' | 'style' | 'presets' | 'gear' | 'prices' | 'changes'>(props.config.ownBase === true ? 'currency' : 'rules')
// Base ranks is a section of the Gear tab.
function openRanks () {
  tabFocus.value = 'ranks'
  tab.value = 'weights'
  nextTick(() => { tabFocus.value = null }).catch(() => {})
}
watch(gearRanksAsk, () => { if (takeRanksAsk('tab')) openRanks() }, { immediate: true })
const search = ref('')
// The Loot tab's pages filter their rows by this one field (Guy's pick A,
// WOKEPOET-1093): no second search box on the page.
provide('lootSearch', search)
const selType = ref<string | null>(null)
const selTier = ref<string | null>(null)
// Bases picked in the selected tier (shift-click adds), to move or drag.
const picked = ref<string[]>([])
const lastPicked = ref<string | null>(null)
// The look controls change the picked items, not the tier.
const bulkLook = ref(false)
watch(picked, (list) => { if (!list.length) bulkLook.value = false })
const dragOver = ref<string | null>(null)
// The own rule open in the rule builder.
const editingRuleId = ref<number | null>(null)
const editingRule = computed(() => props.config.rules.find(r => r.id === editingRuleId.value) ?? null)

function baseTip (base: string) {
  return baseTipRef(props.store.prices.breakdown.value, props.config.safetyNet.minChaos, selType.value ?? '', base)
}

// Today's price of a base, in groups poe.ninja prices.
function priceOf (base: string): number | null {
  return basePrice(props.store.prices.lookup.value, selType.value, base)
}
const tierItems = computed(() => byPrice(tier.value?.bases ?? [], priceOf))

const tree = computed(() => props.store.doc.value ? buildTree(props.store.doc.value) : [])
// Your made rules have their own row above the list.
// The cluster price rules live on the Cluster page (ClusterPriceBand), not as a group of their own.
const hasClusterPage = computed(() => tree.value.some(x => x.groups.some(g => g.type === CLUSTER_GROUP)))
const navTree = computed(() => tree.value.map(x => ({ ...x, groups: x.groups.filter(g => g.type !== RULE_TYPE && !(g.type === CLUSTER_PRICE_TYPE && hasClusterPage.value)) })).filter(x => x.groups.length))
const allGroups = computed(() => tree.value.flatMap(s => s.groups))
const group = computed<GroupNode | null>(() => allGroups.value.find(g => g.type === selType.value) ?? null)
const tier = computed<TierNode | null>(() => group.value?.tiers.find(t => t.tier === selTier.value) ?? null)
// An undo can take a picked item off the tier.
watch(tierItems, (list) => {
  if (picked.value.some(b => !list.includes(b))) picked.value = picked.value.filter(b => list.includes(b))
})
const isOwnGroup = computed(() => selType.value === OWN_RULE_TYPE)
// What a rule may name: the game refuses a whole filter over a name it doesn't know.
const ruleNames = computed(() => nameCheck(props.store.doc.value))
// The search box shows items as they drop where you are now.
const searchAreaLevel = computed(() => props.store.areaLevel.value ?? props.config.fallbackAreaLevel)
// Items searched on the Preview tab lie on its ground, newest first, a few at most.
const previewPicks = shallowRef<Array<{ key: string, item: SearchItem, rarity: FilterRarity, facts?: ItemFacts }>>([])
function dropPick (p: { item: SearchItem, rarity: FilterRarity, facts?: ItemFacts }) {
  // A pasted copy is its own drop, apart from the plain base.
  const key = p.facts ? `pasted|${Date.now()}` : `${p.item.kind}|${p.item.name}|${p.item.gear ? p.rarity : ''}`
  previewPicks.value = [{ key, ...p }, ...previewPicks.value.filter(x => x.key !== key)].slice(0, 6)
}
const targets = computed(() => props.store.doc.value && selType.value ? moveTargets(props.store.doc.value, selType.value) : [])
const outName = computed(() => props.config.sourceName || levelsOn(props.config) ? outputName(props.config) : '—')

// The dock icon's notices (prices, safety net): on or off as a set.
const dockNotice = computed(() => !TURN_OFF_IDS.every(id => props.config.noticesOff.includes(id)))
function setDockNotice (on: boolean) {
  props.config.noticesOff = on
    ? props.config.noticesOff.filter(id => !TURN_OFF_IDS.includes(id))
    : [...new Set([...props.config.noticesOff, ...TURN_OFF_IDS])]
}

// Stored moves only count while re-tiering is on: otherwise they aren't applied.
const activePriceMoves = computed(() => props.config.priceTiers.on ? livePriceMoves(props.config.priceTiers.moves).length : 0)

const ours = computed(() => props.config.ownBase === true)
const tabOptions = computed(() => [
  { value: 'currency', label: 'Loot', title: 'Everything that drops, by what it is worth, with your own rules first' },
  { value: 'weights', label: 'Gear', title: isPoe2Loot() ? 'Rare gear, charms and flasks by a score you tune, and base ranks' : 'Rare gear, flasks and tinctures by a score you tune, base ranks and special gear' },
  { value: 'style', label: 'Style', title: 'The look and sound of the whole filter' },
  ...(ours.value
    ? [{ value: 'prices', label: 'Price updates', count: props.store.reviewCount.value || undefined, title: 'How your filter follows poe.ninja prices: by itself or asking you first, and what moved each day' }]
    : [
        { value: 'rules', label: 'Rules', title: 'This filter file\'s own rules' },
        { value: 'gear', label: 'Drop tiers', count: props.config.presets.gear.on ? '✓' : undefined, title: 'Which magic and rare gear shows, by rank, rarity and drop tier' },
        { value: 'presets', label: 'Presets', count: Object.entries(props.config.presets).filter(([k, x]) => k !== 'look' && k !== 'gear' && k !== 'weights' && k !== 'currency' && k !== 'clusterPrices' && x.on).length || undefined },
        { value: 'prices', label: 'Prices', count: props.store.plan.value?.moves.length || undefined }
      ]),
  { value: 'preview', label: 'Preview' },
  // The Loot and Gear looks, on any filter (their rules go above the file's).
  { value: 'legend', label: 'Legend', title: 'Every class from Small to Tink, with its map icon' },
  // Price moves are changes to your filter too.
  { value: 'changes', label: 'History', count: props.config.edits.length + activePriceMoves.value || undefined }
])
// Back to Loot when the profile switches to our own filter on a file's tab.
watch(ours, o => { if (o && (tab.value === 'rules' || tab.value === 'presets' || tab.value === 'gear')) tab.value = 'currency' })

// Online filters are keyed "online:<id>" in the picker,
// our own filter "own".
const sourceKey = computed(() => props.config.ownBase ? 'own' : props.config.sourceOnline ? `online:${props.config.sourceName}` : props.config.sourceName)

interface BannerAction { label: string, run: () => void, primary?: boolean }
const banner = computed<{ text: string, tone: 'warn' | 'info', actions: BannerAction[] } | null>(() => bannerOf())
function bannerOf (): { text: string, tone: 'warn' | 'info', actions: BannerAction[] } | null {
  const s = props.store
  const failed = s.failed.value.length
  const review = { label: 'Review changes', run: () => { tab.value = 'changes' } }
  if (s.updatedSinceSave.value) {
    const total = s.statuses.value.length
    return { tone: 'warn', actions: [review], text: `NeverSink ${s.baseVersion.value} found (you last saved against ${props.config.lastVersion}). ${total - failed} of ${total} changes reapplied${failed ? `, ${failed} need a new home under Changes` : ''}. Save to update the game's copy.` }
  }
  if (failed) return { tone: 'warn', actions: [review], text: `${failed} change${failed > 1 ? 's need' : ' needs'} a new home in this filter version. See Changes.` }
  if (s.problems.value.length) return { tone: 'warn', actions: [review], text: 'The game would reject this filter as it is. See Changes for the rule to fix.' }
  if (s.gameFilter.value.loaded === false) {
    return { tone: 'warn', actions: [], text: 'The game couldn\'t load your filter last time it tried. Save again; the syntax check will name the rule if one is broken.' }
  }
  if (s.wrongFilterInGame.value) {
    return {
      tone: 'warn',
      text: `Your changes won't show in game: it's using "${s.gameFilter.value.name}", not your saved copy "${outName.value.replace(/\.filter$/i, '')}".`,
      actions: props.config.reloadViaChat ? [{ label: 'Use mine in game', primary: true, run: () => s.reloadInGame(true) }] : []
    }
  }
  return null
}

function homes (edit: FilterEdit): RehomeOption[] {
  return props.store.doc.value ? rehomeOptions(props.store.doc.value, edit).slice(0, 40) : []
}

function shortName (g: GroupNode): string {
  if (g.type.startsWith('untagged:')) return g.tiers.length > 1 ? `${g.tiers.length} rules` : 'Rule'
  return groupName(g.type)
}

function firstLive (t: TierNode) {
  return t.blocks.find(b => !b.disabled) ?? t.blocks[0]
}

// A rule with no item list previews a real item it can catch, when the game
// data has one that fits; else its class name.
function previewName (t: TierNode): string {
  const doc = props.store.doc.value
  const example = doc ? exampleItem(firstLive(t), doc) : null
  if (example) return example
  const cls = firstLive(t).conditions.find(c => c.key === 'Class')
  return cls?.values[0] ?? 'Item'
}

// ---- ladder view ----

const EMPTY_LADDER: Ladder = { axis: null, rows: [], marks: [], specials: [], cut: null }
const lad = computed<Ladder>(() => group.value ? buildLadder(group.value.tiers) : EMPTY_LADDER)
const sharedConds = computed(() => group.value ? sharedConditions(group.value.tiers) : new Set<string>())
// NeverSink's sub-groups (maps->influenced under maps), linked under specials.
const subGroups = computed(() => group.value ? allGroups.value.filter(g => g.type.startsWith(`${group.value!.type}->`)) : [])
// Clicking a band or mark edits all its tiers, unless asked for just one.
// The tier picked out of its band to change alone; any other pick ends it.
const soloTier = ref<string | null>(null)
const band = computed<TierNode[] | null>(() => {
  if (!selTier.value || soloTier.value === selTier.value || isOwnGroup.value) return null
  const has = (ts: TierNode[]) => ts.length > 1 && ts.some(t => t.tier === selTier.value)
  return lad.value.rows.find(r => has(r.tiers))?.tiers ?? lad.value.marks.find(m => has(m.tiers))?.tiers ?? null
})
const bandIsMark = computed(() => Boolean(band.value && lad.value.marks.some(m => m.tiers === band.value)))

function pickRow (tiers: TierNode[]) {
  selTier.value = tiers[0].tier
  picked.value = []
  soloTier.value = null
}

function rowConditions (t: TierNode): string {
  // Rules listed with their numbers up front: those and, under a heading for
  // its items, the item names aren't said twice.
  const row = lad.value.rows.find(r => r.tiers.includes(t))
  const skip = !lad.value.axis && hasNumbers.value && numbersEditable(t)
    ? (c: FilterCondition) => boundOf(c) != null || (Boolean(row?.section) && c.key === 'BaseType')
    : undefined
  return distinctWords(t, sharedConds.value, lad.value.axis, skip).join(' · ')
}

// The group's rules differ by numbers (passives, item level): rows lead with them.
// Your own rules and the safety net (woke->) hold copies and keep their words.
const hasNumbers = computed(() => !isOwnGroup.value && !selType.value?.startsWith('woke->') && !isSwitchGroup.value && lad.value.rows.some(r => numberChecks(firstLive(r.tiers[0]).conditions).length > 0))

// Your own rules and the safety net hold copies: those change with what made them.
function numbersEditable (t: TierNode, orGroup = false): boolean {
  if (!selType.value || selType.value.startsWith('woke->')) return false
  return numberChecks(firstLive(t).conditions).length > 0 || (orGroup && hasNumbers.value)
}

const CLUSTER_GROUP = 'jewels->cluster'
const clusterPrices = computed(() => clusterPricesRef.value)
const clusterPricesError = computed(() => clusterPricesErrorRef.value)

const BOUND_OPTIONS = [
  { value: 'min', label: 'at least' },
  { value: 'max', label: 'at most' },
  { value: 'exact', label: 'exactly' }
]

// The side panel's number fields: NeverSink's rules (yours and the net hold
// copies), not hide-only switches, and rules that check a number or whose
// group does.
const numberPanel = computed(() => Boolean(tier.value) && !isOwnGroup.value && !isSwitchGroup.value && numbersEditable(tier.value!, true))

const addNumberOptions = computed(() => {
  const have = new Set(tier.value ? numberChecks(firstLive(tier.value).conditions).map(c => c.key) : [])
  return [{ value: '', label: '+ Check another number' }, ...Object.entries(NUMBER_KEYS).filter(([k]) => !have.has(k)).map(([value, s]) => ({ value, label: s.label }))]
})

function addNumber (t: TierNode, key: string) {
  const spec = NUMBER_KEYS[key]
  if (spec) setNumber(t, key, 'min', spec.min)
}

function changeBound (t: TierNode, key: string, from: NumberBound, value: number, to: NumberBound) {
  const type = selType.value
  if (from === to || !type) return
  const label = NUMBER_KEYS[key].label
  // Already has that bound: one rule can't say "at most" twice.
  if (numberChecks(firstLive(t).conditions).some(c => c.key === key && c.bound === to)) {
    toast(`${label} already has an "${BOUND_OPTIONS.find(o => o.value === to)!.label}" here: change or remove that one`, { anchor: panel.value?.el })
    return
  }
  const dropsRange = to === 'exact' && numberChecks(firstLive(t).conditions).filter(c => c.key === key).length > 1
  const undo = props.store.changeWithUndo(c => {
    c.edits = c.edits.filter(e => !(e.kind === 'number' && e.type === type && e.tier === t.tier && e.key === key && (e.bound === from || e.bound === to)))
    const src = (b: NumberBound) => props.store.sourceNumber(type, t.tier, key, b)
    if (src(from) != null) c.edits = addEdit(c.edits, { id: nextEditId(), kind: 'number', type, tier: t.tier, key, bound: from, value: null })
    if (src(to) !== value) c.edits = addEdit(c.edits, { id: nextEditId(), kind: 'number', type, tier: t.tier, key, bound: to, value })
  })
  toast(`${label}: ${BOUND_OPTIONS.find(o => o.value === to)!.label} ${value}${dropsRange ? ', in place of the range' : ''}`, { anchor: panel.value?.el, undo })
}

// Esc puts the field back and leaves it, without closing the editor.
function resetField (e: Event, was: number) {
  const input = e.target as HTMLInputElement
  input.value = String(was)
  input.blur()
}

function onNumberField (t: TierNode, key: string, bound: NumberBound, was: number, e: Event) {
  const input = e.target as HTMLInputElement
  const spec = NUMBER_KEYS[key]
  const n = Math.round(Number(input.value))
  if (input.value.trim() === '' || !Number.isFinite(n)) { input.value = String(was); return }
  const v = Math.min(spec.max, Math.max(spec.min, n))
  input.value = String(v)
  setNumber(t, key, bound, v)
}

// A rule with no numbers among rules that have them: it takes what's left.
function catchAllText (r: { tiers: TierNode[], section: string | null }): string {
  const others = lad.value.rows.filter(x => x.section === r.section && x.tiers[0] !== r.tiers[0])
  return others.some(x => numberChecks(firstLive(x.tiers[0]).conditions).length) ? 'Everything else' : tierName(firstLive(r.tiers[0]))
}

// Sets one number bound on a tier. Back to what NeverSink has is no edit.
function setNumber (t: TierNode, key: string, bound: NumberBound, value: number | null) {
  const type = selType.value
  if (!type || type.startsWith('woke->')) return
  const checks = numberChecks(firstLive(t).conditions)
  const now = checks.find(c => c.key === key && c.bound === bound)?.value ?? null
  // A lowest above the highest (or the other way) catches nothing: stop at the other end.
  const lo = checks.find(c => c.key === key && c.bound === 'min')?.value
  const hi = checks.find(c => c.key === key && c.bound === 'max')?.value
  if (value != null && bound === 'min' && hi != null && value > hi) {
    value = hi
    toast(`${NUMBER_KEYS[key].label} can't start above ${hi}, where this rule stops`, { anchor: panel.value?.el })
  } else if (value != null && bound === 'max' && lo != null && value < lo) {
    value = lo
    toast(`${NUMBER_KEYS[key].label} can't stop below ${lo}, where this rule starts`, { anchor: panel.value?.el })
  }
  if (now === value) return
  const mine = props.config.edits.find(e => e.kind === 'number' && e.type === type && e.tier === t.tier && e.key === key && e.bound === bound)
  if (mine && props.store.sourceNumber(type, t.tier, key, bound) === value) props.store.removeEdit(mine.id)
  else props.store.edit({ kind: 'number', type, tier: t.tier, key, bound, value })
}

// Rows whose order label is the same ("item level 82+" twice): they get
// their rule's name under it, so they can be told apart.
const sameRangeRows = computed(() => {
  const seen = new Set<string>()
  const twice = new Set<string>()
  for (const r of lad.value.rows) {
    const k = rangeText(lad.value.axis, r.range)
    if (seen.has(k)) twice.add(k)
    seen.add(k)
  }
  return twice
})

// A rule that catches a whole class (Tinctures, Utility Flasks): its bases,
// so each can be hidden on its own with an own rule. Not for big classes.
const CLASS_BASES_MAX = 60
// Game data loads a moment after start: look again until the catalog is there.
const catalogTick = ref(0)
let catalogTimer: ReturnType<typeof setTimeout> | undefined
onUnmounted(() => { clearTimeout(catalogTimer) })
const classBases = computed<string[]>(() => {
  const t = tier.value
  // Off or hidden: nothing of it shows, so there's nothing to pick from.
  if (!t || t.bases.length || isOwnGroup.value || t.disabled || firstLive(t).visibility === 'Hide') return []
  const cls = firstLive(t).conditions.find(c => c.key === 'Class' && c.op === '==')?.values
  if (!cls?.length) return []
  // Read so a later tick looks again.
  if (catalogTick.value < 0) return []
  const catalog = itemCatalog()
  if (!catalog.length) {
    clearTimeout(catalogTimer)
    catalogTimer = setTimeout(() => { catalogTick.value++ }, 500)
    return []
  }
  const names = [...new Set(catalog.filter(i => i.kind === 'Base' && i.itemClass && cls.includes(i.itemClass)).map(i => i.baseType))].sort()
  return names.length <= CLASS_BASES_MAX ? names : []
})

function toggleClassBase (base: string) {
  const type = selType.value
  const t = tier.value
  if (!type || !t) return
  const own = props.config.edits.find(e => e.kind === 'item' && e.type === type && e.tier === t.tier && e.base === base)
  if (own) {
    const undo = props.store.removeEdit(own.id)
    toast(`${base} back to this rule`, { anchor: panel.value?.el, undo })
    return
  }
  const undo = props.store.editWithUndo({ kind: 'item', type, tier: t.tier, base, visibility: 'Hide', patch: {}, anchor: conditionSignature(firstLive(t)) })
  toast(`Hid ${base}`, { anchor: panel.value?.el, undo })
}

function rowTitle (t: TierNode): string {
  const lines = firstLive(t).conditions.map(conditionWords)
  if (t.bases.length) lines.push(t.bases.slice(0, 15).join(' · ') + (t.bases.length > 15 ? ` +${t.bases.length - 15}` : ''))
  return lines.join('\n')
}

function rowBases (tiers: TierNode[]): string[] {
  return tiers.length === 1 ? tiers[0].bases : [...new Set(tiers.flatMap(t => t.bases))]
}

function basesText (bases: string[]): string {
  if (bases.length <= 2) return bases.filter(b => !baseIcon(b)).join(', ')
  return `${bases.length} items`
}

// One tier of a band, edited alone.
function pickSolo (t: TierNode) {
  selTier.value = t.tier
  picked.value = []
  soloTier.value = t.tier
}

function markSwatch (look: StylePatch) {
  return {
    background: look.background ? cssColour(look.background) : 'var(--w-panel)',
    borderColor: look.border ? cssColour(look.border) : 'transparent',
    color: look.text ? cssColour(look.text) : undefined
  }
}

// A NeverSink group of hide-only rules (Maps to hide): on/off switches, not
// a ladder with looks nobody sees.
const isSwitchGroup = computed(() => Boolean(group.value) && !isOwnGroup.value && !group.value!.type.startsWith('woke->') &&
  // As NeverSink ships it: hiding every tier yourself mustn't turn a ladder into switches.
  group.value!.tiers.every(t => props.store.sourceVisibility(group.value!.type, t.tier) === 'Hide'))

function setRuleOn (t: TierNode, on: boolean) {
  const type = selType.value
  if (!type || on === !t.disabled) return
  // Back to how NeverSink has it is no change at all.
  const prev = props.config.edits.find(e => e.kind === 'visibility' && e.type === type && e.tier === t.tier && e.on !== undefined)
  if (prev) props.store.removeEdit(prev.id)
  else props.store.edit({ kind: 'visibility', type, tier: t.tier, visibility: firstLive(t).visibility, on })
}

// "Show from T16": one pick sets every tier, folded or not, so nobody has to
// split a band in the side panel to hide part of it.
const showFromList = computed(() => showFrom(lad.value))
const showFromOptions = computed(() => [
  ...(showFromList.value.at == null ? [{ value: 'mixed', label: 'Mixed' }] : []),
  ...showFromList.value.tiers.map((x, i) => ({ value: String(i), label: i === showFromList.value.tiers.length - 1 ? `${x.label} (all)` : x.label })),
  { value: '-1', label: 'Nothing (hide all)' }
])

function setShowFrom (v: string) {
  const type = selType.value
  if (!type || v === 'mixed') return
  const changes = showFromChanges(showFromList.value, Number(v))
  if (!changes.length) return
  const undo = props.store.editsWithUndo(changes.map(c => ({ kind: 'visibility' as const, type, tier: c.tier, visibility: c.visibility })))
  const pick = showFromList.value.tiers[Number(v)]
  toast(pick ? `Showing ${groupName(type)} from ${pick.label}` : `Hiding all ${groupName(type)}`, { anchor: panel.value?.el, undo })
}

// Where a rule sits: the game checks rules top to bottom and the first match
// wins, so the useful facts are its place and how many above list its items.
function placeText (t: TierNode): string {
  const doc = props.store.doc.value
  if (!doc) return ''
  const live = doc.blocks.filter(b => !b.disabled && !b.continue)
  const first = t.blocks[0]
  const at = live.findIndex(b => b.index >= first.index)
  const place = t.disabled
    ? `Off, would sit at rule ${at < 0 ? live.length + 1 : at + 1} of ${live.length}`
    : `Rule ${at + 1} of ${live.length}${t.blocks.length > 1 ? ` (${t.blocks.length} rules)` : ''}`
  if (!t.bases.length) return `${place} · checked top to bottom, first match wins`
  const mine = new Set(t.bases)
  const above = live.filter(b => b.index < first.index && !(b.type === selType.value && b.tier === t.tier) &&
    b.conditions.some(c => c.key === 'BaseType' && c.op === '==' && c.values.some(v => mine.has(v)))).length
  return above ? `${place} · ${above} rule${above === 1 ? '' : 's'} above list some of these items and are checked first` : `${place} · no rule above lists these items`
}

// Why a rule is commented out, in the words a player knows.
function offWhy (t: TierNode): string {
  const type = selType.value
  if (emptied(t)) return 'Every item was moved out of it'
  if (type && props.config.edits.some(e => e.kind === 'visibility' && e.type === type && e.tier === t.tier && e.on === false)) return 'You turned this off'
  if (levelsOn(props.config)) return `Our filter leaves this out at ${LEVEL_NAMES[props.config.neversink.level]}`
  return 'Off in the filter file'
}

// Uncomments every tier of a row (one undo for a folded band).
function setRowOn (tiers: TierNode[]) {
  const type = selType.value
  if (!type) return
  const off = tiers.filter(t => t.disabled && !emptied(t))
  if (!off.length) return
  // One "on" edit per tier, in one step: it replaces your own "off" (keeping the
  // Show or Hide it carried), and still works if NeverSink has it off as well.
  props.store.editsWithUndo(off.map(t => {
    const mine = props.config.edits.find(e => e.kind === 'visibility' && e.type === type && e.tier === t.tier && e.on === false)
    return { kind: 'visibility' as const, type, tier: t.tier, visibility: mine?.kind === 'visibility' ? mine.visibility : firstLive(t).visibility, on: true }
  }))
}

// Every item was moved out (by you or by prices): turning it on would leave a
// rule with an empty item list, which the game rejects.
function emptied (t: TierNode): boolean {
  return t.blocks.some(b => b.conditions.some(c => c.key === 'BaseType' && !c.values.length))
}

function setRowShown (tiers: TierNode[], show: boolean) {
  const type = selType.value
  if (!type) return
  const visibility: Visibility = show ? 'Show' : 'Hide'
  if (isOwnGroup.value) {
    for (const t of tiers) {
      const own = ownEditFor(t)
      if (own) props.store.edit({ ...own, visibility, patch: {} })
    }
    return
  }
  props.store.editsWithUndo(tiers.map(t => ({ kind: 'visibility' as const, type, tier: t.tier, visibility })))
}

const copyFrom = computed(() => group.value
  ? group.value.tiers.filter(t => t.tier !== selTier.value && !t.tier.startsWith('#')).map(t => ({ tier: t.tier, look: readStyle(ownActions(firstLive(t))) as StylePatch }))
  : [])

function selectGroup (type: string) {
  selType.value = type
  // The top of the ladder, not a mark that happens to come first in the file.
  selTier.value = lad.value.rows[0]?.tiers[0]?.tier ?? group.value?.tiers[0]?.tier ?? null
  picked.value = []
}

// Where a jump came from, for Back and the mouse's back button.
interface Place { tab: typeof tab.value, type: string | null, tier: string | null, search: string, stamp: number }
const trail = ref<Place[]>([])

function rememberPlace () {
  trail.value = [...trail.value.slice(-19), { tab: tab.value, type: selType.value, tier: selTier.value, search: search.value, stamp: navStamp() }]
}

// The back link names where it goes: the rule type, else the tab.
const backTo = computed(() => {
  const place = trail.value[trail.value.length - 1]
  if (!place) return 'Back'
  if (place.tab === 'rules' && place.type) return groupName(place.type)
  return tabOptions.value.find(o => o.value === place.tab)?.label || 'Back'
})
function goBack () {
  const place = trail.value[trail.value.length - 1]
  if (!place) return
  trail.value = trail.value.slice(0, -1)
  tab.value = place.tab
  selType.value = place.type
  selTier.value = place.tier
  search.value = place.search
  picked.value = []
}

// The mouse's back button undoes the newest of a jump or a folder step in the
// rule list; forward redoes folder steps.
const ruleNav = ref<InstanceType<typeof RuleNav> | null>(null)
const lootTab = ref<{ lastStep: () => number, back: () => void } | null>(null)
// Ctrl + Z / Y step the filter's changes while this window is up; Ctrl + S
// saves (and reloads) from inside it, a field too, never with nothing to save
// (it'd type /itemfilter).
const windowKeys = useWindowKeys(() => panel.value?.el, {
  undo: () => { props.store.undoStep() },
  redo: () => { props.store.redoStep() },
  save (repeat) {
    if (!repeat && unsaved.value && props.store.doc.value && !props.store.saving.value) props.store.save({ reloadNow: true }).catch(() => {})
  },
  back () {
    const jump = trail.value[trail.value.length - 1]
    // The Loot tab's own page steps (a row on Always on opened its page),
    // when they're newer than the editor's last jump.
    const loot = tab.value === 'currency' ? lootTab.value : null
    const lootStep = loot?.lastStep() ?? 0
    if (loot && lootStep && lootStep > (jump?.stamp ?? 0)) { loot.back(); return }
    const onRules = tab.value === 'rules' && ruleNav.value
    if (jump && (!onRules || jump.stamp > ruleNav.value!.lastStep())) goBack()
    else if (onRules) ruleNav.value!.back()
  },
  forward () {
    if (tab.value === 'rules') ruleNav.value?.forward()
  }
}, { shown: () => props.config.wmWants === 'show', undoAnywhere: true })

// The footer's "N changes": hover lists them (Guy 2026-11-29), above the
// footer, outside the panel so nothing clips it.
const chgEl = ref<HTMLElement | null>(null)
const chgOpen = ref(false)
onBeforeUnmount(closeOnHide(() => { chgOpen.value = false }))
const chgPos = ref<Record<string, string>>({})
let chgTimer: ReturnType<typeof setTimeout> | undefined
function openChg () {
  clearTimeout(chgTimer)
  const r = chgEl.value?.getBoundingClientRect()
  if (!r) return
  chgPos.value = { left: `${Math.round(r.left)}px`, bottom: `${Math.round(window.innerHeight - r.top + 6)}px` }
  chgOpen.value = true
}
function keepChg () { clearTimeout(chgTimer) }
function closeChgSoon () {
  clearTimeout(chgTimer)
  chgTimer = setTimeout(() => { chgOpen.value = false }, 200)
}
onUnmounted(() => clearTimeout(chgTimer))

// Discard (Guy's F1, 2026-11-29): back to the last save at once, with Undo.
function discard () {
  const n = props.store.unsavedSteps.value.length
  const undo = props.store.discardUnsaved()
  if (undo) toast(`Discarded ${n ? countOf(n, 'change') : 'your changes'}, back to your last save`, { anchor: panel.value?.el, undo })
}

// A jump to a rule can carry the item and the block that caught it, so a Loot
// step rule (one rule for many sections) opens the item's own row.
interface RuleJump { type: string, tier: string | null, base?: string, facts?: ItemFacts | null, block?: FilterBlock | null, levelling?: boolean, itemClass?: string }

function openRule (rule: RuleJump) {
  if (ours.value) { openOwn(rule, true).catch(() => {}); return }
  if (rule.tier) jumpTo(rule.type, rule.tier, rule.base)
  else { rememberPlace(); search.value = ''; tab.value = 'rules'; selectGroup(rule.type) }
}

function jumpTo (type: string, t: string, base?: string) {
  if (ours.value) { openRule({ type, tier: t, base }); return }
  rememberPlace()
  goTo(type, t, base)
}

function goTo (type: string, t: string, base?: string) {
  search.value = ''
  tab.value = 'rules'
  selType.value = type
  selTier.value = t
  picked.value = base ? [base] : []
  // Alt+F, search and jumps land on the row itself, even far down a long group.
  nextTick(() => {
    const el = panel.value?.el as HTMLElement | undefined
    el?.querySelector(`[data-tiers~="${CSS.escape(t)}"]`)?.scrollIntoView({ block: 'nearest' })
  }).catch(() => {})
}

watch(() => props.focus, (f) => {
  if (!f) return
  // The Drop tiers table's own rules live on that tab, while it has one.
  if (f.type === GEAR_TYPE && !ours.value) { tab.value = 'gear'; return }
  if (openOnTab(f)) return
  // Our own filter has no Rules page: Alt+F's other rules land where they live.
  if (ours.value) { openOwn({ type: f.type, tier: f.tier, itemClass: f.itemClass }).catch(() => {}); return }
  goTo(f.type, f.tier)
}, { immediate: true })

// A Loot, Gear or Drop tiers rule opens on its tab. The rule's tier says which
// page (Alt+F's "Open on the Loot tab"); once, so opening the tab later starts
// where it always does. The old Drop tiers table's rules open on Rare gear;
// special gear's rows are on the Gear tab (Guy's pick B).
function openOnTab (f: { type: string, tier: string | null }): boolean {
  if (f.type !== GEAR_TYPE && f.type !== WEIGHT_TYPE && f.type !== CURRENCY_TYPE) return false
  const at = f.type === GEAR_TYPE ? 'rares' : f.tier || null
  const to = f.type === CURRENCY_TYPE && !/^cat:sg[a-z]+:/.test(f.tier ?? '') ? 'currency' : 'weights'
  // The same row again (the search box on the Loot tab): clear it first, so
  // the tab sees a change and scrolls there once more.
  if (tab.value === to && tabFocus.value === at && at) { tabFocus.value = null; nextTick(() => { tabFocus.value = at }).catch(() => {}) } else tabFocus.value = at
  tab.value = to
  focusTab = to
  return true
}

// Where a rule opens on our own filter (Guy's pick A, WOKEPOET-763). It has no
// Rules page (that's the filter-file editor), so every jump lands on the tab
// that owns the item: a Loot step rule on the item's own row, as Alt+F's Go to
// rule does, levelling on Loot › Levelling, your rules on Your rules, the
// look on Style. A rule with no page of its own says so and stays put.
// A newer jump wins over one still loading the Loot row lookup.
let jumpSeq = 0
async function openOwn (r: RuleJump, remember = false) {
  const seq = ++jumpSeq
  let type = r.type
  let tier = r.tier
  let block = r.block ?? null
  // An item's own rule (Always show / Hide from Preview or Alt+F) belongs to
  // the rule it was made from.
  const made = type === OWN_RULE_TYPE && block?.editId != null ? props.config.edits.find((e): e is Extract<FilterEdit, { kind: 'item' }> => e.id === block!.editId && e.kind === 'item') : undefined
  if (made) { type = made.type; tier = made.tier; block = block && { ...block, type, tier } }
  const toLevelling = r.levelling || type === 'woke->levelling' || type === 'woke->build'
  if (toLevelling) { type = CURRENCY_TYPE; tier = 'levelling' } else if (type === CURRENCY_TYPE && /^s[0-5]$/.test(tier ?? '') && r.facts && block) {
    const { lootPlaceOf } = await import('./loot-place')
    if (seq !== jumpSeq) return
    const p = lootPlaceOf(props.store, r.facts, block)
    if (p) tier = `cat:${p.cat}:${p.name}`
  }
  if (type === RULE_TYPE) { type = CURRENCY_TYPE; tier = 'own' }
  const lands = type === LOOK_RULE_TYPE || type === GEAR_TYPE || type === WEIGHT_TYPE || type === CURRENCY_TYPE
  // Back and a cleared search only when it goes somewhere.
  // A jump from the Loot tab to another Loot page: the Loot tab keeps that
  // step itself, so mouse back has no dead press (reviewer 2026-11-30).
  if (lands) { if (remember && !(type === CURRENCY_TYPE && tab.value === 'currency')) rememberPlace(); search.value = '' }
  if (type === LOOK_RULE_TYPE) { tab.value = 'style'; return }
  if (openOnTab({ type, tier })) {
    // The page opens at its top; the reason a levelling gear rule hides an
    // item is its class's tile in Your build (Guy 13 Dec: "generic filter window").
    const cls = r.itemClass ?? r.facts?.itemClass
    if (r.type === 'woke->levelling' && cls) flashLevellingSpot(cls)
    return
  }
  toast(`${ruleLabel(r.type, r.tier)} has no page of its own`, { anchor: panel.value?.el })
}

watch(tab, t => { if (focusTab && t !== focusTab) { focusTab = null; tabFocus.value = null } })

watch(() => props.openTab, (t) => {
  if (!t) return
  if (t.tab === 'weights' || (t.tab === 'gear' && ours.value)) {
    // Rare gear (What's new "Show me"), whichever Gear section was open; with
    // our own filter there's no Drop tiers table, so its spots land here too.
    tabFocus.value = 'rares'; tab.value = 'weights'; nextTick(() => { tabFocus.value = null }).catch(() => {})
    emit('tab-opened')
    return
  }
  // On our own filter the Prices tab (Review price moves) is there in every
  // mode: what opens it chose it (each notice picks its tab, notices.ts).
  tab.value = t.tab
  // Once: the editor is rebuilt each time it opens, and must not come back here.
  emit('tab-opened')
}, { immediate: true })

// Default selection once the filter loads.
watch(tree, () => {
  if (!selType.value || (!group.value && selType.value !== RULE_TYPE)) {
    const first = allGroups.value.find(g => g.type === 'currency') ?? allGroups.value[0]
    if (first) selectGroup(first.type)
  }
})

function ownEditFor (t: TierNode) {
  const id = t.blocks[0]?.editId
  return props.config.edits.find(e => e.kind === 'item' && e.id === id) as Extract<FilterEdit, { kind: 'item' }> | undefined
}

function patchTier (patch: StylePatch) {
  if (!selType.value || !selTier.value) return
  if (bulkLook.value) {
    bulkOwnRules(tier.value!, { patch })
    return
  }
  if (isOwnGroup.value) {
    const own = tier.value && ownEditFor(tier.value)
    if (own) props.store.edit({ ...own, patch })
    return
  }
  if (band.value) {
    const type = selType.value
    props.store.editsWithUndo(band.value.map(t => ({ kind: 'style' as const, type, tier: t.tier, patch })))
    return
  }
  props.store.edit({ kind: 'style', type: selType.value, tier: selTier.value, patch })
}

// A hidden tier whose items another rule still shows (its Fated twin, say):
// said on the tier, so "hidden" never quietly means "still drops".
const shownElsewhere = computed(() => props.store.doc.value && selType.value && selTier.value && !isOwnGroup.value
  ? alsoShownBy(props.store.doc.value, selType.value, selTier.value)
  : [])

function hideElsewhere () {
  const list = shownElsewhere.value
  if (!list.length) return
  const undo = props.store.editsWithUndo(list.map(o => ({ kind: 'visibility' as const, type: o.type, tier: o.tier, visibility: 'Hide' as const })))
  toast(`Hid ${list.map(o => `${groupName(o.type)} › ${tierName(o.block)}`).join(', ')}`, { anchor: panel.value?.el, undo })
}

function setTierVisibility (v: Visibility) {
  if (!selType.value || !selTier.value) return
  if (bulkLook.value) {
    bulkOwnRules(tier.value!, { visibility: v })
    return
  }
  if (isOwnGroup.value) {
    const own = tier.value && ownEditFor(tier.value)
    if (own) props.store.edit({ ...own, visibility: v, patch: {} })
    return
  }
  if (band.value) {
    const type = selType.value
    props.store.editsWithUndo(band.value.map(t => ({ kind: 'visibility' as const, type, tier: t.tier, visibility: v })))
    return
  }
  props.store.edit({ kind: 'visibility', type: selType.value, tier: selTier.value, visibility: v })
}

// The editor follows the items to their new tier.
const moveBases = useTierMove(props.store, {
  type: () => selType.value,
  from: () => selTier.value,
  anchor: () => panel.value?.el,
  after: (to) => { picked.value = []; selTier.value = to }
})

function pickBase (b: string, e: MouseEvent) {
  picked.value = pickBases(tierItems.value, picked.value, b, e.shiftKey, lastPicked.value)
  lastPicked.value = b
}

// ---- several items at once ----

function ownVisibility (type: string, t: string, base: string): Visibility | undefined {
  const own = props.config.edits.find(e => e.kind === 'item' && e.type === type && e.tier === t && e.base === base)
  return own?.kind === 'item' ? own.visibility : undefined
}

// Changes the picked items' own rules, one undo for all of them.
function bulkOwnRules (t: TierNode, change: { visibility?: Visibility, patch?: StylePatch }) {
  const type = selType.value
  if (!type || !picked.value.length) return undefined
  const block = firstLive(t)
  return props.store.editsWithUndo(picked.value.map(base => ({
    kind: 'item' as const,
    type,
    tier: t.tier,
    base,
    // A look change leaves an item you already hid hidden.
    visibility: change.visibility ?? ownVisibility(type, t.tier, base) ?? block.visibility,
    patch: change.patch ?? {},
    anchor: conditionSignature(block)
  })))
}

function bulkHide () {
  const t = tier.value
  if (!t) return
  const n = picked.value.length
  const undo = bulkOwnRules(t, { visibility: 'Hide' })
  picked.value = []
  if (undo) toast(`Hid ${n} item${n === 1 ? '' : 's'}`, { anchor: panel.value?.el, undo })
}

function bulkTakeOff () {
  const type = selType.value
  const from = selTier.value
  if (!type || !from || !picked.value.length) return
  const bases = picked.value
  const moved = (e: FilterEdit, b: string) => e.kind === 'move' && e.type === type && e.base === b && e.to === from
  const undo = props.store.changeWithUndo(c => {
    let edits = c.edits
    for (const base of bases) {
      edits = edits.some(e => moved(e, base))
        ? edits.filter(e => !moved(e, base))
        : addEdit(edits, { id: nextEditId(), kind: 'move', type, base, from, to: '' })
    }
    c.edits = edits
  })
  picked.value = []
  toast(`Took ${bases.length} item${bases.length === 1 ? '' : 's'} off ${tierLabel(from)}`, { anchor: panel.value?.el, undo })
}

function tierMoveEntries (bases: () => string[]) {
  return sharedTierMoveEntries(props.store.doc.value, selType.value, selTier.value, t => { moveBases(bases(), t) })
}

function bulkMoveMenu (e: MouseEvent) {
  const list = [...picked.value]
  openMenu(e, tierMoveEntries(() => list))
}

// ---- what you changed ----

function changedIn (type: string): number {
  // The Cluster page holds the cluster price rules too.
  const also = type === CLUSTER_GROUP && hasClusterPage.value ? CLUSTER_PRICE_TYPE : null
  return props.config.edits.filter(e => e.type === type || e.type === also).length
}

// ---- stack sizes ----

// What you're typing or dragging: shown at once, saved when you let go.
const stackDrafts = ref<Record<string, number>>({})
watch(selType, () => { stackDrafts.value = {} })
// Undo or a reset moves the number out from under a draft.
watch(() => props.config.edits, () => { stackDrafts.value = {} })

function stackSizeOf (t: TierNode): number | null {
  const size = tierStack(t)
  return size == null ? null : stackDrafts.value[t.tier] ?? size
}
// Your own rules and the safety net hold copies: those change with what made them.
const stacksEditable = computed(() => Boolean(group.value) && !group.value!.type.startsWith('woke->'))
const hasStacks = computed(() => stacksEditable.value && group.value!.tiers.some(t => !t.disabled && tierStack(t) != null))
const ladder = computed(() => stacksEditable.value ? stackLadder(group.value!.tiers, stackSizeOf) : null)
const stuckTiers = computed(() => stacksEditable.value && group.value ? unreachableTiers(group.value.tiers, stackSizeOf).map(stackTierName) : [])

function stackTierName (tier: string): string {
  const t = group.value?.tiers.find(x => x.tier === tier)
  return t ? tierName(firstLive(t)) : tier
}

function stackColour (tier: string): string {
  const t = group.value?.tiers.find(x => x.tier === tier)
  if (!t) return 'var(--w-panel-2)'
  const look = readStyle(ownActions(firstLive(t)))
  // Gold's piles are all on black: their text is what tells them apart.
  const c = look.background && look.background[0] + look.background[1] + look.background[2] > 120 ? look.background : look.text
  return c ? `rgb(${c[0]}, ${c[1]}, ${c[2]})` : 'var(--w-panel-2)'
}

function previewStack (tier: string, size: number) {
  stackDrafts.value = { ...stackDrafts.value, [tier]: size }
}

function dropStackDraft (tier: string) {
  stackDrafts.value = Object.fromEntries(Object.entries(stackDrafts.value).filter(([k]) => k !== tier))
}

function setStack (tier: string, size: number) {
  dropStackDraft(tier)
  const t = group.value?.tiers.find(x => x.tier === tier)
  const type = selType.value
  if (!t || !type || tierStack(t) === size) return
  const mine = props.config.edits.find(e => e.kind === 'stack' && e.type === type && e.tier === tier)
  if (mine && props.store.sourceStack(type, tier) === size) props.store.removeEdit(mine.id)
  else props.store.edit({ kind: 'stack', type, tier, size })
}

function onStackInput (t: TierNode, e: Event) {
  const size = cleanStackSize((e.target as HTMLInputElement).value)
  if (size != null) previewStack(t.tier, size)
}

// Esc leaves the field the way it came. The panel blurs it right after.
function cancelStack (t: TierNode, e: Event) {
  dropStackDraft(t.tier)
  ;(e.target as HTMLInputElement).value = String(tierStack(t) ?? '')
}

function onStackChange (t: TierNode, e: Event) {
  const input = e.target as HTMLInputElement
  const size = cleanStackSize(input.value)
  // Left empty: back to what it was.
  if (size == null) {
    dropStackDraft(t.tier)
    input.value = String(tierStack(t) ?? '')
    return
  }
  input.value = String(size)
  setStack(t.tier, size)
}

function touchesTier (e: FilterEdit, t: string): boolean {
  switch (e.kind) {
    case 'move': return e.from === t || e.to === t
    case 'style': case 'visibility': case 'item': case 'stack': case 'number': return e.tier === t
    default: return false
  }
}

function tierChanged (t: string): boolean {
  return props.config.edits.some(e => e.type === selType.value && touchesTier(e, t))
}

function resetTier (t: string) {
  const type = selType.value
  const undo = props.store.changeWithUndo(c => { c.edits = c.edits.filter(e => !(e.type === type && touchesTier(e, t))) })
  toast(`${tierLabel(t)} is back to NeverSink's`, { anchor: panel.value?.el, undo })
}

// ---- items on a tier ----

function moveEditHere (b: string) {
  return props.config.edits.find(e => e.kind === 'move' && e.type === selType.value && e.base === b && e.to === selTier.value)
}
const movedHere = (b: string) => Boolean(moveEditHere(b))

function takeOff (b: string) {
  const type = selType.value
  const from = selTier.value
  if (!type || !from) return
  const moved = moveEditHere(b)
  const undo = moved ? props.store.removeEdit(moved.id) : props.store.editWithUndo({ kind: 'move', type, base: b, from, to: '' })
  picked.value = picked.value.filter(x => x !== b)
  toast(moved ? `${b} is back where it was` : `Took ${b} off ${tierLabel(from)}`, { anchor: panel.value?.el, undo })
}

function addItem (r: AddResult) {
  const type = selType.value
  const to = selTier.value
  if (!type || !to) return
  const from = r.sameGroup ? r.block?.tier ?? '' : ''
  const undo = props.store.editWithUndo({ kind: 'move', type, base: r.base, from, to })
  const note = r.caughtBy ? `. ${ruleLabel(r.caughtBy.type, r.caughtBy.tier)} comes first, so it still decides how it looks` : ''
  toast(`${r.sameGroup ? 'Moved' : 'Added'} ${r.base} to ${tierLabel(to)}${note}`, { anchor: panel.value?.el, undo })
}

// A whole family from the add box, one undo for all of them.
function addItems (label: string, rs: AddResult[]) {
  const type = selType.value
  const to = selTier.value
  if (!type || !to || !rs.length) return
  const undo = props.store.editsWithUndo(rs.map(r => ({ kind: 'move' as const, type, base: r.base, from: r.sameGroup ? r.block?.tier ?? '' : '', to })))
  const caught = rs.filter(r => r.caughtBy).length
  const note = caught ? `. ${caught} of them sit in an earlier rule, which still decides how they look` : ''
  toast(`Added ${rs.length} ${label} to ${tierLabel(to)}${note}`, { anchor: panel.value?.el, undo })
}

// Every tier drawn in its own look, so you see the result before you pick.
function baseMenu (ev: MouseEvent, b: string) {
  const moved = moveEditHere(b)
  openMenu(ev, [
    ...tierMoveEntries(() => picked.value.includes(b) ? [...picked.value] : [b]),
    { separator: true as const },
    picked.value.includes(b) && picked.value.length > 1
      ? { label: `Take ${picked.value.length} off this tier`, icon: 'fas fa-times', action: bulkTakeOff }
      : { label: moved ? 'Back to where it was' : 'Take it off this tier', icon: 'fas fa-times', action: () => { takeOff(b) } }
  ])
}

const DRAG_TYPE = 'application/x-woke-bases'

function onDragStart (b: string, e: DragEvent) {
  if (!picked.value.includes(b)) picked.value = [b]
  e.dataTransfer?.setData(DRAG_TYPE, JSON.stringify(picked.value))
  e.dataTransfer?.setData('text/plain', picked.value.join(', '))
  if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move'
}

function canDrop (t: TierNode): boolean {
  return t.tier !== selTier.value && targets.value.includes(t.tier)
}

function onDragOver (t: TierNode, e: DragEvent) {
  if (!e.dataTransfer?.types.includes(DRAG_TYPE) || !canDrop(t)) return
  e.preventDefault()
  e.dataTransfer.dropEffect = 'move'
  dragOver.value = t.tier
}

function onDrop (t: TierNode, e: DragEvent) {
  dragOver.value = null
  const raw = e.dataTransfer?.getData(DRAG_TYPE)
  if (!raw || !canDrop(t)) return
  e.preventDefault()
  try { moveBases(JSON.parse(raw) as string[], t.tier) } catch {}
}

// ---- own rules ----

function selectRules () {
  search.value = ''
  selType.value = RULE_TYPE
  selTier.value = null
  editingRuleId.value = editingRuleId.value ?? props.config.rules[0]?.id ?? null
}

function newOwnRule () {
  const rule = newRule(nextEditId(), props.config.rules.length + 1)
  const undo = props.store.changeWithUndo(c => { c.rules = [rule, ...c.rules] })
  tab.value = 'rules'
  selectRules()
  editingRuleId.value = rule.id
  toast('New rule at the top of your filter', { anchor: panel.value?.el, undo })
}

function deleteRule (r: OwnRule) {
  const undo = props.store.changeWithUndo(c => { c.rules = c.rules.filter(x => x.id !== r.id) })
  if (editingRuleId.value === r.id) editingRuleId.value = props.config.rules[0]?.id ?? null
  toast(`Deleted ${r.name}`, { anchor: panel.value?.el, undo })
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

const unsaved = computed(() => props.store.dirty.value && !props.store.error.value)
const groupHiddenByMe = computed(() => props.config.edits.some(e => e.kind === 'group' && e.type === selType.value))
function toggleGroup () {
  if (!selType.value) return
  props.store.edit({ kind: 'group', type: selType.value, hidden: !groupHiddenByMe.value })
}

const panel = ref<InstanceType<typeof WPanel> | null>(null)

// ---- the tutorial (filter-tour.ts) ----
// The tour runs the first time the window shows our own filter; Replay tour
// on the ? page runs it again.
const tourRun = ref(0)
const tourReplay = ref(false)
const helpOpen = ref(false)
// The Legend tab, on the class a Loot page asked for; forgotten on leaving.
const legendKind = ref<string | null>(null)
watch(legendAsk, a => { if (Date.now() - a.at < 15_000) { legendKind.value = a.kind; tab.value = 'legend'; helpOpen.value = false } }, { immediate: true })
watch(tab, t => { if (t !== 'legend') legendKind.value = null })
// Read once a run: the last card retires it, and stays up until closed.
const tourWanted = ref(!isHintDone(FILTER_TOUR))
const tourOn = computed(() => tourWanted.value && overlayOpen.value && ours.value && !!props.store.doc.value && props.config.wmWants === 'show' && !helpOpen.value &&
  (tourReplay.value || !hintsOff()))
watch(() => props.config.wmWants, (w) => {
  if (w === 'show') return
  tourReplay.value = false
  tourWanted.value = !isHintDone(FILTER_TOUR)
})
function endTour () {
  tourReplay.value = false
  tourWanted.value = false
}
const helpLit = computed(() => !helpOpen.value && !hintsOff() && !isHintDone(FILTER_HELP))
const headHeight = ref(32)
function toggleHelp () {
  if (helpOpen.value) { helpOpen.value = false; return }
  headHeight.value = panel.value?.el?.querySelector<HTMLElement>('[data-widget-drag]')?.offsetHeight ?? 32
  helpOpen.value = true
  retireHint(FILTER_HELP)
}
function replayTour () {
  helpOpen.value = false
  tab.value = 'currency'
  tourReplay.value = true
  tourWanted.value = true
  tourRun.value++
}
// Show me: to the tab, then the part scrolled to and flashed (What's new's
// flash). Alt+F's opens the Alt+F card on a sample Chaos Orb.
function showMe (t: HelpTile) {
  helpOpen.value = false
  if ('sample' in t.show) { emit('paste-item', SAMPLE_ITEM); return }
  const at = t.show
  tab.value = at.tab
  if (at.open) allOpen.value = true
  import('../tab-bar/goto-flash').then(m => { m.flashAt(`#widget-${props.config.wmId} ${at.at}`, `loot filter help: ${t.id}`) }).catch(() => {})
}

// No "are you sure": drop now, offer Undo (P9).
function removeEdit (e: FilterEdit) {
  const undo = props.store.removeEdit(e.id)
  toast(`Dropped: ${describeEdit(e)}`, { anchor: panel.value?.el, undo })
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

function restoreSave (ts: number) {
  const undo = props.store.restore(ts)
  toast('Changes are back the way they were at that save', { anchor: panel.value?.el, undo })
}

function iconFor (kind: FilterEdit['kind']): string {
  switch (kind) {
    case 'move': return 'fas fa-exchange-alt'
    case 'style': return 'fas fa-palette'
    case 'visibility': return 'fas fa-eye'
    case 'group': return 'fas fa-eye-slash'
    case 'item': return 'fas fa-star'
    case 'stack': return 'fas fa-layer-group'
    case 'number': return 'fas fa-sort-numeric-up'
  }
}

async function pickSource (key: string) {
  if (!key || key === sourceKey.value) return
  if (key === 'own') {
    props.config.ownBase = true
    tab.value = 'currency'
    return
  }
  props.config.ownBase = false
  const online = key.startsWith('online:')
  const name = online ? key.slice('online:'.length) : key
  props.config.sourceName = name
  props.config.sourceOnline = online
  props.config.sourceTitle = online ? (props.store.files.value.find(f => f.online && f.name === name)?.title ?? name) : ''
  await props.store.load()
}

async function refresh () {
  await props.store.listFiles()
  await props.store.load()
}

function openFolder () {
  hostRequest('filter-folder', { dir: props.config.folder }).catch(() => {})
}

// The no-app copy (noapp.ts): the footer says what it wrote, with Use it now,
// for a little while.
// The "i" beside No-app copy (Guy 2026-12-01: "what does it actually mean").
const NO_APP_HELP = `A frozen copy of your filter for when woke isn't running. Woke never rewrites it, and your woke filter stays as it is.
- Keeps your changes, build rules and the safety net at today's prices.
- Pick its Strictness as you save it: yours, or looser for weeks off as prices drift. League start's looser rules aren't in it.
- Leaves out price moves that hid or lowered an item: those go stale first.
- Pick it in the game's item filter list. Back in woke, the loot filter icon offers Switch back.`
const noAppDone = shallowRef<{ name: string, level: number | null, created: boolean, leagueStart: boolean } | null>(null)
let noAppTimer: ReturnType<typeof setTimeout> | undefined
// Our own filter: pick the copy's Strictness first (Guy's pick C).
function pickNoApp (e: MouseEvent) {
  if (!props.config.ownBase) { exportNoApp().catch(() => {}); return }
  const from = props.config.neversink.level
  openMenu(e, copyChoices(from).map(c => ({ label: choiceLabel(c, LEVEL_NAMES[c.level]), icon: 'fas fa-file-export', action: () => { exportNoApp(c.level).catch(() => {}) } })))
}
async function exportNoApp (level?: number) {
  const got = await props.store.exportNoApp(level)
  if (!got) return
  noAppDone.value = got
  // The game lists a new filter file only after a refresh: Use it now would fail.
  if (got.created) toast('Saved as a new filter file. To use it in game, press the refresh button by the item filter list in Options › Game, then pick it there.', { ms: 12000 })
  clearTimeout(noAppTimer)
  noAppTimer = setTimeout(() => { noAppDone.value = null }, 20000)
}
function useNoApp () {
  const name = noAppDone.value?.name
  noAppDone.value = null
  if (name) props.store.useFilter(name)
}
onUnmounted(() => { clearTimeout(noAppTimer) })
</script>

<style module>
.helpBtn {
  width: 20px;
  height: 20px;
  display: grid;
  place-items: center;
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
  color: var(--w-dim);
  font-weight: 600;
  font-size: var(--w-fs-xs);
  line-height: 1;
}
.helpBtn:hover, .helpBtn[aria-pressed='true'] { color: var(--w-fg); border-color: var(--w-accent); }
.helpLit { color: var(--w-accent); border-color: var(--w-accent); box-shadow: 0 0 0 2px var(--w-accent-soft); }
.rulesPage {
  display: flex;
  flex-direction: column;
  flex: 1 1 min(36rem, calc(70vh / var(--w-ui-scale, 1)));
  min-height: 0;
}
.dirtyFrame {
  outline: 2px solid var(--w-accent);
  outline-offset: -1px;
  box-shadow: 0 0 18px color-mix(in srgb, var(--w-accent) 45%, transparent), 0 10px 30px rgb(0 0 0 / 0.5);
}
.unsavedRow {
  /* Wider than the footer's padding box: no w-full, it grows into the margins. */
  flex: 1 1 auto;
  min-width: 0;
  margin: -5px calc(-1 * var(--w-pad));
  padding: 5px var(--w-pad);
  background: color-mix(in srgb, var(--w-accent) 12%, transparent);
}
.unsavedStamp {
  font-family: var(--w-caps-face);
  font-weight: 600;
  letter-spacing: 0.08em;
  text-transform: uppercase;
  color: var(--w-accent);
  white-space: nowrap;
}
.unsavedDot { flex: none; width: 8px; height: 8px; border-radius: 50%; background: var(--w-accent); }
@media (prefers-reduced-motion: no-preference) {
  .unsavedDot { animation: unsavedPulse 2.4s ease-in-out infinite; }
}
@keyframes unsavedPulse { 50% { opacity: 0.35; } }
.chg { position: relative; text-decoration: underline dotted; cursor: help; color: var(--w-fg); }
.chgList { display: flex; position: fixed; z-index: 1000; width: 20rem; font-size: var(--w-fs-sm); padding: 6px 8px; flex-direction: column; gap: 1px; background: var(--w-panel); border: 1px solid var(--w-accent, #c8a565); border-radius: var(--w-r-sm); box-shadow: 0 6px 18px rgba(0, 0, 0, .5); white-space: normal; cursor: default; }
.chgLine { text-align: left; background: none; border: 0; padding: 2px 4px; color: var(--w-fg); border-radius: 3px; cursor: pointer; font: inherit; }
.chgLine:hover { background: var(--w-panel-2); }
.lastStep { display: inline-block; max-width: 14rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; vertical-align: bottom; opacity: 0.75; text-transform: none; letter-spacing: 0; margin-left: 4px; }
.discard { color: var(--w-down, #e8957f); }
.keys { font-family: var(--w-mono); font-size: 0.85em; opacity: 0.75; margin-left: 6px; }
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
.changed { color: var(--w-warn); white-space: nowrap; }
.off {
  opacity: 0.5;
  text-decoration: line-through;
}
.changes {
  max-height: min(36rem, calc(70vh / var(--w-ui-scale, 1)));
  /* Fills the window once it's resized (WPanel's data-w-sized). */
  flex: 1 1 auto;
  min-height: 0;
  padding: 6px 0;
}
:global([data-w-sized]) .changes { max-height: none; }
.buildBody {
  padding-top: 4px;
}
.changeRow {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 6px var(--w-pad);
  border-bottom: 1px solid var(--w-line-soft);
}
.problems {
  padding: 6px var(--w-pad);
  display: flex;
  flex-direction: column;
  gap: 4px;
  border-bottom: 1px solid var(--w-line-soft);
}
.historyLabel {
  padding: 12px var(--w-pad) 4px;
}
.failed {
  background: rgba(224, 103, 90, 0.08);
}
.select {
  background: var(--w-panel-2);
  color: var(--w-fg);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  padding: 2px 4px;
}
.legendTab { flex: 1; min-height: 0; overflow: auto; padding: 8px var(--w-pad); }
</style>
