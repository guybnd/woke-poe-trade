<template>
  <WPanel title="Craft" icon="essence" :hotkey="config.hotkey" :width="WIDTH" :height="item ? '92vh' : undefined" max-height="92vh" data-craft :data-tip-gear="item?.itemClass || undefined">
    <template #actions>
      <button class="w-icon-btn" :class="{ on: config.pinned }" :title="config.pinned ? 'Pinned: stays open. Click to unpin' : 'Pin: stay open when you go back to the game'" data-craft-pin @click="config.pinned = !config.pinned">
        <i class="fas fa-thumbtack" />
      </button>
      <button class="w-icon-btn" title="Close" @click="drop(); emit('close')"><i class="fas fa-times" /></button>
    </template>

    <!-- No item: craft from scratch, with a line on why when a hovered one couldn't be read -->
    <CraftScratch v-if="!item && !loadError && bases.length" :game="game" :bases="bases" :last-base="config.lastBase" :last-level="config.lastLevel" :hotkey="config.hotkey" :why="notCraftable" @start="startFrom" />
    <WEmpty v-else-if="!item" :art="{ mechanic: 'essence' }">
      <template v-if="loadError">Couldn't load the mod list. Press <WKbd :keys="config.hotkey" /> again to retry.</template>
      <template v-else-if="notCraftable">{{ notCraftable }}</template>
      <template v-else>Hover an item in game and press <WKbd :keys="config.hotkey" /> to see what each currency can do to it.</template>
    </WEmpty>

    <div v-if="item" :class="$style.page" @contextmenu.prevent="letGo">
      <!-- The item's own controls: type, base, item level, rarity, back to white -->
      <CraftSetup v-if="bases.length" :game="game" :item="item" :bases="bases" :has-quality="hasQuality" :can-reset="!!cleanItem" :opens="opensAt" @uncorrupt="uncorrupt" @base="setBase" @level="setLevel" @rarity="setRarity" @white="toWhite" @quality="setQuality" />
      <div :class="$style.layout" :style="config.leftW ? { '--left-w': `max(${LEFT_MIN}px, min(${config.leftW}px, 100% - ${MAIN_MIN}px - 6rem))` } : undefined">
        <CraftRail
          :orbs="rail" :essences="essenceList.length ? { icon: essenceIcon, on: !!essence, open: essencesOpen } : null"
          @pick="pickUp" @wheel="gradeWheel" @essences="flip('ess')" />

        <!-- The item as the game shows it, and the held currency's box under it -->
        <div ref="leftEl" :class="$style.left" data-craft-left>
          <!-- Undo, redo, and every step so far: atop the left column, so the right side starts at the top. -->
          <div :class="$style.bar">
            <!-- History: arrows, then the steps themselves. The flag is your item;
                 steps ahead of you dim until you press anew. -->
            <span :class="$style.arrows">
              <button class="w-icon-btn" :disabled="pos === 0" title="Undo (Ctrl+Z or the mouse's Back button)" aria-label="Undo" data-craft-undo @click="go(pos - 1)"><i class="fas fa-undo" /></button>
              <button class="w-icon-btn" :disabled="pos >= steps.length - 1" title="Redo (Ctrl+Y, Ctrl+Shift+Z or the mouse's Forward button)" aria-label="Redo" data-craft-redo @click="go(pos + 1)"><i class="fas fa-redo" /></button>
            </span>
            <div :class="$style.steps" data-craft-steps>
              <template v-for="(s, i) in steps" :key="i">
                <span v-if="i" :class="[$style.link, i > pos && css.stepAfter]" />
                <button
                  v-item-tip="s.used ? { name: s.used } : undefined"
                  :class="[$style.step, { [$style.stepOn]: i === pos, [css.stepAfter]: i > pos, [$style.flagStep]: !i }]"
                  :title="s.used ? undefined : i ? `${s.note}\nClick to go back to this step` : `${s.note}\nClick to go back to your item (Ctrl+Z steps back one)`"
                  :aria-label="i ? undefined : 'Back to your item'"
                  data-craft-step
                  :data-craft-reset="i ? undefined : ''"
                  @click="go(i)">
                  <WIcon v-if="s.used" :item="s.used" size="sm" fallback="fas fa-circle" title="" /><i v-else :class="i ? 'fas fa-pen' : 'fas fa-flag'" />
                  <span v-if="!s.used && i">{{ s.label }}</span>
                </button>
              </template>
            </div>
          </div>
          <div
            :class="[$style.drop, held && $style.armed]"
            data-craft-drop
            @click="held && !rollDragBusy() && slam()">
            <CraftItemCard
              :item="item" :prev="prevItem" :fresh="fresh" :tick="tick"
              :stats="numbersNow.weapon" :prev-stats="numbersBefore.weapon" :implicits="implicits"
              :rune-text="runeText" :transform="transform"
              :previews="previews" :preview-dps="previewDps"
              :free="free" :burst="burst"
              :defence="numbersNow.defence" :prev-defence="numbersBefore.defence"
              :base-stats="numbersBare.weapon" :base-defence="numbersBare.defence"
              :glow="glow"
              :rollable="!held && !item.corrupted"
              @pick="m => held ? slam(m ?? undefined) : m && focusMod(m)"
              @menu="openMenu"
              @roll="setRoll" />
          </div>
          <!-- The held currency: always this box, so nothing under it moves (layout A). -->
          <CraftPicked
            :action="action" :outcome="outcome" :item="item" :slots="slots" :grades="rail.find(o => o.on)?.grades ?? []"
            :omens="omenChoices" :on="config.omens" :chaos="action ? price(action.name) : null" :can-use="canUse" :tall="game === 'poe2'"
            :bloodforged="bloodRows.filter(b => b.vials.includes(heldVial!)).length"
            @grade="pickUp" @omen="toggleOmen" @use="use()" @hover-use="on => useHover = on" />
          <!-- The Well of Souls: an unrevealed desecrated mod on the item -->
          <div v-if="veiled && !item.corrupted" :class="$style.well" data-craft-well>
            <div :class="$style.wellTop">
              <b :class="$style.wellName">Well of Souls</b>
              <span class="w-dim grow" :class="css.small">{{ well ? 'Keep one' : '' }} <i :class="css.help" :title="wellText">?</i></span>
              <button v-if="!well" class="w-btn w-btn--primary" :disabled="!wellPool.length" data-craft-reveal @click="drawWell()">Reveal: show three</button>
              <button v-else-if="well.rolls === 1" v-item-tip="{ name: 'Omen of Abyssal Echoes' }" class="w-btn" data-craft-echo @click="drawWell()">Reroll the three (Abyssal Echoes)</button>
              <button v-else class="w-btn" title="Just for fun: the game allows one reroll" data-craft-reroll @click="drawWell()">Reroll again <span class="w-dim">({{ well.rolls - 1 }})</span></button>
            </div>
            <div v-if="well" :class="$style.wellOpts">
              <button v-for="m in well.opts" :key="m.name + m.text" :class="$style.wellOpt" data-craft-reveal-opt @click="pickReveal(m)">
                <span :class="[css.chip, css.badge]" :style="{ '--tone': lordColour(m) }">{{ lordName(m) }}</span>
                <span :class="$style.wellText"><span v-for="(l, j) in m.text.split('\n')" :key="j" class="block"><CraftText :text="l" /></span></span>
                <span :class="$style.keep">Keep</span>
              </button>
            </div>
          </div>
          <!-- The Reforging Bench: the item's Forgemarks, all revealed at once -->
          <div v-if="marks.length && !item.corrupted" :class="$style.bench" data-craft-bench>
            <div :class="$style.wellTop">
              <b :class="$style.benchName">Reforging Bench</b>
              <span class="w-dim grow" :class="css.small">{{ marks.length }} mark{{ marks.length === 1 ? '' : 's' }}: {{ marks.map(markLabel).join(', ') }}</span><WInfo :text="benchText" />
              <button class="w-btn w-btn--primary" data-craft-reforge @click="reforgeNow">Reforge</button>
            </div>
          </div>
          <CraftLog :steps="steps" :pos="pos" :price="price" @go="go" />
          <!-- Above the essences: short, and the essence grid is long on amulets. -->
          <CraftAnoint
            v-if="ANOINT_CLASS.test(item.itemClass)"
            :game="game" :recipes="anointList" :current-name="item.anoints?.[0] ?? null"
            :refusal="anointRefusal(item)" :price="price" :open="!isShut('anoint')"
            @apply="applyAnoint" @fold="flip('anoint')" />
          <CraftEssenceGrid
            v-if="pool && essenceList.length && !item.corrupted && item.rarity !== 'unique'"
            :essences="essenceShown" :all="essenceList" :takes="takesEssence"
            :held="essence?.essence ?? null" :open="essencesOpen || !!modQuery.trim()" :lit="!!essence" :icon="essenceIcon"
            @pick="pickEssence" @fold="flip('ess')" />
          <CraftEmotions
            v-if="emotionList.length && !item.corrupted && item.rarity !== 'unique'"
            :rows="emotionList" :takes="takesEmotion"
            :held="essence?.emotion ? essence.essence : null" :held-side="essence?.emotion ? essence.gen : null" :open="!isShut('emo')" :lit="!!essence?.emotion"
            @pick="pickEmotion" @fold="flip('emo')" />
        </div>

        <!-- Drag to give the left side or the lists more room; double-click goes back to the default. -->
        <div :class="[$style.split, dragging && $style.dragging]" role="separator" aria-orientation="vertical" title="Drag to resize. Double-click to reset." data-craft-split @pointerdown="splitDown" @dblclick="config.leftW = null" />

        <!-- Every mod there is -->
        <div :class="$style.main">

          <div v-if="!stacked || dataSource" :class="$style.tabRow">
            <WTabs v-if="!stacked" :model-value="view" :options="tabs" data-craft-tabs @update:model-value="t => tab = t as Tab" />
              <!-- Search and its filters in one box; each side's heading shows its slots. -->
              <div v-if="!stacked" :class="$style.searchBox" :title="slotText" data-tab-still data-craft-slots :data-craft-slots-text="slotText">
                <i class="fas fa-search" :class="$style.searchIcon" />
                <input v-model="modQuery" :class="$style.searchInput" placeholder="Search mods or essences…" data-craft-mod-search>
                <button v-for="f in FILTERS" :key="f.value" class="w-chip" :class="[$style.inChip, { on: filter === f.value }]" :data-craft-filter="f.value" @click="filterTo(f.value)">{{ f.label }}</button>
              </div>
              <!-- Where the mod data comes from, on hover only -->
              <i v-if="dataSource" :class="[css.help, $style.dataInfo]" :title="`Data: ${dataSource}`" data-tab-still data-craft-data-source>i</i>
          </div>

          <!-- The base's lines and its corruption, one steady strip. -->
          <div :class="[css.side, $style.implicits, isLit('imp') && $style.lit]" data-craft-implicits :data-craft-implicits-none="implicitOn.length ? undefined : ''">
            <span :class="$style.implicitsHead">Implicits</span>
            <span v-if="implicitOn.length" :class="$style.implicitLines" data-craft-implicit-on><span v-for="(l, j) in implicitOn" :key="j"><CraftText :text="l" /></span></span>
            <span v-else class="w-faint">none</span>
          </div>

          <!-- Two boxes that never move (layout A): Prefixes and Suffixes, or what the held currency does. -->
          <div v-if="!stacked" :class="$style.sides" data-craft-boxes>
            <CraftHeldBoxes
              v-if="view !== 'mods'" :corrupting="view === 'held' ? corrupting : null" :lit="hoverOutcome" :matches="matches"
              :stats="divineStats" :rolls="rolls" @hover="id => hoverOutcome = id" />
            <template v-else>
              <div v-for="side in SIDES" :key="side" data-craft-box :class="[css.side, css.box, isShut(`side|${side}`) && css.shut, slots[side].full && css.sideFull]" :data-craft-side="side">
                <div :class="css.sideHead" data-craft-fold @click="flip(`side|${side}`)"><span><span :class="css.fold"><WFoldCaret :open="!isShut(`side|${side}`)" /></span>{{ side === 'prefix' ? 'Prefixes' : 'Suffixes' }}</span><span v-if="listOf(side).length" :class="$style.listNote" class="w-dim" data-craft-list-note><span v-if="!pool?.weighted && !hasChances(outcome)" :class="[css.chip, css.badge]" style="--tone: var(--w-text-dim)" title="No spawn weights are known for this kind of item, so Craft can't say how likely each mod is. Every mod that fits can still roll." data-craft-odds-unknown>odds unknown</span><template v-else>{{ hasChances(outcome) ? `chance per ${shortName(action!)}` : 'share of the pool' }} <i v-if="!hasChances(outcome)" :class="css.help" title="Each mod's spawn weight against every mod this item can roll. Open a row for its tiers; click a tier to add it while the item has room." @click.stop>?</i></template></span><span v-if="sideChance[side]" :class="css.chance" :data-craft-side-chance="side">{{ pct(sideChance[side]!) }}</span><span :class="[css.pips, slots[side].full && css.pipsFull]" :title="`${side === 'prefix' ? 'Prefixes' : 'Suffixes'} ${slots[side].text}`" :data-craft-side-use="slots[side].text"><i v-if="slots[side].full" class="fas fa-lock" :class="$style.sideLock" /><b v-for="n in slots[side].limit" :key="n" :class="n > slots[side].used && css.pipEmpty" /></span></div>
                <!-- One list per side: the item's mods green in place, a lock where a mod can't roll now, essence-only mods in purple -->
                <section v-if="listOf(side).length" :class="[css.group, isShut(`m|${side}`) && css.shut, isLit(`m|${side}`) && $style.lit]" :style="{ '--row-cols': layoutCols(layouts[side]) }" data-craft-list :data-craft-group="side" :data-craft-cols="layoutCols(layouts[side])">
                  <div
                    v-for="r in listOf(side)" :key="r.key"
                    v-memo="[r, faded(rowKey(r)), flash === r.key, !!open[r.key], free[side], clashOn.includes(r.key), lockOf(r), layoutCols(layouts[side])]"
                    :class="[css.rowWrap, faded(rowKey(r)) && css.fade, flash === r.key && $style.flash, clashOn.includes(r.key) && css.clash]"
                    :data-craft-faded="faded(rowKey(r)) ? '' : undefined"
                    :data-craft-clash="clashOn.includes(r.key) ? '' : undefined"
                    :data-craft-key="r.key">
                    <div
                      :class="[css.row, { [$style.onRow]: r.state === 'on', [css.lockRow]: !!lockOf(r), [css.pickRow]: r.state === 'special' || addable(r) }]"
                      :data-craft-row="r.state"
                      :title="r.state === 'special' ? `Click to pick the ${r.badge === 'Alloy' ? 'alloy' : 'essence'} that adds it` : addable(r) && r.tiers.length === 1 ? 'Click to add it to the item' : undefined"
                      @mouseenter="hover = r.state === 'can' ? r : null"
                      @mouseleave="hover = null"
                      @click="rowClick(r)">
                      <span v-if="layouts[side].caret"><WFoldCaret v-if="r.tiers.length > 1" :open="!!open[r.key]" /></span>
                      <template v-if="layouts[side].tier">
                      <span
                        v-if="r.state === 'special' && essenceOf(r)"
                        v-item-tip="{ name: essenceOf(r)! }"
                        :class="[css.badge, css.chip, $style.essTag]"
                        style="--tone: #c98bff"
                        :data-craft-row-essence="r.badge === 'Alloy' ? 'Alloy' : 'Essence'"
                        :aria-label="r.badge === 'Alloy' ? 'Alloy' : 'Essence'"><WIcon :item="essenceOf(r)!" size="sm" fallback="fas fa-flask" title="" /></span>
                      <!-- The item's own mods keep their green tier box; the rest show their tiers as quiet text, T kept. -->
                      <span v-else-if="r.state === 'on'" :class="[css.badge, css.chip]" style="--tone: var(--w-up)">{{ tierLabel(r) }}</span>
                      <span v-else :class="[css.badge, $style.tierText]" data-craft-tier-text>{{ tierLabel(r) }}</span>
                      </template>
                      <span :class="css.rowText">
                        <span v-for="(t, j) in r.text.split('\n')" :key="j" class="block"><CraftModLine :text="t" /><span
                          v-if="j === r.text.split('\n').length - 1 && (clashes[r.key]?.length ?? 0) > 0"
                          :class="$style.grpTab"
                          :title="`Excludes ${clashes[r.key].length} other mod${clashes[r.key].length > 1 ? 's' : ''} (one mod group): hover to see them`"
                          data-craft-group-tab
                          @mouseenter="clashOn = clashes[r.key]"
                          @mouseleave="clashOn = []"
                          @click.stop><i class="fas fa-link" />{{ clashes[r.key].length }}</span></span>
                      </span>
                      <span
                        v-if="r.state === 'on'"
                        class="w-num"
                        :class="[$style.onNote, removable(r) && css.canRemove]"
                        :title="removable(r) ? 'Click to remove it from the item' : undefined"
                        data-craft-on-note
                        :data-craft-remove="removable(r) ? '' : undefined"
                        @click="removable(r) && removeRowMod(r, $event)"><span :class="css.onWord">on item</span><span v-if="removable(r)" :class="css.rmWord"><i class="fas fa-xmark" /> remove</span></span>
                      <!-- Why it can't roll: a full side fades its rows and keeps their odds; a mod group on the item is a
                           link, a too-low item level its level, a too-high grade the grade. -->
                      <span v-else-if="lockOf(r) && markOf(r) !== 'full'" :class="$style.lock" :title="lockOf(r)!" data-craft-lock :data-craft-lock-kind="markOf(r)">
                        <i v-if="markOf(r) === 'group'" class="fas fa-link" />
                        <template v-else-if="markOf(r) === 'level'">ilvl {{ r.needLevel }}</template>
                        <span v-else-if="markOf(r) === 'grade' && heldGrade" :class="$style.gradeWord">{{ heldGrade }}</span>
                        <i v-else class="fas fa-lock" />
                      </span>
                      <span
                        v-else-if="markOf(r) === 'full'"
                        class="w-num" :class="[css.chance, $style.share, $style.faded]"
                        :title="`${lockOf(r)}${r.open ? `\nOnce one is removed: ${pct(r.open)} of the pool` : ''}`"
                        data-craft-full-odds><span v-if="r.open" :class="$style.shareBar" :style="{ width: barWidth(r.open, shares[side], 4) }" /><span>{{ r.open ? pct(r.open) : r.unknown && layouts[side].odds ? '–' : '' }}</span></span>
                      <span v-else class="w-num" :class="[css.chance, $style.share]" :title="r.unknown ? 'Odds unknown: no weights for this kind of item' : undefined" :data-craft-unknown="r.unknown ? '' : undefined"><span v-if="r.chance" :class="$style.shareBar" :style="{ width: barWidth(r.chance, shares[side], 4) }" /><span>{{ r.chance ? pct(r.chance) : r.unknown && layouts[side].odds ? '–' : '' }}</span></span>
                    </div>
                    <CraftTiers v-if="open[r.key]" :row="r" :addable="t => tierAddable(r, t)" :removable="removable(r)" @add="addMod" @remove="e => removeRowMod(r, e)" />
                  </div>
                </section>

                <template v-if="filter === 'all'">
                  <!-- PoE 2: the desecrated mods a bone can add -->
                  <section v-if="bones[side].length && inFocus(`b|${side}`)" :class="[css.group, $style.noCaret, boneHeld && $style.first, isShut(`b|${side}`) && css.shut, isLit(`b|${side}`) && $style.lit, faded(`b|${side}`) && css.fade]" :data-craft-bones="side">
                    <CraftGroupHead :fold="`b|${side}`" tone="var(--w-mod-desecrated)" title="Desecrated" :count="bones[side].length"><span :class="css.headNote">chance to be shown <i :class="css.help" title="The Well shows three of these, and the item's own mods (Normal) unless an omen names a lord. Keep one. Odds unpublished: each as likely." @click.stop>?</i></span></CraftGroupHead>
                    <div
                      v-for="r in bones[side]" :key="r.key"
                      :class="[css.row, { [css.dimRow]: r.state === 'blocked', [css.pickRow]: addable(r) }]"
                      :title="addable(r) ? 'Click to add it to the item' : undefined"
                      data-craft-bone
                      @click="addable(r) && addMod(r.mod!, { desecrated: true })">
                      <span :class="[css.badge, css.chip]" :style="{ '--tone': r.badge === 'Normal' ? NORMAL_TONE : lordColourOf(r.lord) }">{{ r.badge }}</span>
                      <span :class="css.rowText"><span v-for="(t, j) in r.text.split('\n')" :key="j" class="block"><CraftModLine :text="t" /></span><span v-if="r.why" class="block w-dim" :class="css.small">{{ r.why }}</span></span>
                      <span class="w-num" :class="[css.chance, r.chance && $style.pill]">{{ r.chance ? pct(r.chance) : '' }}</span>
                    </div>
                  </section>

                  <!-- PoE 2: the mods a rune unlocks (Soul, Decay ...), with the rune that does it -->
                  <section v-for="ps in pools[side].filter(x => inFocus(`p|${side}|${x.pool}`))" :key="ps.pool" :class="[css.group, !ps.rows.some(r => r.tiers.length > 1) && $style.noCaret, isShut(`p|${side}|${ps.pool}`) && css.shut, isLit(`p|${side}|${ps.pool}`) && $style.lit, faded(`p|${side}|${ps.pool}`) && css.fade]" :data-craft-pool="ps.pool">
                    <CraftGroupHead :fold="`p|${side}|${ps.pool}`" tone="#8fd8ff" :title="ps.pool" :count="ps.rows.length"><span :class="css.headNote">{{ poolNote(ps.pool) }} <i :class="css.help" :title="poolHelp(ps.pool)" @click.stop>?</i></span></CraftGroupHead>
                    <div v-for="r in ps.rows" :key="r.key" :class="[css.rowWrap, flash === r.key && $style.flash]" :data-craft-key="r.key">
                      <div
                        :class="[css.row, { [css.dimRow]: r.state === 'blocked', [css.pickRow]: addable(r) || r.tiers.length > 1 }]"
                        :title="addable(r) && r.tiers.length === 1 ? 'Click to add it to the item' : undefined"
                        data-craft-pool-row
                        @mouseenter="hover = r.state === 'can' ? r : null"
                        @mouseleave="hover = null"
                        @click="rowClick(r)">
                        <span v-if="ps.rows.some(x => x.tiers.length > 1)"><WFoldCaret v-if="r.tiers.length > 1" :open="!!open[r.key]" /></span>
                        <span :class="[css.badge, css.chip]" style="--tone: #8fd8ff">{{ r.badge }}</span>
                        <span :class="css.rowText">
                          <span v-for="(t, j) in r.text.split('\n')" :key="j" class="block"><CraftModLine :text="t" /></span>
                          <span v-if="r.why" class="block w-dim" :class="css.small">{{ r.why }}</span>
                          <span v-if="poolRune(ps.pool)" v-item-tip="{ name: poolRune(ps.pool)! }" :class="[css.chip, css.badge, $style.runeChip]" style="--tone: #8fd8ff" data-craft-pool-rune><WIcon :item="poolRune(ps.pool)!" size="sm" fallback="fas fa-gem" title="" /> Needs {{ poolRune(ps.pool) }}</span>
                        </span>
                        <span class="w-num" :class="[css.chance, r.chance && $style.pill]">{{ r.chance ? pct(r.chance) : '' }}</span>
                      </div>
                      <CraftTiers v-if="open[r.key]" :row="r" :addable="t => tierAddable(r, t)" :removable="removable(r)" rune-pool @add="addMod" @remove="e => removeRowMod(r, e)" />
                    </div>
                  </section>

                  <!-- PoE 2: the Bloodforged suffixes a Bloodmark becomes -->
                  <section v-if="side === 'suffix' && bloodRows.length && inFocus('x|suffix|blood')" :class="[css.group, $style.noCaret, isShut('x|suffix|blood') && css.shut, isLit('x|suffix|blood') && $style.lit, faded('x|suffix|blood') && css.fade]" data-craft-blood-list>
                    <CraftGroupHead fold="x|suffix|blood" tone="#d0605a" title="Bloodforged" :count="bloodRows.length"><span :class="css.headNote">{{ heldVial ? `from ${heldVial}, each as likely` : 'from a Bloodmark at the Reforging Bench' }}</span></CraftGroupHead>
                    <div
                      v-for="b in bloodRows" :key="b.text"
                      :class="[css.row, { [css.dimRow]: heldVial && !b.vials.includes(heldVial), [css.pickRow]: roomFor('suffix') }]"
                      :title="roomFor('suffix') ? 'Click to add it to the item (fractured, as the bench makes it)' : undefined"
                      data-craft-blood
                      @click="roomFor('suffix') && addBlood(b.text)">
                      <span :class="$style.vials"><span v-for="v in b.vials" :key="v" v-item-tip="{ name: v }" :class="$style.vial" :data-craft-vial="v"><WIcon :item="v" size="sm" fallback="fas fa-tint" title="" /></span></span>
                      <span :class="css.rowText"><span v-for="(t, j) in b.text.split('\n')" :key="j" class="block"><CraftText :text="t" /></span></span>
                      <span class="w-num" :class="[css.chance, heldVial && b.vials.includes(heldVial) && $style.pill]">{{ heldVial && b.vials.includes(heldVial) ? pct(1 / bloodRows.filter(x => x.vials.includes(heldVial!)).length) : '' }}</span>
                    </div>
                  </section>
                </template>
                <div v-if="sideEmpty(side)" class="w-dim" :class="css.small" data-craft-side-none>{{ narrow && filter === 'all' && !words.length ? `${shortName(action!)} adds no ${side === 'prefix' ? 'prefixes' : 'suffixes'} here.` : 'Nothing here with this filter.' }}</div>
              </div>
            </template>
          </div>
          <CraftRolls v-if="stacked" :stats="divineStats" :rolls="rolls" />
          <CraftSockets v-if="game === 'poe2' && (item.sockets || (runes.length && canSocket(item.itemClass)))" :class="!stacked && [css.box, $style.sockets]" :fold="stacked ? 'sock' : 'sockbox'" :item="item" :max="Math.max(MAX_SOCKETS, steps[0].item.sockets)" :runes="runes" @hover="r => hoverRune = r" @socket="putRune" @sockets="by => push(socketStep(item!, by))" @unsocket="takeRune" @empty="push(emptySocketsStep(item!))" />
          <!-- A unique in one view: Implicits, Rolls, Socketed, then what corrupting it can do; a corrupting orb in
               hand lights its own part. -->
          <div v-if="stacked && corruptBlocks.length" :class="[css.side, isShut('vaal') && css.shut]" data-craft-unique-vaal>
            <div :class="css.sideHead" data-craft-fold @click="flip('vaal')"><span><span :class="css.fold"><WFoldCaret :open="!isShut('vaal')" /></span>Corruption</span><span :class="css.use">{{ item.corrupted ? 'Corrupted' : '' }}</span></div>
            <div v-if="!corruptBlocks.some(b => b.outcomes.length)" class="w-dim" :class="css.small" data-craft-vaal-none>{{ corruptBlocks[0].note }}</div>
            <section v-for="b in corruptBlocks.filter(x => x.outcomes.length)" :key="b.id" :class="[css.group, isShut(`vc|${b.id}`) && css.shut, action?.name === b.currency && $style.lit]" :data-craft-vaal-block="b.id">
              <CraftGroupHead :fold="`vc|${b.id}`" tone="var(--w-mod-corrupted)" :count="b.outcomes.length">
                <template #title><span v-item-tip="{ name: b.currency }" :class="$style.vaalHead"><WIcon :item="b.currency" size="sm" fallback="fas fa-circle" title="" /><b>{{ b.currency }}</b></span></template>
                <span :class="css.headNote">{{ b.note }}</span>
              </CraftGroupHead>
              <CraftOutcomes :outcomes="b.outcomes" :badge="b.badge" :lit="hoverOutcome" :is-open="id => vaalOpen(b, id)" @toggle="id => open = { ...open, [`vu|${b.id}|${id}`]: !vaalOpen(b, id) }" @hover="id => hoverOutcome = id" />
            </section>
          </div>
          <CraftHeld v-if="held && action" :name="action.name" />
          <Teleport to="body">
            <div v-if="fx" :key="fx.key" :class="$style.slam" :style="{ left: `${fx.x}px`, top: `${fx.y}px` }">
              <WIcon :item="fx.name" size="lg" fallback="fas fa-coins" title="" />
            </div>
            <div v-if="menu" :class="$style.menu" :style="{ left: `${menu.x}px`, top: `${menu.y}px` }" data-craft-menu @click.stop @contextmenu.prevent.stop>
              <div :class="$style.menuHead"><CraftText :text="menu.title" /></div>
              <button :class="$style.menuItem" data-craft-menu-remove @click="editMod('remove')">Remove it</button>
              <button v-if="menu.locks" :class="$style.menuItem" data-craft-menu-fracture @click="editMod('fracture')">{{ menu.mod.fractured ? 'Remove the fracture' : 'Fracture it (keeps it through rerolls)' }}</button>
              <button v-if="menu.turns" :class="$style.menuItem" data-craft-menu-reroll @click="editMod('reroll')">Reroll its numbers</button>
              <button v-if="menu.turns" :class="$style.menuItem" @click="editMod('max')">Best roll of its tier</button>
              <div v-if="menu.tiers.length > 1" :class="$style.menuTiers">
                <span class="w-dim" :class="css.small">Tier:</span>
                <button
                  v-for="t in menu.tiers" :key="t.tier"
                  class="w-chip" :class="{ on: t === menu.mod.mod }"
                  :title="t.text.replace(/\n/g, ' / ')"
                  :data-craft-menu-tier="t.tier"
                  @click="editMod('tier', t)">T{{ t.tier }}</button>
              </div>
            </div>
          </Teleport>
        </div>
      </div>
    </div>
  </WPanel>
</template>

<script setup lang="ts">
import { computed, defineAsyncComponent, shallowRef, ref, watch, nextTick, onMounted, onBeforeUnmount } from 'vue'
import { parseClipboard } from '@/parser'
import { isPoe2Data, ITEMS_ITERATOR } from '@/assets/data'
import { WPanel, WEmpty, WIcon, WKbd, WTabs, WInfo, vItemTip } from '../ui'
import WFoldCaret from '../ui/WFoldCaret.vue'
import { usePrice } from '../shared/price'
import type { CraftWidget } from './widget'
import type { CraftPress } from './early'
import { loadCraftModFile, template, type CraftGame, type CraftMod, type CraftModFile, type EssenceMod, type Gen, type ModPool } from './pool'
import { poe1KindOf, gameClassOf, type ItemMod, type KindOf, type Rarity } from './item'
import type { SpecialData } from './special'
import { addsOf, essenceOutcome, outcomeOf, rarityFor, slotUse, type Outcome } from './engine'
import { actionsFor, omensFor, omensOf, actionFamily, essenceActionFor, type CraftAction } from './actions'
import { keptMods } from './metamods'
import { anointStep, press as pressOrb, reforge, markLabel, pct, pressEssence, freeOf, wellChoices, isNormalChoice, drawReveal, reveal, lordOf, corruptShape, canSocket, transformLine, type ForgeData, type SimItem, type Step } from './sim'
import { modRows, boneRows, poolRows, essencesForRow, essenceRowOpen, tierLabel, type ModRow, type RowState, type TierRow, hasChances, listLayout, layoutCols } from './rows'
import { lockText, lockMark, clashesOf, sideChanceOf, barWidth } from './row-marks'
import { cleanLine, implicitLines } from './weapon'
import { rollRows, divineOutcome } from './divine'
import { bareNumbers, modLines, numbersOf, statLines, totalsOf, transformOf, type BaseNumbers } from './numbers'
import type { Rune } from './poe2/runes'
import CraftItemCard, { type CardPreview } from './CraftItemCard.vue'
import CraftText from './CraftText.vue'
import CraftModLine from './CraftModLine.vue'
import CraftSetup from './CraftSetup.vue'
import CraftScratch from './CraftScratch.vue'
import CraftEssenceGrid from './CraftEssenceGrid.vue'
import CraftAnoint from './CraftAnoint.vue'
import CraftGroupHead from './CraftGroupHead.vue'
import CraftHeldBoxes from './CraftHeldBoxes.vue'
import CraftLog from './CraftLog.vue'
import CraftOutcomes from './CraftOutcomes.vue'
import CraftPicked from './CraftPicked.vue'
import CraftRail from './CraftRail.vue'
import CraftRolls from './CraftRolls.vue'
import CraftTiers from './CraftTiers.vue'
import CraftSockets from './CraftSockets.vue'
import { ANOINT_CLASS, anointRefusal, type AnointRecipe } from './anoint'
import type { EmotionFile, EmotionRow } from './poe2/emotions'
import { implicitsFor, type ImplicitFile } from './implicits'
import { loadBaseStats, loadCorruption, loadEmotions, loadForgemarks, loadImplicits, loadSpecial } from './data-files'
import { craftBases, baseCopy, type CraftBase, type StatsOf } from './setup'
import { readCopy, type BaseCtx } from './read'
import { useSteps } from './history'
import { CRAFT_QUALITY, MAX_SOCKETS, addStep, baseStep, emptySocketsStep, isLevelStep, isQualityStep, isRollStep, levelStep, modStep, qualityStep, removeStep, resetStep, rareOnly, rollStep, runeStep, socketStep, uncorrupted, uncorruptStep, unsocketStep, whiteStep, type ModEdit } from './edits'
import { corrupts, heldCorrupting, uniqueBlocks, worksOnCorrupted, type CorruptBlock, type CorruptWith } from './corrupting'
import { railFor, gradesFor, gradeMark, shortName, toggledOmens, type RailOrb } from './rail'
import { SIDES, focusOf, foldsOver, isLitBy, litBy, ownList } from './focus'
import { flip, isShut, shut } from './folds'
import { useCraftKeys } from './keys'
import { LEFT_MIN, MAIN_MIN, useLeftColumn } from './left-column'
import CraftHeld, { lastMouse, trackMouse } from './CraftHeld.vue'
import { rollDragBusy, rollsOf, withRange } from './rolls'
import css from './craft-lists.module.css'

const props = defineProps<{ config: CraftWidget, press: CraftPress | null }>()
const emit = defineEmits<{ close: [] }>()

// Big by default: most of the screen, up to 110rem on a wide one.
const WIDTH = 'min(calc(94vw / var(--w-ui-scale, 1)), 100rem)'
const game: CraftGame = isPoe2Data() ? 'poe2' : 'poe1'
const ACTIONS = actionsFor(game)
const OMENS = omensFor(game)
const FILTERS: Array<{ value: 'all' | RowState, label: string }> = [
  { value: 'all', label: 'All' }, { value: 'on', label: 'On item' }, { value: 'can', label: 'Can roll' }, { value: 'blocked', label: 'Locked' }, { value: 'special', label: 'Essence only' }
]
const LORDS: Record<string, string> = { Ulaman: '#7fd0ff', Amanamu: '#ff8a6a', Kurgal: '#c58bff' }

// 'held': what the held corrupting currency can do, in the two boxes; no tab of its own.
type Tab = 'mods' | 'rolls' | 'held'

const file = shallowRef<CraftModFile | null>(null)
const loadError = shallowRef(false)
const notCraftable = shallowRef<string | null>(null)
const pool = shallowRef<ModPool | null>(null)
const copy = shallowRef('')
const { steps, pos, fresh, tick, item, prevItem, start, add, to, runFrom, replaceLast, dropLast } = useSteps()
const essence = shallowRef<EssenceMod | null>(null)
const tab = shallowRef<Tab>('mods')
const filter = shallowRef<'all' | RowState>('all')
const open = ref<Record<string, boolean>>({})
const hover = shallowRef<ModRow | null>(null)
const hoverRune = shallowRef<Rune | null>(null)
// The Well's three; rolls: how many times they were drawn (2 = the game's one Abyssal Echoes reroll; more is just for fun).
const well = shallowRef<{ opts: CraftMod[], rolls: number } | null>(null)
const runes = shallowRef<Rune[]>([])
const enchants = shallowRef<string[]>([])
// PoE 2's special corruption data (special.ts), loaded once.
const special = shallowRef<SpecialData | null>(null)
// PoE 2's Bloodforged suffixes (forgemarks.json), once loaded.
const forge = shallowRef<ForgeData | null>(null)
// PoE 2's Liquid Emotions on jewels (emotions.json and its code), once loaded.
const emotionFile = shallowRef<EmotionFile | null>(null)
const emotionCode = shallowRef<typeof import('./poe2/emotions') | null>(null)
const CraftEmotions = defineAsyncComponent(() => import('./poe2/CraftEmotions.vue'))
const baseNumbers = shallowRef<BaseNumbers>({ weapon: null, defence: null })
let kindOf: KindOf | null = null

// The mod list, and how an item finds its kind, loaded once.
async function load () {
  try {
    file.value ??= await loadCraftModFile(game)
    kindOf ??= game === 'poe2' ? (await import('./poe2/kind')).poe2KindOf : poe1KindOf
    if (!statsOf.value) loadStats().catch(() => {})
    return true
  } catch {
    loadError.value = true
    steps.value = []
    return false
  }
}
onMounted(() => { if (!props.press) load() })

// What each base brings, by base, so undo across a base change gets it back.
const ctxs = new Map<string, BaseCtx>()
// A unique has no mod list and numbers of its own: kept apart from its white base's.
const ctxKey = (i: SimItem) => i.rarity === 'unique' ? `${i.base}|unique` : i.base
let extrasClass = ''
// The copy last pressed: Alt + C on it again carries on, even after a base change.
let lastPress = ''
function applyCtx (c: BaseCtx) {
  pool.value = c.pool
  copy.value = c.copy
  baseNumbers.value = c
  if (game === 'poe2' && c.itemClass !== extrasClass) { extrasClass = c.itemClass; runes.value = []; enchants.value = []; loadPoe2Extras(c.itemClass) }
}

async function read (p: CraftPress) {
  // The same item again (Alt + C after closing): carry on where it was left.
  if (p.clipboard === lastPress && steps.value.length) return
  loadError.value = false
  notCraftable.value = null
  if (!await load() || !file.value || !kindOf) return
  const refuse = (why: string) => { steps.value = []; notCraftable.value = why }
  const parsed = parseClipboard(p.clipboard).unwrapOr(null)
  if (!parsed) return refuse("Couldn't read that item.")
  if (parsed.isUnidentified) return refuse('Identify it first: Craft needs its modifiers.')
  const got = readCopy(game, p.clipboard, parsed, file.value, kindOf)
  if (!got.item) return refuse(`No mod list for ${got.itemClass || 'that item'} yet.`)
  ctxs.clear()
  extrasClass = ''
  ctxs.set(ctxKey(got.item), got.ctx)
  begin(got.item, 'Your item', 'The item as you copied it')
  lastPress = p.clipboard
}

// A new first step: the hovered item, or a base started from scratch.
function begin (first: SimItem, label: string, note: string) {
  applyCtx(ctxs.get(ctxKey(first))!)
  start({ item: first, label, note, odds: '' })
  essence.value = null
  well.value = null
  open.value = {}
  // The currency still picked from the last item shows what it does to this one.
  tab.value = tabFor(action.value)
  drop()
}

// The item setup Each base's level, weapon numbers and implicits, for the base
// list and a base started from scratch (PoE 1: the tooltip files; PoE 2:
// base-drops.json).
const statsOf = shallowRef<StatsOf | undefined>(undefined)
async function loadStats () {
  try {
    statsOf.value = await loadBaseStats(game)
  } catch { statsOf.value = () => undefined }
}
const bases = computed<CraftBase[]>(() => file.value && statsOf.value ? craftBases(game, ITEMS_ITERATOR('"craftable"'), file.value, statsOf.value) : [])
/** A white item of this base, read from a made-up copy like any hovered one. */
function readBase (b: CraftBase, itemLevel: number): SimItem | null {
  if (!file.value || !kindOf) return null
  const text = baseCopy(b, itemLevel)
  const parsed = parseClipboard(text).unwrapOr(null)
  const got = parsed && readCopy(game, text, parsed, file.value, kindOf)
  if (!got?.item) return null
  if (!ctxs.has(b.name)) ctxs.set(b.name, got.ctx)
  return got.item
}
function remember (b: string, level: number) {
  props.config.lastBase = b
  props.config.lastLevel = level
}
async function startFrom (b: CraftBase, level: number) {
  if (!await load()) return
  ctxs.clear()
  extrasClass = ''
  const white = readBase(b, level)
  if (!white) { notCraftable.value = `No mod list for ${b.name} yet.`; return }
  lastPress = ''
  remember(b.name, level)
  const c = ctxs.get(b.name)
  if ((c?.weapon || c?.defence) && !white.quality) white.quality = CRAFT_QUALITY
  begin(white, 'New', `A white ${b.name}, item level ${level}${white.quality ? `, quality ${white.quality}%` : ''}`)
}
function setBase (b: CraftBase) {
  const i = item.value
  if (!i || b.name === i.base) return
  const white = readBase(b, i.itemLevel)
  if (!white) return
  remember(b.name, i.itemLevel)
  const ctx = ctxs.get(b.name)!
  push(baseStep(i, white, ctx.pool, ownImplicits(b.name, ctx.copy)))
}
function setLevel (level: number) {
  const i = item.value
  if (!i || !pool.value) return
  const from = runFrom(isLevelStep)
  remember((from ?? i).base, level)
  // Dragged back to where it was: no step at all.
  if (from && level === from.itemLevel) { dropLast(); moved(); return }
  carryOn(!!from, levelStep(i, (from ?? i).itemLevel, level, pool.value))
}
function setRarity (r: Rarity) {
  const i = item.value
  if (i && cleanItem.value && r !== i.rarity) push(resetStep(i, cleanItem.value, r))
}
function toWhite () {
  const i = item.value
  const clean = cleanItem.value
  if (!i || !clean) return
  const s = whiteStep(clean, hasQuality.value)
  push({ ...s, note: `${s.note}${i.rarity === 'unique' ? `, from ${i.name}` : ''}${i.corrupted ? ', uncorrupted' : ''}` })
}
// A copy that shows a Vaal Orb's implicits (PoE 1): its own, still on it, else its base's at their best roll.
function ownImplicits (base: string, text = copy.value) {
  if (!implicitLines(text, true).length) return undefined
  const own = implicitLines(text)
  return own.length ? own : statsOf.value?.(base)?.implicits?.map(l => l.replace(/\((-?[\d.]+)-(-?[\d.]+)\)/g, '$2')) ?? []
}
// The item to set a rarity on: uncorrupted, or a unique's white base.
const cleanItem = computed<SimItem | null>(() => {
  const now = item.value
  if (!now) return null
  const i = now.corrupted ? uncorrupted(now, ownImplicits(now.base)) : now
  if (i.rarity !== 'unique') return i
  // A PoE 2 unique on a Runeforged or Runemastered base: the plain one, those have no Normal item.
  const plain = i.base.replace(/^Rune(?:forged|mastered) /, '')
  const b = bases.value.find(x => x.name === i.base) ?? bases.value.find(x => x.name === plain)
  const white = b && readBase(b, i.itemLevel)
  return white ? { ...white, quality: i.quality, sockets: i.sockets } : null
})
function uncorrupt () {
  const i = item.value
  if (i?.corrupted) push(uncorruptStep(i, ownImplicits(i.base)))
}
// Quality: weapons and armour, where it changes the numbers. A scratch item
// and Back to white start at 20%; a hovered item keeps its own.
const hasQuality = computed(() => !!baseNumbers.value.weapon || !!baseNumbers.value.defence)
function setQuality (q: number) {
  const i = item.value
  if (!i || q === i.quality) return
  const from = runFrom(isQualityStep)
  carryOn(!!from, qualityStep(i, (from ?? i).quality, q))
}
// The tiers an item level opens above another, for the slider's ticks.
function opensAt (lo: number, hi: number) {
  const p = pool.value
  if (!p) return []
  return p.mods.filter(m => m.level > lo && m.level <= hi && m.weight > 0).sort((a, b) => a.tier - b.tier || b.level - a.level)
}

// PoE 1: the implicits a Vaal Orb can give, loaded with the first item.
const implicitFile = shallowRef<ImplicitFile | null>(null)
watch(item, (i) => {
  if (game === 'poe1' && i && !implicitFile.value) loadImplicits().then(f => { implicitFile.value = f }).catch(e => { console.warn('[craft] corrupted implicits', e) })
}, { immediate: true })
const vaalImplicits = computed(() => implicitFile.value && item.value ? implicitsFor(implicitFile.value, item.value.itemClass, item.value.itemLevel) : [])

async function loadPoe2Extras (itemClass: string) {
  // A quick undo and redo across classes: only the latest class's lists land.
  const stale = () => extrasClass !== itemClass
  const r = (await import('./poe2/runes')).runesFor(itemClass)
  if (stale()) return
  runes.value = r
  try {
    const f = await loadCorruption()
    const cls = gameClassOf(itemClass)
    if (!stale()) enchants.value = f.enchants.filter(e => cls in e.on).map(e => e.text)
  } catch { if (!stale()) enchants.value = [] }
  try {
    special.value ??= await loadSpecial()
  } catch { special.value = null }
  try {
    forge.value ??= await loadForgemarks()
  } catch { forge.value = null }
  if (/^Jewels?$/.test(itemClass)) {
    try {
      emotionCode.value ??= await import('./poe2/emotions')
      emotionFile.value ??= await loadEmotions()
    } catch { emotionFile.value = null }
  }
}

// Anoint (PoE 1, three oils) or Instil (PoE 2, three Distilled Emotions) an
// amulet. The recipes load once an amulet shows.
const anointList = shallowRef<AnointRecipe[] | null>(null)
let anointAsked = false
// Asked again on the next item after a failed load.
watch(item, (i) => {
  if (!i || !ANOINT_CLASS.test(i.itemClass) || anointList.value || anointAsked) return
  anointAsked = true
  import('./anoint-load').then(m => m.loadAnointRecipes(game)).then(list => { anointList.value = list })
    .catch((e) => { anointAsked = false; console.warn('[craft] anoint recipes', e) })
}, { immediate: true })
function applyAnoint (r: AnointRecipe) {
  const i = item.value
  if (!i || anointRefusal(i)) return
  push(anointStep(i, r, game))
}
// Undo and redo across a base change: the lists follow the item's base.
watch(() => item.value && ctxKey(item.value), (b) => { const c = b ? ctxs.get(b) : null; if (c && c.pool !== pool.value) applyCtx(c) })

// History
function push (step: Step) {
  add(step)
  well.value = null
  hover.value = null
  hoverRune.value = null
}
// The same edit again (dragging the item level's slider, a roll) is one step:
// it moves as you drag, and one Undo takes it all back.
function carryOn (again: boolean, step: Step) {
  if (again) replaceLast(step)
  else push(step)
}
// The Well's three and a mod's menu belong to the step they opened on.
function moved () {
  well.value = null
  menu.value = null
}
function go (i: number) { if (to(i)) moved() }

const shown = () => !!item.value && !!document.querySelector('[data-craft]')?.getClientRects().length
const craftKeys = useCraftKeys({
  shown,
  escape: drop,
  step: by => go(pos.value + by),
  pick: (n) => { const a = railActions.value[n]; if (a) pickUp(gradeOf(a).id) },
  // As a click on the item does: the slam, and a bone let go after it.
  use: () => { if (held.value) slam() }
})

// The rail: the orbs this item takes, Normal / Greater / Perfect under them.
const family = (a: CraftAction | null | undefined) => a ? actionFamily(a) : ''
const railActions = computed(() => item.value ? railFor(item.value, ACTIONS) : [])
// Each orb's grade: the held one's own, else the last picked for that orb (Normal first).
const gradeMemo = ref<Record<string, string>>({})
function gradeOf (a: CraftAction): CraftAction {
  const grades = gradesFor(a, ACTIONS)
  return grades.find(g => g.id === props.config.action) ?? grades.find(g => g.id === gradeMemo.value[a.id]) ?? a
}
watch(() => props.config.action, (id) => {
  const a = id ? railActions.value.find(x => gradesFor(x, ACTIONS).some(g => g.id === id)) : null
  if (a) gradeMemo.value = { ...gradeMemo.value, [a.id]: id! }
})
// The orbs as the rail draws them, each at its grade.
const rail = computed<RailOrb[]>(() => railActions.value.map((a) => {
  const g = gradeOf(a)
  return {
    id: a.id,
    family: family(a),
    group: a.group,
    grade: g.id,
    name: g.name,
    mark: gradeMark(g),
    grades: gradesFor(a, ACTIONS).map(x => ({
      id: x.id,
      empty: !!x.minLevel && gradeEmpty(x),
      short: gradeMark(x),
      title: `${x.name}${x.minLevel ? `: modifiers of level ${x.minLevel} or more` : ''}`
    })),
    on: family(a) === family(action.value) && !essence.value,
    usable: usable(g)
  }
}))
// The wheel over an orb: up a grade or down one; on the held orb it switches the held grade.
function gradeWheel (id: string, e: WheelEvent) {
  const a = railActions.value.find(x => x.id === id)
  if (!a) return
  const list = gradesFor(a, ACTIONS)
  if (list.length < 2 || !e.deltaY) return
  const at = list.findIndex(g => g.id === gradeOf(a).id)
  const next = list[Math.max(0, Math.min(list.length - 1, at + (e.deltaY < 0 ? 1 : -1)))]
  if (next.id === list[at]?.id) return
  gradeMemo.value = { ...gradeMemo.value, [a.id]: next.id }
  if (family(a) === family(action.value) && !essence.value) pick(next.id)
}

const essenceActionOf = (e: EssenceMod): CraftAction => essenceActionFor(e, game)
const action = computed<CraftAction | null>(() =>
  essence.value ? essenceActionOf(essence.value) : ACTIONS.find(a => a.id === props.config.action) ?? null)

const omenChoices = computed(() => action.value ? omensOf(action.value, OMENS) : [])
const activeOmens = computed(() => omenChoices.value.filter(o => props.config.omens.includes(o.name)))

// Each currency opens what it does: a Vaal Orb its outcomes, the Divine Orb the rolls, the rest the mods.
const tabFor = (a?: CraftAction | null): Tab => corrupts(a?.op) ? 'held' : a?.op === 'values' ? 'rolls' : 'mods'
// A unique's one view: the lists of the orb in hand are unfolded, unless folded by hand.
const vaalOpen = (b: CorruptBlock, id: string) => open.value[`vu|${b.id}|${id}`] ?? action.value?.name === b.currency
// Its part of Corruption, in sight.
function showCorruption (a: CraftAction) {
  const b = corruptBlocks.value.find(x => x.currency === a.name)
  if (!b) return
  shut.vaal = false
  shut[`vc|${b.id}`] = false
  nextTick(() => document.querySelector(`[data-craft-vaal-block="${b.id}"]`)?.scrollIntoView({ block: 'nearest' }))
}
function pick (id: string) {
  essence.value = null
  const a = ACTIONS.find(x => x.id === id)
  if (family(a) !== family(action.value)) props.config.omens = []
  props.config.action = id
  tab.value = tabFor(a)
  if (corrupts(a?.op) && stacked.value) showCorruption(a!)
  unfoldLit()
}

// Picking a currency puts it on the mouse; click the item to use it, as in game.
const held = shallowRef(false)
const fx = shallowRef<{ x: number, y: number, key: number, name: string } | null>(null)
const scale = () => parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--w-ui-scale')) || 1
// Clicking the picked orb again lets it go: no longer held, lit, or filtering
// the lists (putting it down left it lit and still in use).
function letGo () {
  drop()
  // What it did goes with it: the mods again.
  if (tab.value === tabFor(action.value)) tab.value = 'mods'
  essence.value = null
  props.config.action = null
  props.config.omens = []
}
function pickUp (id: string) {
  // On another tab, a click on the held one shows what it does again; else it lets go.
  if (props.config.action === id && !essence.value && (stacked.value || view.value === tabFor(action.value))) { letGo(); return }
  pick(id)
  held.value = true
}
function drop () {
  held.value = false
  menu.value = null
}
// A new item keeps the last one's currency only if it takes it: an Architect's
// Orb kept from a corrupted item made a new one's Corruption tab show its
// outcomes instead of the Vaal Orb's.
watch(() => steps.value[0]?.item, (first) => {
  const a = ACTIONS.find(x => x.id === props.config.action)
  if (first && a && !railActions.value.some(x => family(x) === family(a))) {
    props.config.action = null
    props.config.omens = []
    held.value = false
    tab.value = 'mods'
  }
}, { immediate: true })
function slam (target?: ItemMod) {
  const a = action.value
  if (!a || !canUse.value) return
  // A Forgemark goes on the mod you click, nowhere else.
  if (a.op === 'forgemark' && !target) return
  fx.value = { x: lastMouse.x, y: lastMouse.y, key: Date.now(), name: a.name }
  setTimeout(() => { if (fx.value && Date.now() - fx.value.key >= 500) fx.value = null }, 520)
  use(target)
  if (a.op === 'desecrate') drop()
}
let lastShownCheck = 0
function track (e: MouseEvent) {
  trackMouse(e)
  // Closed or hidden (another tool, back to the game): nothing stays on the
  // mouse. Checked at most a few times a second (it asks for layout).
  const now = e.timeStamp
  if (held.value && now - lastShownCheck > 250) {
    lastShownCheck = now
    if (!shown()) drop()
  }
}
function closeMenu () { menu.value = null }
onMounted(() => {
  window.addEventListener('mousemove', track, { passive: true })
  window.addEventListener('blur', drop)
  window.addEventListener('click', closeMenu)
})
onBeforeUnmount(() => {
  window.removeEventListener('mousemove', track)
  window.removeEventListener('blur', drop)
  window.removeEventListener('click', closeMenu)
})
const { leftEl, dragging, splitDown } = useLeftColumn((px) => { props.config.leftW = px })

// A mod on the card: click goes to its line, tiers open; right-click changes it.
const flash = shallowRef<string | null>(null)
function focusMod (m: ItemMod) {
  const mod = m.mod
  if (!mod) return
  tab.value = 'mods'
  filter.value = 'all'
  const rows = rowsOf.value[m.gen]
  const key = `${m.gen}|${mod.family}|${template(mod.text)}`
  const row = rows.find(r => r.key === key) ?? rows.find(r => r.state === 'on' && r.tiers.some(t => t.onItem && t.tier === mod.tier && t.text === mod.text))
  if (!row) return
  open.value = { ...open.value, [row.key]: true }
  flash.value = row.key
  setTimeout(() => { if (flash.value === row.key) flash.value = null }, 1400)
  nextTick(() => document.querySelector(`[data-craft-key="${CSS.escape(row.key)}"]`)?.scrollIntoView({ block: 'center', behavior: 'smooth' }))
}
const menu = shallowRef<{ x: number, y: number, mod: ItemMod, tiers: CraftMod[], title: string, locks: boolean, turns: boolean } | null>(null)
function openMenu (m: ItemMod, e: MouseEvent) {
  const i = item.value
  const p = pool.value
  // A unique's own are what it is.
  if (!i || !p || m.unique) return
  held.value = false
  // One the lists don't know (an essence's, a new one) has no tiers.
  const own = m.mod
  const tpl = own ? template(own.text) : ''
  const tiers = own ? p.mods.filter(x => x.gen === m.gen && x.family === own.family && template(x.text) === tpl && x.level <= i.itemLevel).sort((a, b) => a.tier - b.tier) : []
  // A mark, or one not revealed yet, has nothing to change.
  const empty = m.unrevealed || (!!m.mark && m.mark.kind !== 'upgrade')
  const title = m.unrevealed ? `Unrevealed Desecrated ${m.gen === 'prefix' ? 'Prefix' : 'Suffix'}` : empty ? markLabel(m) : m.lines.map(cleanLine).join(' / ')
  const s = scale()
  menu.value = {
    x: Math.min(e.clientX / s, window.innerWidth / s - 300),
    y: Math.min(e.clientY / s, window.innerHeight / s - 220),
    mod: m,
    tiers,
    title,
    // "Desecrated Modifiers cannot be Fractured" (keywords.json).
    locks: !empty && (m.fractured || !m.desecrated),
    turns: !empty && (!!own || m.lines.some(l => rollsOf(withRange(l)).length > 0))
  }
}
function editMod (how: ModEdit, tier?: CraftMod) {
  const m = menu.value?.mod
  menu.value = null
  if (item.value && m) push(modStep(item.value, m, how, Math.random, tier))
}
// An essence-only mod row: pick the essence that adds it, the best one this
// item takes (a Perfect one on a PoE 2 rare, a lower one on a magic item).
function essenceFromRow (r: ModRow) {
  if (!item.value || !pool.value) return
  const all = essencesForRow(r.key, pool.value)
  const e = all.find(takesEssence) ?? all[0]
  if (e && essence.value?.essence !== e.essence) pickEssence(e)
}
// Liquid Emotions (PoE 2 jewels): the jewel's colour picks each one's mod.
const emotionList = computed<EmotionRow[]>(() => game === 'poe2' && emotionCode.value && emotionFile.value && pool.value ? emotionCode.value.emotionRows(emotionFile.value, pool.value.kind, pool.value) : [])
const emotionHold = (r: EmotionRow, side?: Gen | null) => emotionCode.value?.emotionHold(r, side) ?? null
// A row in the Prefixes or Suffixes group: judged by that side's mod alone.
function takesEmotion (r: EmotionRow, side: Gen | null = null) {
  const h = side ? emotionCode.value?.emotionSide(r, side) ?? null : emotionHold(r)
  return !!h && takesEssence(h)
}
// Clicked in a side's group, it holds that side's mod.
function pickEmotion (r: EmotionRow, side: Gen | null = null) {
  const h = emotionHold(r, side)
  if (h) pickEssence(h)
}
// A new base (setup strip, undo, redo) changes what a held emotion adds: hold
// the new jewel's mod of the same emotion, or let it go when this one has none.
watch(emotionList, (rows) => {
  const e = essence.value
  if (!e?.emotion) return
  const r = rows.find(x => x.name === e.essence)
  const h = r && emotionHold(r, e.gen)
  if (h) essence.value = h
  else { essence.value = null; held.value = false }
})
function pickEssence (e: EssenceMod) {
  // The same one again lets it go; an emotion's other side's row holds that side instead.
  if (essence.value?.essence === e.essence && essence.value.gen === e.gen) { essence.value = null; held.value = false; return }
  if (family(action.value) !== 'essence') props.config.omens = []
  essence.value = e
  tab.value = 'mods'
  shut.ess = false
  // Picked from a list it goes on the mouse, like a currency: click the item to use it.
  held.value = true
  unfoldLit()
}
function toggleOmen (name: string) { props.config.omens = toggledOmens(props.config.omens, name, OMENS) }

const outcome = computed<Outcome | null>(() => {
  const i = item.value
  const p = pool.value
  const a = action.value
  if (!i || !p || !a) return null
  if (essence.value) return essenceOutcome(i, p, essence.value, a, activeOmens.value)
  return outcomeOf(i, p, a, activeOmens.value)
})
const canUse = computed(() => !!outcome.value?.ok && !item.value?.destroyed && (!item.value?.corrupted || worksOnCorrupted(action.value?.op)))

// Nothing left for a Greater or Perfect orb to roll on this item.
function gradeEmpty (a: CraftAction) {
  const i = item.value
  const p = pool.value
  if (!i || !p) return false
  const o = outcomeOf(i, p, a)
  return o.ok && (a.op === 'add' || a.op === 'swap' || a.op === 'reroll') && !addsOf(o).length
}
function usable (a: CraftAction) {
  const i = item.value
  const p = pool.value
  return !!i && !!p && outcomeOf(i, p, a).ok
}

function use (target?: ItemMod) {
  const i = item.value
  const p = pool.value
  const a = action.value
  if (!i || !p || !a) return
  const r = essence.value
    ? pressEssence(i, p, essence.value, a, activeOmens.value, Math.random)
    : pressOrb(i, p, a, activeOmens.value, Math.random, { game, corruptions: enchants.value, implicits: vaalImplicits.value, shape: shape.value, special: special.value, target, white: i.rarity === 'unique' && cleanItem.value ? { item: cleanItem.value, pool: ctxs.get(cleanItem.value.base)!.pool } : null })
  if (!r) return
  push({ item: r.item, label: shortName(a), note: r.note, odds: r.odds, used: a.name })
}

// The Reforging Bench
// The Bloodforged suffixes this kind of gear can get, and the held vial's.
const bloodRows = computed(() => pool.value ? forge.value?.blood[pool.value.kind] ?? [] : [])
const heldVial = computed(() => action.value?.mark === 'blood' ? action.value.vial ?? null : null)
function addBlood (text: string) {
  addMod({ name: 'of Blood', gen: 'suffix', family: `Bloodforged: ${text}`, level: forge.value?.level ?? 65, text, weight: 0, tier: 1, tiers: 1 }, { fractured: true })
}
const marks = computed(() => item.value?.mods.filter(m => m.mark) ?? [])
const benchText = 'Every mark becomes a fractured modifier at once.\n- **Forgemark**: a new one on its side, by weight (Greater: level 35+, Perfect: 50+).\n- **Upgrading**: its modifier one tier better.\n- **Bloodmark**: one of its vial\'s Bloodforged suffixes, each as likely.\n\nAfter that the item takes no more marks.'
function reforgeNow () {
  const i = item.value
  const p = pool.value
  if (!i || !p) return
  const r = reforge(i, p, forge.value, Math.random)
  if (r) push({ item: r.item, label: 'Reforge', note: r.note, odds: r.odds })
}

// The Well of Souls
const veiled = computed(() => item.value?.mods.find(m => m.unrevealed) ?? null)
// One choice per desecrated mod, and per normal mod line (any tier) unless an omen named a lord.
const wellPool = computed(() => item.value && pool.value && veiled.value ? wellChoices(item.value, pool.value, veiled.value) : [])
const wellText = computed(() => {
  const n = wellPool.value.length
  if (!n) return 'Nothing in the data fits this unrevealed modifier.'
  const normal = pool.value ? wellPool.value.filter(c => isNormalChoice(pool.value!, c)).length : 0
  const from = `${n - normal} desecrated${normal ? ` and ${normal} own` : ''} mods${veiled.value!.veil?.lord ? ` (${veiled.value!.veil.lord} only)` : ''}`
  // Short: a hover title (help-format's limit).
  if (well.value) return `Keep one. From ${from}, each as likely (odds unpublished).${well.value.rolls > 1 ? ` Rerolled ${well.value.rolls - 1}×; the game allows one.` : ''}`
  return `This ${veiled.value!.gen} comes from ${from}.`
})
function drawWell () {
  well.value = { opts: drawReveal(wellPool.value, Math.random), rolls: (well.value?.rolls ?? 0) + 1 }
  tick.value++
}
function pickReveal (m: CraftMod) {
  const i = item.value
  if (!i || !veiled.value) return
  const next = reveal(i, veiled.value, m, Math.random)
  const got = next.mods.find(x => x.mod === m)!
  const extra = (well.value?.rolls ?? 1) - 1
  push({ item: next, label: 'Reveal', note: `Revealed ${got.lines.join(' / ')}`, odds: `Kept 1 of ${well.value?.opts.length ?? 3} shown, from ${wellPool.value.length} possible (each as likely)${extra ? `, after ${extra} reroll${extra === 1 ? '' : 's'}` : ''}` })
}
const normalMod = (m: CraftMod) => !!pool.value && !pool.value.desecrated.includes(m)
const lordName = (m: CraftMod) => normalMod(m) ? 'Normal' : lordOf(m) ?? 'Abyss'
const lordColour = (m: CraftMod) => normalMod(m) ? NORMAL_TONE : lordColourOf(lordOf(m))
// The Well's own-mod choices: a plain chip, not a lord's colour.
const NORMAL_TONE = 'var(--w-text-dim, #a89f8c)'
const lordColourOf = (l: string | null | undefined) => LORDS[l ?? ''] ?? 'var(--w-mod-desecrated)'

// Runes
const transform = computed(() => transformOf(item.value?.runes ?? [], runes.value))
const runeText = (name: string) => runes.value.find(r => r.name === name)?.lines ?? []
function putRune (r: Rune) {
  const i = item.value
  if (i && !i.corrupted) push(runeStep(i, r))
}
function takeRune (at: number) {
  const i = item.value
  if (i) push(unsocketStep(i, at, runes.value.find(r => r.name === i.runes[at])))
}

// The card's numbers: the item's now, before the last step, and the base's own.
const numbers = (i: SimItem | null) => i ? numbersOf(i, baseNumbers.value, statLines(i, runes.value)) : { weapon: null, defence: null }
const numbersNow = computed(() => numbers(item.value))
const numbersBefore = computed(() => numbers(prevItem.value))
const numbersBare = computed(() => bareNumbers(baseNumbers.value))

// The Divine view
const rolls = computed(() => item.value ? rollRows(item.value) : [])
// Only the totals a Divine can move.
const divineStats = computed(() => showRolls.value && item.value ? divineOutcome(item.value, i => totalsOf(i, baseNumbers.value, runes.value), Math.random).filter(s => s.best - s.worst > 0.05) : [])
const implicits = computed(() => item.value?.implicits ?? (copy.value ? implicitLines(copy.value) : []))

// Hovering an outcome: the card lights the lines it can hit, and a dashed
// line shows where an added one lands. Nothing moves.
const hoverOutcome = shallowRef<string | null>(null)
const useHover = shallowRef(false)
const glow = computed<'all' | ItemMod[] | null>(() => {
  const h = hoverOutcome.value
  if (h === 'brick' && item.value) {
    const kept = keptMods(item.value)
    return item.value.mods.filter(m => !kept.includes(m))
  }
  if (h === 'reroll' || h === 'multiply') return 'all'
  // Hovering Use: what the held orb can take off.
  if (useHover.value && outcome.value?.removes.length) return outcome.value.removes.map(r => r.mod)
  return null
})
watch(() => item.value, () => { hoverOutcome.value = null })
// Set a roll from the card's bar: the number in place, its range kept.
function setRoll (m: ItemMod, line: number, k: number, value: number) {
  const i = item.value
  if (!i || i.corrupted || m.lines[line] == null) return
  const from = runFrom(s => isRollStep(s, i.mods.indexOf(m), line))
  const step = rollStep(i, m, line, k, value, from)
  if (step) carryOn(!!from, step)
}

// What hovering a row or a rune would put on the item
const previews = computed<CardPreview[]>(() => {
  const out: CardPreview[] = []
  const ho = hoverOutcome.value
  if (ho) {
    const o = corruptList.value.find(x => x.id === ho)
    if (o && /enchant/.test(ho)) out.push({ tag: '+ Ench', text: o.list?.length ? `one of ${o.list.length} corruption enchantments` : o.label, colour: '#d2aaff' })
    else if (ho === 'socket') out.push({ tag: '+ Sock', text: 'an augment socket, past the limit', colour: '#8fd8ff' })
    else if (ho === 'quality') out.push({ tag: '+ Q', text: 'quality raised, up to 23%', colour: '#b9b2ff' })
  }
  const h = hover.value
  if (h) out.push({ tag: h.gen === 'prefix' ? '+ P' : '+ S', text: h.text.replace(/\n/g, ' / '), colour: '#b9b2ff' })
  const r = hoverRune.value
  const i = item.value
  if (r && i) {
    for (const l of r.lines) out.push({ tag: '+ Rune', text: l, colour: '#8fd8ff' })
    if (r.effect.transform) {
      const t = { ...transform.value, ...r.effect.transform }
      for (const l of modLines(i)) {
        const after = transformLine(l, t)
        if (after !== l) out.push({ tag: 'Turns', text: after, colour: '#ffcf8a' })
      }
    }
  }
  return out
})
const previewDps = computed(() => {
  const r = hoverRune.value
  const i = item.value
  if (!r || !i) return null
  return numbersOf(i, baseNumbers.value, statLines(i, runes.value, { transform: r.effect.transform, lines: r.lines })).weapon?.dps ?? null
})

const free = computed(() => item.value ? freeOf(item.value) : { prefix: 0, suffix: 0 })
const slots = computed(() => item.value ? slotUse(item.value) : null!)
const slotText = computed(() => `Prefixes ${slots.value.prefix.text} · Suffixes ${slots.value.suffix.text}`)

const BURST: Record<string, string> = { exalt: 'rgba(226,187,94,.85)', chaos: 'rgba(143,180,90,.85)', annul: 'rgba(185,200,216,.85)', divine: 'rgba(243,220,154,.85)', vaal: 'rgba(192,57,43,.85)', bone: 'rgba(197,139,255,.85)' }
const burst = computed(() => {
  const s = steps.value[pos.value]
  if (s?.label === 'Rune') return 'rgba(143,216,255,.85)'
  if (s?.label === 'Reveal') return 'rgba(197,139,255,.85)'
  const a = ACTIONS.find(x => x.name === s?.used)
  return BURST[family(a)] ?? 'rgba(226,187,94,.7)'
})

// The lists
const bySide = <T>(of: (side: Gen) => T): Record<Gen, T> => ({ prefix: of('prefix'), suffix: of('suffix') })
const rowsOf = computed(() => bySide(side => item.value && pool.value ? modRows(item.value, pool.value, side, outcome.value, action.value) : []))
// Search: every word must appear (case ignored), in a mod's text or an essence's name.
const modQuery = ref('')
const words = computed(() => modQuery.value.toLowerCase().split(/\s+/).filter(Boolean))
const matches = (text: string) => { const t = text.toLowerCase(); return words.value.every(w => t.includes(w)) }
// Whether the item takes this essence now (a PoE 2 magic item no Perfect one, a rare only those).
const takesEssence = (e: EssenceMod) => {
  const i = item.value
  const p = pool.value
  return !!i && !!p && essenceOutcome(i, p, e, essenceActionOf(e)).ok
}
// One list per side: every mod in one steady order (by spawn weight), the item's
// own in place, essence-only ones last. A filter chip, the search and, while a
// Bloodvial or a lord's bone is held, its own list narrow it.
const lists = computed(() => bySide(side => rowsOf.value[side]
  .filter(r => (filter.value === 'all' || r.state === filter.value) && matches(r.text) && inFocus(rowKey(r)))
  .sort((a, b) => Number(a.key.includes('|essence|')) - Number(b.key.includes('|essence|')) || (b.weight ?? 0) - (a.weight ?? 0))))
const listOf = (side: Gen) => lists.value[side]
// From the side's whole list, so columns don't come and go while searching or filtering.
const layouts = computed(() => bySide(side => listLayout(rowsOf.value[side])))
// Each row's share, for its bar against the biggest on its side.
const shares = computed(() => bySide(side => listOf(side).map(r => r.chance ?? r.open)))
// An essence-only row on a full side locks only when no essence that gives it
// works: a Perfect essence removes a mod itself.
function specialFull (r: ModRow) {
  const i = item.value
  const p = pool.value
  return r.state === 'special' && free.value[r.gen] <= 0 && !(i && p && essenceRowOpen(i, p, r.key))
}
const lockOf = (r: ModRow) => lockText(r, specialFull(r))
const markOf = (r: ModRow) => lockMark(r, specialFull(r))
// The held currency's grade (II, III) for a row it is too high for.
const heldGrade = computed(() => {
  const a = action.value
  return a && gradesFor(a, ACTIONS).some(g => g.id === a.id) ? gradeMark(a) : a?.minLevel ? `L${a.minLevel}` : ''
})
// The essence an essence-only row's mod comes from (the best one), for its tag.
const essenceOf = (r: ModRow) => pool.value ? essencesForRow(r.key, pool.value)[0]?.essence ?? null : null
// The rows each one excludes, and the ones lit red while its tab is hovered.
const clashes = computed(() => clashesOf(rowsOf.value.prefix, rowsOf.value.suffix))
const clashOn = ref<string[]>([])
// The new mod's chance of landing on each side: the two add up to 100%.
const sideChance = computed(() => bySide(side => sideChanceOf(rowsOf.value[side])))
const bones = computed(() => bySide(side => view.value === 'mods' && item.value && pool.value ? boneRows(item.value, pool.value, side).filter(r => matches(r.text) && (!heldLord.value || r.lord === heldLord.value)) : []))
// The lord an omen names for the held bone: the only mods it lists.
const heldLord = computed(() => boneHeld.value ? activeOmens.value.find(o => o.lord)?.lord ?? null : null)
// What a Vaal Orb can do to this item: socket, quality, or a unique's values.
const shape = computed(() => corruptShape(item.value?.itemClass ?? '', item.value?.rarity ?? 'rare', runes.value.length > 0, item.value?.name, special.value))
const corruptWith = computed<CorruptWith>(() => ({ game, enchants: enchants.value, shape: shape.value, special: special.value, implicits: vaalImplicits.value }))
const corrupting = computed(() => heldCorrupting(action.value?.op, item.value, corruptWith.value))
const corruptList = computed(() => corrupting.value.outcomes)
const corruptBlocks = computed(() => item.value && stacked.value ? uniqueBlocks(item.value, corruptWith.value) : [])

// A unique has no mod list: one stacked view, no tabs.
const stacked = computed(() => item.value?.rarity === 'unique')
const showRolls = computed(() => tab.value === 'rolls' || stacked.value)
// What the two boxes show. Nothing corrupting in hand any more, or no rolls: the mods.
// A row gone from under the mouse sends no mouseleave: its preview goes with it.
const view = computed<Tab>(() => (tab.value === 'held' && !corruptHeld.value) || (tab.value === 'rolls' && !rolls.value.length) ? 'mods' : tab.value)
watch([view, () => action.value?.id], () => { hover.value = null; hoverOutcome.value = null })
// The filters and the search are the mods': used on Rolls, they go there.
watch(words, (w) => { if (w.length && tab.value === 'rolls') tab.value = 'mods' })
function filterTo (f: 'all' | RowState) {
  filter.value = f
  tab.value = 'mods'
}
const tabs = computed(() => {
  const out: Array<{ value: Tab, label: string, count?: number }> = [{ value: 'mods', label: 'Modifiers' }]
  if (rolls.value.length) out.push({ value: 'rolls', label: 'Rolls', count: rolls.value.length })
  return out
})

// The mods runes unlock (PoE 2), by side and pool, and the rune each needs.
const pools = computed(() => bySide((side) => {
  const i = item.value
  const p = pool.value
  return i && p && view.value === 'mods' ? poolRows(i, p, side).map(s => ({ ...s, rows: s.rows.filter(r => matches(r.text)) })).filter(s => s.rows.length) : []
}))
const poolRune = (name: string) => runes.value.find(r => r.effect.unlocks === name)?.name ?? null
// The Genesis Tree's pools (PoE 2): its nodes add them to the Rings and Belts it births.
const genesisKind = (name: string) => /^Genesis (\w+)$/.exec(name)?.[1] ?? null
function poolHelp (name: string) {
  const g = genesisKind(name)
  return g
    ? `Only on a Ring or Belt the Genesis Tree births, with a node that says “Birthed Items can roll additional ${g}-related Modifiers” (or always have one). The game gives each the same weight.`
    : `Only with a rune that says “Can roll ${name} modifiers” in a socket. The game gives each the same weight.`
}
function poolNote (name: string) {
  if (genesisKind(name)) return 'birthed by the Genesis Tree'
  const r = poolRune(name)
  if (r && item.value?.runes.includes(r)) return `${r} is socketed`
  return r ? `with ${r} socketed` : `with a rune that unlocks ${name}`
}

// Implicits: the base's lines and its corruption enchantments.
const implicitOn = computed(() => [...implicits.value, item.value?.enchant, item.value?.enchant2].filter((l): l is string => !!l))
const corruptHeld = computed(() => corrupts(action.value?.op))

// What the picked currency touches: those sections light up and unfold.
const lit = computed(() => litBy(action.value, essence.value, outcome.value))
// Held, what it can't touch fades and keeps its place.
const focusKeys = computed(() => {
  const o = outcome.value
  if (!held.value || !o || essence.value) return null
  // A bone lands where its own mods can; the side's share of the pool isn't its.
  return focusOf(o, lit.value, s => o.adds[s].length > 0 || (o.action.op !== 'desecrate' && (sideChance.value[s] ?? 0) > 0))
})
// A Bloodvial, or a bone with a lord's omen: the boxes show just that list (focus.ts).
const narrow = computed(() => !!focusKeys.value && ownList(action.value, activeOmens.value))
const boneHeld = computed(() => held.value && !essence.value && action.value?.op === 'desecrate')
const inFocus = (k: string) => !narrow.value || focusKeys.value!.includes(k)
const rowKey = (r: ModRow) => `m|${r.gen}|${r.state === 'blocked' && r.lock === 'full' ? 'full' : r.state}`
const faded = (k: string) => !narrow.value && !!focusKeys.value && !focusKeys.value.includes(k)
// Nothing to list on that side: its box says so.
const sideEmpty = (side: Gen) => !listOf(side).length && !(filter.value === 'all' && (
  (bones.value[side].length > 0 && inFocus(`b|${side}`)) ||
  pools.value[side].some(x => inFocus(`p|${side}|${x.pool}`)) ||
  (side === 'suffix' && bloodRows.value.length > 0 && inFocus('x|suffix|blood'))))
const isLit = (k: string) => isLitBy(lit.value, k) || (!!hoverRune.value?.effect.unlocks && k.startsWith('p|') && k.endsWith(`|${hoverRune.value.effect.unlocks}`))
function unfoldLit () {
  nextTick(() => { for (const k of lit.value.flatMap(foldsOver)) shut[k] = false })
}
// The essence grid under the card; the rail button folds it.
const essencesOpen = computed(() => !isShut('ess'))
const essenceList = computed(() => [...pool.value?.essences ?? []].sort((a, b) => a.family.localeCompare(b.family) || b.level - a.level || a.essence.localeCompare(b.essence)))
// The search box narrows the grid too.
const essenceShown = computed(() => essenceList.value.filter(e => matches(`${e.essence} ${e.text}`)))
// The rail's Essence button shows a real essence: the held one, else the
// best this item takes.
const essenceIcon = computed(() => (essence.value?.emotion ? null : essence.value?.essence) ??
  [...essenceList.value].filter(e => !e.alloy).sort((a, b) => b.level - a.level).find(takesEssence)?.essence ??
  essenceList.value.find(e => !e.alloy)?.essence ?? 'Essence of Greed')

// Click a line to put it on the item, while its side has room, or would on a Magic or Rare one.
const roomFor = (g: Gen, rare = false) => !!item.value && !item.value.corrupted && !!rarityFor(item.value, g, rare)
const fits = (r: ModRow) => r.state === 'can' || (r.state === 'blocked' && r.lock === 'full')
const addable = (r: ModRow) => fits(r) && roomFor(r.gen) && (!!r.mod || r.tiers.filter(t => !t.tooHigh).length === 1)
const tierAddable = (r: ModRow, t: TierRow) => fits(r) && roomFor(r.gen) && !t.tooHigh && !t.onItem
function rowClick (r: ModRow) {
  if (r.state === 'special') essenceFromRow(r)
  else if (r.tiers.length > 1) toggle(r.key)
  else if (addable(r)) addMod(r.mod ?? r.tiers.find(t => !t.tooHigh)!.mod)
}
// A mod on the item comes off by hand from its row, as the card's right-click
// Remove does, a fractured one too: it's locked for currency, not for you.
const removable = (r: ModRow) => r.state === 'on' && !!r.onMod && !!item.value?.mods.includes(r.onMod)
function removeRowMod (r: ModRow, e: MouseEvent) {
  e.stopPropagation()
  if (item.value && r.onMod && removable(r)) push(removeStep(item.value, r.onMod))
}
function addMod (mod: CraftMod, extra: Partial<ItemMod> = {}) {
  if (item.value && roomFor(mod.gen, rareOnly(extra))) push(addStep(item.value, mod, Math.random, extra))
}

function toggle (key: string) { open.value = { ...open.value, [key]: !open.value[key] } }

const prices = usePrice()
const price = (name: string) => prices.priceOf(name, { ns: 'ITEM' })?.chaos ?? null

const dataSource = computed(() => file.value ? `${file.value.source}, ${file.value.built}` : '')

// Last: a press waiting already is read at once, with everything above in place.
watch(() => props.press, (p) => { if (p) { craftKeys.own(); read(p) } }, { immediate: true })
</script>

<style module>
.page { display: flex; flex-direction: column; gap: var(--w-s2); height: 100%; min-height: 0; padding: 0 var(--w-s3) var(--w-s3) var(--w-s1); }
.bar { display: flex; align-items: center; gap: var(--w-s2); flex-wrap: wrap; }
.arrows { display: inline-flex; gap: 2px; }
.steps { display: flex; align-items: center; flex: 1; min-width: 0; overflow-x: auto; }
.step { display: flex; align-items: center; gap: var(--w-s1); min-width: 26px; height: 26px; justify-content: center; padding: 0 var(--w-s1); border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); background: var(--w-chip-ground, transparent); font-size: var(--w-fs-sm); white-space: nowrap; flex: none; }
.step img { width: 18px; height: 18px; object-fit: contain; }
.flagStep { color: var(--w-gold, #d9b25a); }
.link { width: 8px; height: 1px; flex: none; background: var(--w-frame, var(--w-border)); }
.stepOn { border-color: var(--w-frame-lit, var(--w-accent)); background: var(--w-chip-on, transparent); box-shadow: 0 0 0 1px var(--w-frame-lit, var(--w-accent)), 0 0 8px rgba(227, 183, 95, 0.35); }
/* The left column a little narrower: the mod rows get the room. */
.layout { display: grid; grid-template-columns: auto var(--left-w, minmax(18rem, 22rem)) minmax(0, 1fr); gap: var(--w-s3); flex: 1; min-height: 0; grid-template-rows: minmax(0, 1fr); }
/* The resize bar sits in the gap left of the lists, the full height of the layout. */
.layout > .main { grid-row: 1; grid-column: 3; }
.split { grid-row: 1; grid-column: 3; align-self: stretch; justify-self: start; width: var(--w-s3); margin-left: calc(-1 * var(--w-s3)); cursor: col-resize; touch-action: none; position: relative; z-index: 1; }
.split::after { content: ''; position: absolute; top: 0; bottom: 0; left: 50%; width: 2px; transform: translateX(-50%); border-radius: 1px; background: transparent; transition: background 0.12s; }
.split:hover::after, .split.dragging::after { background: var(--w-gold, #d9b25a); opacity: 0.6; }
/* The window keeps one height; the left column and each box on the right scroll on their own (layout A). */
.left { display: flex; flex-direction: column; gap: var(--w-s2); min-width: 0; overflow-y: auto; overscroll-behavior: contain; scrollbar-width: thin; scrollbar-gutter: stable; }
.left > * { flex: none; }
.tierText { justify-self: start; align-self: center; color: var(--w-text-faint, #6a6256); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 100%; font-family: var(--w-num-face, inherit); }
.faded { opacity: 0.45; cursor: help; }
.gradeWord { font-family: var(--w-num-face, inherit); }
.sideLock { font-size: var(--w-fs-xs); color: #c9a070; margin-right: 4px; }
.share { display: flex; align-items: center; justify-content: flex-end; gap: 4px; color: var(--w-text-dim); }
.shareBar { display: block; height: 4px; max-width: 1.4rem; border-radius: 1px; background: var(--w-gold-fade, #7a6340); flex: none; }
.tabRow { display: flex; align-items: flex-end; gap: var(--w-s2); flex-wrap: wrap; }
.tabRow > :first-child { flex: none; }
.searchBox { flex: 1; min-width: 18rem; display: flex; align-items: center; gap: 3px; flex-wrap: wrap; padding: 2px 4px 2px var(--w-s2); background: var(--w-well, rgba(0, 0, 0, 0.4)); border: 1px solid var(--w-well-line, var(--w-border)); border-radius: var(--w-r-sm); box-shadow: var(--w-well-shadow, none); }
.searchBox:focus-within { border-color: var(--w-frame-hi, var(--w-accent)); }
.searchIcon { color: var(--w-text-faint, #6a6256); font-size: var(--w-fs-xs); }
.searchInput { flex: 1; min-width: 10rem; background: none; border: 0; outline: 0; color: var(--w-text); font: inherit; font-size: var(--w-fs-md); padding: 2px 4px; }
.inChip { font-size: var(--w-fs-xs); }
.main { container-type: inline-size; min-width: 0; min-height: 0; display: flex; flex-direction: column; gap: var(--w-s2); overflow-y: auto; overscroll-behavior: contain; scrollbar-width: thin; }
.main > * { flex: none; }
/* A section the held currency touches. */
.lit { box-shadow: 0 0 0 1px color-mix(in srgb, var(--w-accent) 70%, transparent), 0 0 12px color-mix(in srgb, var(--w-accent) 25%, transparent); }
.implicits { flex-direction: row; align-items: baseline; gap: var(--w-s3); padding: var(--w-s1) var(--w-s3); font-size: var(--w-fs-md); }
.implicitsHead { flex: none; font-family: var(--w-head); font-size: var(--w-fs-lg); color: var(--w-gold, #d9b25a); }
.implicitLines { min-width: 0; display: flex; flex-wrap: wrap; gap: 0 var(--w-s4); color: var(--w-mod-implicit, #8888ff); }
.runeChip { display: inline-flex; align-items: center; gap: 4px; margin-top: 2px; }
.vials { display: flex; gap: 2px; flex-wrap: wrap; }
.vial { display: inline-flex; }
.well { border: 1px solid var(--w-mod-desecrated); border-radius: var(--w-r-md); padding: var(--w-s2); background: linear-gradient(180deg, rgba(197, 139, 255, 0.1), rgba(0, 0, 0, 0.25)); display: flex; flex-direction: column; gap: var(--w-s2); }
.wellTop { display: flex; align-items: center; gap: var(--w-s2); }
.wellName { font-family: var(--w-head); color: var(--w-mod-desecrated); }
.bench { border: 1px solid #e0624f; border-radius: var(--w-r-md); padding: var(--w-s2); background: linear-gradient(180deg, rgba(224, 98, 79, 0.1), rgba(0, 0, 0, 0.25)); }
.benchName { font-family: var(--w-head); color: #e0624f; }
.wellOpts { display: flex; flex-direction: column; border: 1px solid var(--w-border); border-radius: var(--w-r-sm); overflow: hidden; background: rgba(0, 0, 0, 0.35); }
.wellOpt { text-align: left; display: grid; grid-template-columns: 6rem minmax(0, 1fr) auto; gap: var(--w-s2); align-items: center; padding: var(--w-s2); font-size: var(--w-fs-md); animation: rise 0.4s ease-out; }
.wellOpt + .wellOpt { border-top: 1px solid rgba(255, 255, 255, 0.08); }
.wellOpt:hover { background: rgba(197, 139, 255, 0.12); }
.wellText { min-width: 0; text-align: center; }
.keep { font-size: var(--w-fs-xs); font-weight: 600; padding: 1px 8px; border-radius: 999px; border: 1px solid var(--w-mod-desecrated); color: var(--w-mod-desecrated); }
.wellOpt:hover .keep { background: var(--w-mod-desecrated); color: #1a1222; }
.main > .sides { flex: 1 0 20rem; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr); grid-template-rows: repeat(2, minmax(0, 1fr)); gap: var(--w-s2); }
/* The runes under the boxes: folded they are a heading; open, a box of one height too. */
.main > .sockets { max-height: 40%; }
/* Side by side from 36rem: the essences left this column, so its rows are short. */
@container (min-width: 36rem) { .main > .sides { flex-basis: 10rem; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); grid-template-rows: minmax(0, 1fr); } }
.pill { align-self: center; justify-self: end; padding: 0 6px; border-radius: var(--w-r-pill, 999px); background: rgba(143, 224, 138, 0.1); border: 1px solid rgba(143, 224, 138, 0.35); color: var(--w-up); }
/* Lists whose rows never fold drop the caret column. */
/* A held bone's own mods come right under the side's heading, over the mods it shares with the item. */
.first { order: -1; }
:has(> .first) > [data-craft-fold]:first-child { order: -2; }
.noCaret { --row-cols: 4.2rem minmax(0, 1fr) minmax(2.6rem, auto); }
.listNote { margin-left: auto; font-family: var(--w-body, inherit); font-size: var(--w-fs-xs); white-space: nowrap; }
/* One list per side: the item's own mods green in place, a lock where a mod can't roll now. */
.onRow { background: linear-gradient(90deg, color-mix(in srgb, var(--w-up) 16%, transparent), color-mix(in srgb, var(--w-up) 4%, transparent)); box-shadow: inset 3px 0 0 var(--w-up); }
.onNote { justify-self: end; font-size: var(--w-fs-xs); color: var(--w-up); }
.lock { justify-self: end; color: #c9a070; font-size: var(--w-fs-xs); cursor: help; padding: 0 4px; }
.essTag { display: inline-flex; align-items: center; justify-content: center; cursor: help; width: 20px; height: 20px; padding: 0; border-radius: 3px; }
.vaalHead { display: inline-flex; align-items: center; gap: var(--w-s1); }
.dataInfo { align-self: center; margin-left: auto; font-family: serif; font-weight: 400; }
/* A group tab: the mods it excludes light up red while it's hovered. */
.grpTab { display: inline-flex; align-items: center; gap: 3px; margin-left: 6px; padding: 0 4px; font-family: var(--w-num, inherit); font-size: var(--w-fs-xs); color: var(--w-text-dim); border: 1px solid var(--w-border); border-radius: var(--w-r-sm); cursor: help; vertical-align: 1px; }
.grpTab:hover { color: #ff9a8a; border-color: #a04a40; }
.drop { border-radius: var(--w-r-md); }
.armed { cursor: none; box-shadow: 0 0 0 2px var(--w-accent), 0 0 18px rgba(226, 187, 94, 0.45); }
.slam img { width: 44px; height: 44px; object-fit: contain; }
.slam { position: fixed; z-index: 1002; pointer-events: none; zoom: var(--w-ui-scale, 1); transform: translate(-40%, -40%); animation: slam 0.5s ease-in forwards; }
.flash { animation: flash 1.4s ease-out; border-radius: var(--w-r-sm); }
.menu { position: fixed; z-index: 1003; zoom: var(--w-ui-scale, 1); min-width: 16rem; max-width: 22rem; display: flex; flex-direction: column; gap: 2px; padding: var(--w-s2); background: var(--w-surface, #1a1611); border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); box-shadow: 0 6px 24px rgba(0, 0, 0, 0.6); font-size: var(--w-fs-md); }
.menuItem { text-align: left; padding: 3px var(--w-s2); border-radius: var(--w-r-sm); }
.menuItem:hover { background: var(--w-row-fade, rgba(255, 255, 255, 0.08)); color: var(--w-accent); }
.menuHead { padding-bottom: var(--w-s1); border-bottom: 1px solid var(--w-border); margin-bottom: var(--w-s1); font-size: var(--w-fs-sm); }
.menuTiers { display: flex; flex-wrap: wrap; gap: 2px; align-items: center; padding-top: var(--w-s1); }
@keyframes slam { 0% { transform: translate(-40%, -40%) scale(1.5); opacity: 1; } 70% { transform: translate(-40%, -40%) scale(0.55); opacity: 1; } 100% { transform: translate(-40%, -40%) scale(0.4); opacity: 0; } }
@keyframes flash { 0%, 40% { background: rgba(226, 187, 94, 0.28); } 100% { background: transparent; } }
@keyframes rise { from { opacity: 0; transform: translateY(6px); } to { opacity: 1; transform: none; } }
@media (prefers-reduced-motion: reduce) { .wellOpt, .slam, .flash { animation: none; } }
</style>
