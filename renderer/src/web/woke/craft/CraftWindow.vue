<template>
  <WPanel title="Craft" icon="essence" :hotkey="config.hotkey" :width="WIDTH" max-height="92vh" data-craft :data-tip-gear="item?.itemClass || undefined">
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
      <CraftSetup v-if="bases.length && item.rarity !== 'unique'" :game="game" :item="item" :bases="bases" :has-quality="hasQuality" :opens="opensAt" @base="setBase" @level="setLevel" @rarity="setRarity" @white="toWhite" @quality="setQuality" />
      <div :class="$style.layout" :style="config.leftW ? { '--left-w': `max(${LEFT_MIN}px, min(${config.leftW}px, 100% - ${MAIN_MIN}px - 6rem))` } : undefined">
        <!-- The currencies this item takes -->
        <div :class="$style.rail" data-craft-rail>
          <!-- Grades as the game counts them, I / II / III, in the orb's corner;
               the chips to switch show under the held orb only, and the mouse
               wheel over any orb changes its grade (Guy, 17 Dec). -->
          <div v-for="(a, i) in railActions" :key="a.id" :class="$style.railItem">
            <!-- A thin line where one kind of currency ends (Guy, 19 Dec, pick B). -->
            <span v-if="i && a.group !== railActions[i - 1].group" :class="$style.railGap" data-craft-rail-gap />
            <button
              v-item-tip="{ name: gradeOf(a).name, delay: 500 }"
              data-tip-while-quiet
              :class="[$style.orb, { [$style.on]: family(a) === family(action) && !essence, [$style.off]: !usable(gradeOf(a)) }]"
              :data-craft-action="family(a)"
              @click="pickUp(gradeOf(a).id)"
              @wheel.prevent="gradeWheel(a, $event)">
              <WIcon :item="gradeOf(a).name" size="lg" fallback="fas fa-coins" title="" />
              <span v-if="gradesOf(a).length > 1" :class="$style.gradeMark" data-craft-grade-mark>{{ gradesOf(a).find(g => g.id === gradeOf(a).id)?.short }}</span>
              <span v-if="i < 9" :class="$style.keyMark" :data-craft-key-mark="i + 1">{{ i + 1 }}</span>
            </button>
            <div v-if="gradesOf(a).length > 1 && family(a) === family(action) && !essence" :class="$style.grades">
              <button
                v-for="g in gradesOf(a)" :key="g.id"
                :class="[$style.grade, { [$style.gradeOn]: config.action === g.id, [$style.gradeEmpty]: g.empty }]"
                :title="g.empty ? `${g.title}: nothing on this item level fits it` : g.title"
                :data-craft-grade="g.id"
                @click="pickUp(g.id)">{{ g.short }}</button>
            </div>
          </div>
          <span v-if="pool && pool.essences.length && railActions.length" :class="$style.railGap" data-craft-rail-gap />
          <button
            v-if="pool && pool.essences.length"
            :class="[$style.orb, { [$style.on]: !!essence }]"
            :title="essencesOpen ? 'Essences: under the item. Click to fold them' : 'Essences: click to show them under the item'"
            data-craft-essences
            @click="showEssences">
            <WIcon :item="essenceIcon" size="lg" fallback="fas fa-flask" title="" />
          </button>
        </div>

        <!-- The item as the game shows it, and the picked currency under it -->
        <div ref="leftEl" :class="$style.left" data-craft-left>
          <!-- Undo, redo, and every step so far: atop the left column, so the right side starts at the top (Guy, 17 Dec). -->
          <div :class="$style.bar">
            <!-- History (Guy, 17 Dec, pick A): arrows, then the steps themselves.
                 The flag is your item; steps ahead of you dim until you press anew. -->
            <span :class="$style.arrows">
              <button class="w-icon-btn" :disabled="pos === 0" title="Undo (Ctrl+Z or the mouse's Back button)" aria-label="Undo" data-craft-undo @click="go(pos - 1)"><i class="fas fa-undo" /></button>
              <button class="w-icon-btn" :disabled="pos >= steps.length - 1" title="Redo (Ctrl+Y, Ctrl+Shift+Z or the mouse's Forward button)" aria-label="Redo" data-craft-redo @click="go(pos + 1)"><i class="fas fa-redo" /></button>
            </span>
            <div :class="$style.steps" data-craft-steps>
              <template v-for="(s, i) in steps" :key="i">
                <span v-if="i" :class="[$style.link, i > pos && $style.stepAfter]" />
                <button
                  v-item-tip="s.used ? { name: s.used } : undefined"
                  :class="[$style.step, { [$style.stepOn]: i === pos, [$style.stepAfter]: i > pos, [$style.flagStep]: !i }]"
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
              :stats="stats" :prev-stats="prevStats" :implicits="implicits"
              :rune-text="runeText" :transform="transform"
              :previews="previews" :preview-dps="previewDps"
              :free="free" :burst="burst"
              :defence="defence" :prev-defence="prevDefence"
              :base-stats="baseStats" :base-defence="baseDefence"
              :glow="glow"
              :rollable="!held && !item.corrupted"
              @pick="m => held ? slam(m ?? undefined) : m && focusMod(m)"
              @menu="openMenu"
              @roll="setRoll" />
          </div>
          <!-- The Well of Souls: an unrevealed desecrated mod on the item -->
          <div v-if="veiled && !item.corrupted" :class="$style.well" data-craft-well>
            <div :class="$style.wellTop">
              <b :class="$style.wellName">Well of Souls</b>
              <span class="w-dim grow" :class="$style.small">{{ well ? 'Keep one' : '' }} <i :class="$style.help" :title="wellText">?</i></span>
              <button v-if="!well" class="w-btn w-btn--primary" :disabled="!wellPool.length" data-craft-reveal @click="drawWell()">Reveal: show three</button>
              <button v-else-if="well.rolls === 1" v-item-tip="{ name: 'Omen of Abyssal Echoes' }" class="w-btn" data-craft-echo @click="drawWell()">Reroll the three (Abyssal Echoes)</button>
              <button v-else class="w-btn" title="Just for fun: the game allows one reroll" data-craft-reroll @click="drawWell()">Reroll again <span class="w-dim">({{ well.rolls - 1 }})</span></button>
            </div>
            <div v-if="well" :class="$style.wellOpts">
              <button v-for="m in well.opts" :key="m.name + m.text" :class="$style.wellOpt" data-craft-reveal-opt @click="pickReveal(m)">
                <span :class="[$style.chip, $style.badge]" :style="{ '--tone': lordColour(m) }">{{ lordName(m) }}</span>
                <span :class="$style.wellText"><span v-for="(l, j) in m.text.split('\n')" :key="j" class="block"><CraftText :text="l" /></span></span>
                <span :class="$style.keep">Keep</span>
              </button>
            </div>
          </div>
          <!-- The Reforging Bench: the item's Forgemarks, all revealed at once -->
          <div v-if="marks.length && !item.corrupted" :class="$style.bench" data-craft-bench>
            <div :class="$style.wellTop">
              <b :class="$style.benchName">Reforging Bench</b>
              <span class="w-dim grow" :class="$style.small">{{ marks.length }} mark{{ marks.length === 1 ? '' : 's' }}: {{ marks.map(markLabel).join(', ') }}</span><WInfo :text="benchText" />
              <button class="w-btn w-btn--primary" data-craft-reforge @click="reforgeNow">Reforge</button>
            </div>
          </div>
          <!-- The held currency in one bar (Guy, 17 Dec, pick A): the orb, its omens
               beside it, its price and Use; a full item shows as red pips, and
               equal outcomes as one strip. -->
          <div v-if="action && outcome" :class="$style.picked" data-craft-picked>
            <div :class="$style.pickedTop">
              <WIcon :item="action.name" size="lg" title="" />
              <span :class="$style.pickedName">
                <span v-item-tip="{ name: action.name }">{{ action.name }}</span>
                <span v-if="action.minLevel" :class="[$style.chip, $style.badge]" style="--tone: var(--w-accent)">lvl {{ action.minLevel }}+</span>
                <span v-if="outcome.ok && outcome.says.length" :class="[$style.chip, $style.badge]" style="--tone: var(--w-gold, #d9b25a)" :title="outcome.notes.join('\n')" data-craft-says>{{ outcome.says.join(', ') }}</span>
                <i v-if="outcome.notes.length" :class="$style.help" :title="outcome.notes.join('\n')" data-craft-notes>?</i>
              </span>
              <!-- Omens keep their tooltips while a currency is held: you pick them with it in hand. -->
              <span v-if="omenChoices.length" :class="$style.omens" data-tip-while-quiet>
                <button
                  v-for="o in omenChoices" :key="o.name"
                  v-item-tip="{ name: o.name }"
                  :class="[$style.omen, { [$style.on]: config.omens.includes(o.name) }]"
                  :data-craft-omen="o.name"
                  @click="toggleOmen(o.name)">
                  <WIcon :item="o.name" size="md" :fallback="'fas fa-eye'" title="" />
                </button>
              </span>
              <span class="grow" />
              <WPrice :chaos="price(action.name)" :unit="action.name === 'Divine Orb' ? 'chaos' : 'auto'" />
              <span v-if="action.op === 'forgemark'" class="w-dim" :class="$style.small" data-craft-use-hint>Click a modifier on the item</span>
              <button v-else class="w-btn w-btn--primary" :disabled="!canUse" data-craft-use @mouseenter="useHover = true" @mouseleave="useHover = false" @click="use()">Use</button>
            </div>
            <div v-if="activeOmens.length" :class="$style.small">
              <span v-for="o in activeOmens" :key="o.name" class="w-accent block">{{ o.text }}</span>
            </div>
            <div v-if="!outcome.ok && slotsFull" :class="[$style.small, $style.fullRow]" :title="outcome.why" data-craft-why>
              <span v-for="p in sidePips" :key="p.side" :class="[$style.pips, p.full && $style.pipsFull]"><span :class="$style.pipSide">{{ p.label }}</span><b v-for="n in p.limit" :key="n" :class="n > p.used && $style.pipEmpty" /></span>
              <span class="w-down">full</span>
            </div>
            <div v-else-if="!outcome.ok" class="w-down" :class="$style.small" data-craft-why>{{ outcome.why }}</div>
            <div v-if="corruptHeld && outcome.ok" :class="$style.oddsStrip" data-craft-odds-strip>
              <span v-for="o in corruptList" :key="o.id" :style="{ flex: architectNow ? 1 : 1, background: OUTCOME_TONE[o.id] ?? '#8a8070' }" :title="`${o.label}: ${pct(architectNow ? 0.5 : 1 / corruptList.length)}`" @mouseenter="hoverOutcome = o.id" @mouseleave="hoverOutcome = null">{{ OUTCOME_WORD[o.id] ?? o.label }}</span>
            </div>
            <div v-else-if="gradeWarn" class="w-down" :class="$style.small" data-craft-grade-warn>{{ gradeWarn }}</div>
            <div v-if="outcome.forced?.emotion?.alts?.length" :class="$style.small" data-craft-forced>
              <span class="w-dim">Adds one of:</span>
              <span v-for="a in forcedAdds" :key="a.gen + a.text" class="block" data-craft-forced-alt><span class="w-dim">{{ a.gen }}:</span> <CraftText :text="a.text.replace(/\n/g, ' / ')" /></span>
            </div>
            <div v-else-if="outcome.forced" :class="$style.small" data-craft-forced>
              <span class="w-dim">Guaranteed {{ sidesOf(outcome.forced).join(' or ') }}:</span> <CraftText :text="outcome.forced.text.replace(/\n/g, ' / ')" />
            </div>
            <!-- The held orb's own list sits under it (Guy, 17 Dec, pick A). -->
          <section v-if="corruptHeld" :class="[$style.group, $style.heldList]" data-craft-outcomes>
              <div :class="$style.groupHead" style="--tone: var(--w-mod-corrupted)"><span :class="$style.fold" /><b>{{ corruptBadge }} outcomes</b><span :class="$style.count">{{ corruptList.length }}</span><span :class="$style.headNote" data-craft-each>each {{ pct(architectNow ? 0.5 : 1 / corruptList.length) }} <i :class="$style.help" :title="architectNow ? 'GGG publishes no odds: guides give half and half.' : 'Vaal outcome odds aren\'t published: each counts as equally likely.'">?</i></span></div>
              <div v-for="o in corruptList" :key="o.id" :class="$style.rowWrap" data-craft-corrupt>
                <div :class="[$style.row, hoverOutcome === o.id && $style.hoverRow]" @click="o.list && toggle(`vaal|${o.id}`)" @mouseenter="hoverOutcome = o.id" @mouseleave="hoverOutcome = null">
                  <span><WFoldCaret v-if="o.list" :open="!!open[`vaal|${o.id}`]" /></span>
                  <span :class="[$style.badge, $style.chip]" style="--tone: var(--w-mod-corrupted)">{{ OUTCOME_WORD[o.id] ?? corruptBadge }}</span>
                  <span :class="$style.rowText">{{ o.label }}<span v-if="o.list" class="w-dim" :class="$style.small"> {{ o.list.length }} · each {{ pct(1 / o.list.length) }}</span></span>
                  <span />
                </div>
                <div v-if="o.list && open[`vaal|${o.id}`]" :class="$style.tiers" data-craft-vaal-list>
                  <div v-for="e in o.list" :key="e" :class="$style.tier"><span /><span /><span :class="$style.wrap"><CraftText :text="e" /></span><span /><span /></div>
                </div>
              </div>
            </section>
            <div v-if="heldVial" class="w-dim" :class="$style.small" data-craft-blood-hint>Becomes one of {{ bloodRows.filter(b => b.vials.includes(heldVial!)).length }} Bloodforged suffixes: lit under Suffixes.</div>
          </div>
          <!-- Every press so far, folded (Guy, 17 Dec, pick B): a click goes back to it.
               Its heading is the last press (Guy, 19 Dec, pick A): one box, not a
               "Last" line over a log of the same presses. -->
          <div v-if="steps.length > 1" :class="$style.log" data-craft-log>
            <div :class="$style.logHead" data-craft-fold data-craft-log-fold @click="flip('log')">
              <WFoldCaret :open="!isShut('log')" />
              <span v-if="pos > 0" :class="$style.lastPress" data-craft-last>
                <WIcon v-if="steps[pos].used" :item="steps[pos].used!" size="sm" fallback="fas fa-circle" title="" /><i v-else class="fas fa-pen" />
                <span class="min-w-0"><CraftText :text="steps[pos].note" /></span>
                <i v-if="steps[pos].odds" :class="$style.help" :title="steps[pos].odds" @click.stop>?</i>
              </span>
              <b v-else>Craft log</b>
              <span class="grow" />
              <span class="w-dim" :class="$style.small" data-craft-spent>{{ steps.length - 1 }} step{{ steps.length === 2 ? '' : 's' }}<template v-if="spent.count"> · <WPrice :chaos="spent.chaos" /></template></span>
            </div>
            <template v-if="!isShut('log')">
              <button
                v-for="(s, i) in steps" :key="i"
                :class="[$style.logRow, { [$style.logOn]: i === pos, [$style.stepAfter]: i > pos }]"
                data-craft-log-row
                @click="go(i)">
                <WIcon v-if="s.used" :item="s.used" size="sm" fallback="fas fa-circle" title="" /><i v-else :class="i ? 'fas fa-pen' : 'fas fa-flag'" />
                <span class="grow min-w-0"><CraftText :text="i ? s.note : 'Your item'" /></span>
                <WPrice v-if="s.used" :chaos="s.uses ? recipeCost(s.uses, price) : price(s.used)" :unit="!s.uses && s.used === 'Divine Orb' ? 'chaos' : 'auto'" />
              </button>
            </template>
          </div>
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

        <!-- Drag to give the left side or the lists more room; double-click goes back to the default (Guy, 20 Dec). -->
        <div :class="[$style.split, dragging && $style.dragging]" role="separator" aria-orientation="vertical" title="Drag to resize. Double-click to reset." data-craft-split @pointerdown="splitDown" @dblclick="config.leftW = null" />

        <!-- Every mod there is -->
        <div :class="$style.main">

          <div :class="$style.tabRow">
            <WTabs v-if="!stacked" v-model="tab" :options="tabs" data-craft-tabs />
              <!-- Search and its filters in one box (Guy, 17 Dec, pick A); each side's heading shows its slots. -->
              <div v-if="tab === 'mods' && !stacked" :class="$style.searchBox" :title="slotText" data-craft-slots :data-craft-slots-text="slotText">
                <i class="fas fa-search" :class="$style.searchIcon" />
                <input v-model="modQuery" :class="$style.searchInput" placeholder="Search mods or essences…" data-craft-mod-search>
                <button v-for="f in FILTERS" :key="f.value" class="w-chip" :class="[$style.inChip, { on: filter === f.value }]" :data-craft-filter="f.value" @click="filter = f.value">{{ f.label }}</button>
                <!-- While a currency is held, only what it touches shows (Guy, 16 Dec) -->
                <button v-if="focusKeys && action" class="w-chip" :class="[$style.inChip, { on: focusOn }]" :aria-pressed="focusOn" :title="focusOn ? 'Showing only what it touches: click to show every list' : 'Click to show only what it touches'" data-craft-focus @click="showAll = !showAll"><i class="fas fa-crosshairs" /> {{ shortName(action) }}</button>
              </div>
              <!-- Where the mod data comes from, on hover only (Guy, 19 Dec) -->
              <i v-if="dataSource" :class="[$style.help, $style.dataInfo]" :title="`Data: ${dataSource}`" data-craft-data-source>i</i>
          </div>

          <!-- One stacked list: Implicits, Prefixes, Suffixes, Socketed. Each source of mods folds; the held currency lights what it touches. -->
          <template v-if="showMods">

            <!-- Implicits: the base's lines, its corruption, and what a Vaal Orb can do -->
            <!-- Nothing to show: one quiet line that doesn't fold (Guy, 19 Dec). -->
            <div v-if="inFocus('imp') && implicitsEmpty && !isLit('imp')" :class="[$style.side, $style.emptySide]" data-craft-implicits data-craft-implicits-none>
              <div :class="$style.sideHead"><span>Implicits</span><span class="w-faint">none</span></div>
            </div>
            <div v-else-if="inFocus('imp')" :class="[$style.side, isShut('imp') && $style.shut, isLit('imp') && $style.lit]" data-craft-implicits>
              <div :class="$style.sideHead" data-craft-fold @click="flip('imp')"><span><span :class="$style.fold"><WFoldCaret :open="!isShut('imp')" /></span>Implicits</span><span :class="$style.use">{{ implicitCount }}</span></div>
              <div v-if="implicitOn.length" :class="$style.implicitLines" data-craft-implicit-on>
                <span v-for="(l, j) in implicitOn" :key="j" class="block"><CraftText :text="l" /></span>
              </div>
              <section v-if="enchants.length && !item.corrupted && !corruptHeld && !stacked" :class="[$style.group, isShut('imp|ench') && $style.shut]" style="--row-cols: auto minmax(0, 1fr)" data-craft-enchants>
                <div :class="$style.groupHead" style="--tone: var(--w-mod-corrupted)" data-craft-fold @click="flip('imp|ench')"><span :class="$style.fold"><WFoldCaret :open="!isShut('imp|ench')" /></span><b>Corruption enchantments</b><span :class="$style.count">{{ enchants.length }}</span><span :class="$style.headNote">from a Vaal Orb · each {{ pct(1 / enchants.length) }}</span></div>
                <div v-for="e in enchants" :key="e" :class="$style.row" data-craft-enchant>
                  <span :class="[$style.badge, $style.chip]" style="--tone: var(--w-mod-corrupted)">Vaal</span>
                  <span :class="$style.rowText"><CraftText :text="e" /></span>
                </div>
              </section>
            </div>

            <!-- Prefixes and suffixes, side by side when there's room -->
            <div v-if="item.rarity !== 'unique'" :class="$style.sides">
              <div v-for="side in SIDES.filter(sideInFocus)" :key="side" :class="[$style.side, isShut(`side|${side}`) && $style.shut, sideFull(side) && $style.sideFull]" :data-craft-side="side">
                <div :class="$style.sideHead" data-craft-fold @click="flip(`side|${side}`)"><span><span :class="$style.fold"><WFoldCaret :open="!isShut(`side|${side}`)" /></span>{{ side === 'prefix' ? 'Prefixes' : 'Suffixes' }}</span><span v-if="listOf(side).length" :class="$style.listNote" class="w-dim" data-craft-list-note><span v-if="!pool?.weighted && !hasChances(outcome)" :class="[$style.chip, $style.badge]" style="--tone: var(--w-text-dim)" title="No spawn weights are known for this kind of item, so Craft can't say how likely each mod is. Every mod that fits can still roll." data-craft-odds-unknown>odds unknown</span><template v-else>{{ hasChances(outcome) ? `chance per ${shortName(action!)}` : 'share of the pool' }} <i v-if="!hasChances(outcome)" :class="$style.help" title="Each mod's spawn weight against every mod this item can roll. Open a row for its tiers; click a tier to add it while the item has room." @click.stop>?</i></template></span><span v-if="sideChance[side]" :class="$style.chance" :data-craft-side-chance="side">{{ pct(sideChance[side]!) }}</span><span :class="[$style.pips, sideFull(side) && $style.pipsFull]" :title="`${side === 'prefix' ? 'Prefixes' : 'Suffixes'} ${sideUse[side]}`" :data-craft-side-use="sideUse[side]"><i v-if="sideFull(side)" class="fas fa-lock" :class="$style.sideLock" /><b v-for="n in sidePips.find(x => x.side === side)!.limit" :key="n" :class="n > sidePips.find(x => x.side === side)!.used && $style.pipEmpty" /></span></div>
                <!-- One list per side (Guy, 16 Dec): the item's mods green in place, a lock where a mod can't roll now, essence-only mods in purple -->
                <section v-if="listOf(side).length" :class="[$style.group, isShut(`m|${side}`) && $style.shut, isLit(`m|${side}`) && $style.lit]" :style="{ '--row-cols': layoutCols(layouts[side]) }" data-craft-list :data-craft-group="side" :data-craft-cols="layoutCols(layouts[side])">
                  <div
                    v-for="r in listOf(side)" :key="r.key"
                    v-memo="[r, flash === r.key, !!open[r.key], free[side], clashOn.includes(r.key), lockOf(r), layoutCols(layouts[side])]"
                    :class="[$style.rowWrap, flash === r.key && $style.flash, clashOn.includes(r.key) && $style.clash]"
                    :data-craft-clash="clashOn.includes(r.key) ? '' : undefined"
                    :data-craft-key="r.key">
                    <div
                      :class="[$style.row, { [$style.onRow]: r.state === 'on', [$style.lockRow]: !!lockOf(r), [$style.pickRow]: r.state === 'special' || addable(r) }]"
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
                        :class="[$style.badge, $style.chip, $style.essTag]"
                        style="--tone: #c98bff"
                        :data-craft-row-essence="r.badge === 'Alloy' ? 'Alloy' : 'Essence'"
                        :aria-label="r.badge === 'Alloy' ? 'Alloy' : 'Essence'"><WIcon :item="essenceOf(r)!" size="sm" fallback="fas fa-flask" title="" /></span>
                      <!-- The item's own mods keep their green tier box; the rest show their tiers as quiet text, T kept (Guy, 19 Dec). -->
                      <span v-else-if="r.state === 'on'" :class="[$style.badge, $style.chip]" style="--tone: var(--w-up)">{{ r.badge.replace(/^On item /, '') || 'On item' }}</span>
                      <span v-else :class="[$style.badge, $style.tierText]" data-craft-tier-text>{{ r.range || r.badge }}</span>
                      </template>
                      <span :class="$style.rowText">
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
                        :class="[$style.onNote, removable(r) && $style.canRemove]"
                        :title="removable(r) ? 'Click to remove it from the item' : r.onMod?.fractured ? 'Fractured: it stays on the item' : undefined"
                        data-craft-on-note
                        :data-craft-remove="removable(r) ? '' : undefined"
                        @click="removable(r) && removeRowMod(r, $event)"><span :class="$style.onWord">on item</span><span v-if="removable(r)" :class="$style.rmWord"><i class="fas fa-xmark" /> remove</span></span>
                      <!-- Why it can't roll (Guy, 19 Dec, pick A): a full side fades its rows and keeps their odds;
                           a mod group on the item is a link, a too-low item level its level, a too-high grade the grade. -->
                      <span v-else-if="lockOf(r) && markOf(r) !== 'full'" :class="$style.lock" :title="lockOf(r)!" data-craft-lock :data-craft-lock-kind="markOf(r)">
                        <i v-if="markOf(r) === 'group'" class="fas fa-link" />
                        <template v-else-if="markOf(r) === 'level'">ilvl {{ r.needLevel }}</template>
                        <span v-else-if="markOf(r) === 'grade' && heldGrade" :class="$style.gradeWord">{{ heldGrade }}</span>
                        <i v-else class="fas fa-lock" />
                      </span>
                      <span
                        v-else-if="markOf(r) === 'full'"
                        class="w-num" :class="[$style.chance, $style.share, $style.faded]"
                        :title="`${lockOf(r)}${r.open ? `\nOnce one is removed: ${pct(r.open)} of the pool` : ''}`"
                        data-craft-full-odds><span v-if="r.open" :class="$style.shareBar" :style="{ width: shareWidth(side, r.open) }" /><span>{{ r.open ? pct(r.open) : r.unknown && layouts[side].odds ? '–' : '' }}</span></span>
                      <span v-else class="w-num" :class="[$style.chance, $style.share]" :title="r.unknown ? 'Odds unknown: no weights for this kind of item' : undefined" :data-craft-unknown="r.unknown ? '' : undefined"><span v-if="r.chance" :class="$style.shareBar" :style="{ width: shareWidth(side, r.chance) }" /><span>{{ r.chance ? pct(r.chance) : r.unknown && layouts[side].odds ? '–' : '' }}</span></span>
                    </div>
                    <div v-if="open[r.key]" :class="$style.tiers" data-craft-tiers>
                      <div
                        v-for="t in r.tiers" :key="t.tier"
                        :class="[$style.tier, { [$style.tierOn]: t.onItem, [$style.dimRow]: t.tooHigh || t.belowGrade, [$style.addTier]: tierAddable(r, t) }]"
                        :title="tierAddable(r, t) ? 'Click to add this tier to the item' : undefined"
                        data-craft-tier
                        :data-craft-tier-add="tierAddable(r, t) ? '' : undefined"
                        @click="tierAddable(r, t) && addMod(t.mod)">
                        <span class="w-num">T{{ t.tier }}</span>
                        <span class="w-num w-dim">lvl {{ t.level }}</span>
                        <span :class="$style.wrap"><CraftText :text="t.text.replace(/\n/g, ' / ')" /></span>
                        <span :class="t.chance ? $style.barCell : undefined"><span v-if="t.chance" :class="$style.fill" :style="{ width: barWidth(r, t.chance) }" /></span>
                        <span v-if="t.onItem" :class="[$style.chip, $style.badge, removable(r) && $style.canRemove]" style="--tone: var(--w-up)" :title="removable(r) ? 'Click to remove it from the item' : undefined" :data-craft-remove="removable(r) ? '' : undefined" @click="removable(r) && removeRowMod(r, $event)"><span :class="$style.onWord">on item</span><span v-if="removable(r)" :class="$style.rmWord"><i class="fas fa-xmark" /> remove</span></span>
                        <span v-else-if="t.tooHigh" :class="[$style.chip, $style.badge]">too high</span>
                        <span v-else-if="t.belowGrade" :class="[$style.chip, $style.badge]">below</span>
                        <span v-else class="w-num" :class="$style.chance">{{ t.chance != null ? pct(t.chance) : '' }}</span>
                      </div>
                    </div>
                  </div>
                </section>

                <template v-if="filter === 'all'">
                  <!-- PoE 2: the desecrated mods a bone can add -->
                  <section v-if="bones[side].length && inFocus(`b|${side}`)" :class="[$style.group, $style.noCaret, isShut(`b|${side}`) && $style.shut, isLit(`b|${side}`) && $style.lit]" :data-craft-bones="side">
                    <div :class="$style.groupHead" style="--tone: var(--w-mod-desecrated)" data-craft-fold @click="flip(`b|${side}`)"><span :class="$style.fold"><WFoldCaret :open="!isShut(`b|${side}`)" /></span><b>Desecrated</b><span :class="$style.count">{{ bones[side].length }}</span><span :class="$style.headNote">chance to be shown <i :class="$style.help" title="The Well shows three of these, and the item's own mods (Normal) unless an omen names a lord. Keep one. Odds unpublished: each as likely." @click.stop>?</i></span></div>
                    <div
                      v-for="r in bones[side]" :key="r.key"
                      :class="[$style.row, { [$style.dimRow]: r.state === 'blocked', [$style.pickRow]: addable(r) }]"
                      :title="addable(r) ? 'Click to add it to the item' : undefined"
                      data-craft-bone
                      @click="addable(r) && addMod(r.mod!, { desecrated: true })">
                      <span :class="[$style.badge, $style.chip]" :style="{ '--tone': r.badge === 'Normal' ? NORMAL_TONE : lordColourOf(r.lord) }">{{ r.badge }}</span>
                      <span :class="$style.rowText"><span v-for="(t, j) in r.text.split('\n')" :key="j" class="block"><CraftModLine :text="t" /></span><span v-if="r.why" class="block w-dim" :class="$style.small">{{ r.why }}</span></span>
                      <span class="w-num" :class="[$style.chance, r.chance && $style.pill]">{{ r.chance ? pct(r.chance) : '' }}</span>
                    </div>
                  </section>

                  <!-- PoE 2: the mods a rune unlocks (Soul, Decay ...), with the rune that does it -->
                  <section v-for="ps in pools[side].filter(x => inFocus(`p|${side}|${x.pool}`))" :key="ps.pool" :class="[$style.group, !ps.rows.some(r => r.tiers.length > 1) && $style.noCaret, isShut(`p|${side}|${ps.pool}`) && $style.shut, isLit(`p|${side}|${ps.pool}`) && $style.lit]" :data-craft-pool="ps.pool">
                    <div :class="$style.groupHead" style="--tone: #8fd8ff" data-craft-fold @click="flip(`p|${side}|${ps.pool}`)">
                      <span :class="$style.fold"><WFoldCaret :open="!isShut(`p|${side}|${ps.pool}`)" /></span><b>{{ ps.pool }}</b><span :class="$style.count">{{ ps.rows.length }}</span>
                      <span :class="$style.headNote">{{ poolNote(ps.pool) }} <i :class="$style.help" :title="poolHelp(ps.pool)" @click.stop>?</i></span>
                    </div>
                    <div v-for="r in ps.rows" :key="r.key" :class="[$style.rowWrap, flash === r.key && $style.flash]" :data-craft-key="r.key">
                      <div
                        :class="[$style.row, { [$style.dimRow]: r.state === 'blocked', [$style.pickRow]: addable(r) || r.tiers.length > 1 }]"
                        data-craft-pool-row
                        @mouseenter="hover = r.state === 'can' ? r : null"
                        @mouseleave="hover = null"
                        @click="rowClick(r)">
                        <span v-if="ps.rows.some(x => x.tiers.length > 1)"><WFoldCaret v-if="r.tiers.length > 1" :open="!!open[r.key]" /></span>
                        <span :class="[$style.badge, $style.chip]" style="--tone: #8fd8ff">{{ r.badge }}</span>
                        <span :class="$style.rowText">
                          <span v-for="(t, j) in r.text.split('\n')" :key="j" class="block"><CraftModLine :text="t" /></span>
                          <span v-if="r.why" class="block w-dim" :class="$style.small">{{ r.why }}</span>
                          <span v-if="poolRune(ps.pool)" v-item-tip="{ name: poolRune(ps.pool)! }" :class="[$style.chip, $style.badge, $style.runeChip]" style="--tone: #8fd8ff" data-craft-pool-rune><WIcon :item="poolRune(ps.pool)!" size="sm" fallback="fas fa-gem" title="" /> Needs {{ poolRune(ps.pool) }}</span>
                        </span>
                        <span class="w-num" :class="[$style.chance, r.chance && $style.pill]">{{ r.chance ? pct(r.chance) : '' }}</span>
                      </div>
                      <div v-if="open[r.key]" :class="$style.tiers" data-craft-tiers>
                        <div
                          v-for="t in r.tiers" :key="t.tier"
                          :class="[$style.tier, { [$style.tierOn]: t.onItem, [$style.dimRow]: t.tooHigh, [$style.addTier]: tierAddable(r, t) }]"
                          data-craft-tier
                          @click="tierAddable(r, t) && addMod(t.mod)">
                          <span class="w-num">T{{ t.tier }}</span>
                          <span class="w-num w-dim">lvl {{ t.level }}</span>
                          <span :class="$style.wrap"><CraftText :text="t.text.replace(/\n/g, ' / ')" /></span>
                          <span />
                          <span v-if="t.onItem" :class="[$style.chip, $style.badge, removable(r) && $style.canRemove]" style="--tone: var(--w-gold, #d9b25a)" :title="removable(r) ? 'Click to remove it from the item' : undefined" :data-craft-remove="removable(r) ? '' : undefined" @click="removable(r) && removeRowMod(r, $event)"><span :class="$style.onWord">on item</span><span v-if="removable(r)" :class="$style.rmWord"><i class="fas fa-xmark" /> remove</span></span>
                          <span v-else-if="t.tooHigh" :class="[$style.chip, $style.badge]">too high</span>
                          <span v-else class="w-num" :class="$style.chance">{{ t.chance != null ? pct(t.chance) : '' }}</span>
                        </div>
                      </div>
                    </div>
                  </section>

                  <!-- PoE 2: the Bloodforged suffixes a Bloodmark becomes -->
                  <section v-if="side === 'suffix' && bloodRows.length && inFocus('x|suffix|blood')" :class="[$style.group, $style.noCaret, isShut('x|suffix|blood') && $style.shut, isLit('x|suffix|blood') && $style.lit]" data-craft-blood-list>
                    <div :class="$style.groupHead" style="--tone: #d0605a" data-craft-fold @click="flip('x|suffix|blood')"><span :class="$style.fold"><WFoldCaret :open="!isShut('x|suffix|blood')" /></span><b>Bloodforged</b><span :class="$style.count">{{ bloodRows.length }}</span><span :class="$style.headNote">{{ heldVial ? `from ${heldVial}, each as likely` : 'from a Bloodmark at the Reforging Bench' }}</span></div>
                    <div
                      v-for="b in bloodRows" :key="b.text"
                      :class="[$style.row, { [$style.dimRow]: heldVial && !b.vials.includes(heldVial), [$style.pickRow]: free.suffix > 0 && !item.corrupted }]"
                      :title="free.suffix > 0 && !item.corrupted ? 'Click to add it to the item (fractured, as the bench makes it)' : undefined"
                      data-craft-blood
                      @click="free.suffix > 0 && !item.corrupted && addBlood(b.text)">
                      <span :class="$style.vials"><span v-for="v in b.vials" :key="v" v-item-tip="{ name: v }" :class="$style.vial" :data-craft-vial="v"><WIcon :item="v" size="sm" fallback="fas fa-tint" title="" /></span></span>
                      <span :class="$style.rowText"><span v-for="(t, j) in b.text.split('\n')" :key="j" class="block"><CraftText :text="t" /></span></span>
                      <span class="w-num" :class="[$style.chance, heldVial && b.vials.includes(heldVial) && $style.pill]">{{ heldVial && b.vials.includes(heldVial) ? pct(1 / bloodRows.filter(x => x.vials.includes(heldVial!)).length) : '' }}</span>
                    </div>
                  </section>
                </template>
                <div v-if="!listOf(side).length" class="w-dim" :class="$style.small">Nothing here with this filter.</div>
              </div>
            </div>

          </template>
          <!-- Divine Orb: each number's place in its range, and what a reroll does to the totals -->
          <template v-if="showRolls">
            <table v-if="divineStats.length" :class="$style.divine" data-craft-divine>
              <thead><tr><th /><th>Now</th><th>Worst</th><th>Typical</th><th>Best</th><th>Upgrade chance <i :class="$style.help" title="Chance one Divine raises this above what it is now. Worst and best: every number at its low or high end; typical: the middle of 600 Divines.">?</i></th></tr></thead>
              <tbody>
                <tr v-for="s in divineStats" :key="s.key">
                  <td>{{ s.label }}</td>
                  <td class="w-num"><b>{{ fmt(s.key, s.now) }}</b></td>
                  <td class="w-num w-down">{{ fmt(s.key, s.worst) }}</td>
                  <td class="w-num">{{ fmt(s.key, s.typical) }}</td>
                  <td class="w-num w-up">{{ fmt(s.key, s.best) }}</td>
                  <td class="w-num" :class="s.beat >= 0.5 ? 'w-up' : s.beat < 0.2 ? 'w-down' : ''">{{ pct(s.beat) }}</td>
                </tr>
              </tbody>
            </table>
            <section :class="[$style.group, shut.rolls && $style.shut]">
              <div :class="$style.groupHead" style="--tone: var(--w-accent)" data-craft-fold @click="flip('rolls')"><span :class="$style.fold"><WFoldCaret :open="!shut['rolls']" /></span><b>Each number in its range</b><span :class="$style.count">{{ rolls.length }}</span></div>
              <div v-for="r in rolls" :key="r.key" :class="$style.roll" data-craft-roll>
                <span v-if="r.unique" />
                <span v-else :class="[$style.badge, $style.chip]" :style="{ '--tone': r.gen === 'prefix' ? '#c9a45a' : '#7fb0c9' }">{{ r.gen === 'prefix' ? 'P' : 'S' }}{{ r.tier ? ` T${r.tier}` : '' }}</span>
                <span :class="$style.rowText"><CraftText :text="r.text" /></span>
                <span :class="$style.rollBars">
                  <span v-for="(v, j) in r.values" :key="j" :class="$style.rollBar">
                    <span :class="$style.track"><span :class="$style.mark" :style="{ left: `${rollPlace(v) * 100}%`, background: placeColour(rollPlace(v)) }" /></span>
                    <span class="w-num">{{ v.now }}</span>
                  </span>
                </span>
              </div>
              <div v-if="!rolls.length" class="w-dim" :class="$style.small">No numbers a Divine Orb can change.</div>
            </section>
          </template>
          <template v-if="showMods">
            <!-- PoE 2: what the sockets can hold -->
            <div v-if="game === 'poe2' && item.sockets && !focusOn" :class="[$style.side, isShut('sock') && $style.shut]" data-craft-socketed>
              <div :class="$style.sideHead" data-craft-fold @click="flip('sock')"><span><span :class="$style.fold"><WFoldCaret :open="!isShut('sock')" /></span>Socketed</span><span :class="$style.use">{{ item.sockets - freeRuneSockets }}/{{ item.sockets }}</span></div>
              <div class="w-dim" :class="$style.small">{{ runeHead }}</div>
              <section v-for="g in runeGroups" :key="g.id" :class="[$style.group, isShut(`r|${g.id}`) && $style.shut]" :data-craft-rune-group="g.id">
                <div :class="$style.groupHead" style="--tone: #8fd8ff" data-craft-fold @click="flip(`r|${g.id}`)"><span :class="$style.fold"><WFoldCaret :open="!isShut(`r|${g.id}`)" /></span><b>{{ g.title }}</b><span :class="$style.count">{{ g.runes.length }}</span><span v-if="g.sub" :class="$style.headNote">{{ g.sub }}</span></div>
                <div :class="$style.runeGrid">
                <div
                  v-for="r in g.runes" :key="r.name"
                  :class="$style.runeRow"
                  data-craft-rune
                  @mouseenter="hoverRune = r"
                  @mouseleave="hoverRune = null">
                  <WIcon :item="r.name" size="md" fallback="fas fa-gem" title="" />
                  <span v-item-tip="{ name: r.name }" class="w-trunc">{{ r.name }}</span>
                  <span :class="$style.wrap">
                    <span v-for="(l, j) in r.lines" :key="j" class="block"><CraftText :text="l" /></span>
                    <span v-if="runeNote(r)" class="block w-accent" :class="$style.small">{{ runeNote(r) }}</span>
                  </span>
                  <button class="w-btn" :disabled="!freeRuneSockets || item.corrupted" data-craft-socket @click="putRune(r)">Socket it</button>
                </div>
                </div>
              </section>
            </div>
          </template>
          <!-- A unique in one view (Guy, 20 Dec, pick A): Implicits, Rolls, Socketed, then what corrupting it can do
               (hidden while a corrupting orb is held: its own list shows under it). -->
          <div v-if="stacked && corruptBlocks.length && !corruptHeld" :class="[$style.side, isShut('vaal') && $style.shut]" data-craft-unique-vaal>
            <div :class="$style.sideHead" data-craft-fold @click="flip('vaal')"><span><span :class="$style.fold"><WFoldCaret :open="!isShut('vaal')" /></span>Corruption</span><span :class="$style.use">{{ item.corrupted ? 'Corrupted' : '' }}</span></div>
            <div v-if="!corruptBlocks.some(b => b.outcomes.length)" class="w-dim" :class="$style.small" data-craft-vaal-none>{{ corruptBlocks[0].note }}</div>
            <section v-for="b in corruptBlocks.filter(x => x.outcomes.length)" :key="b.id" :class="[$style.group, isShut(`vc|${b.id}`) && $style.shut]" :data-craft-vaal-block="b.id">
              <div :class="$style.groupHead" style="--tone: var(--w-mod-corrupted)" data-craft-fold @click="flip(`vc|${b.id}`)">
                <span :class="$style.fold"><WFoldCaret :open="!isShut(`vc|${b.id}`)" /></span>
                <span v-item-tip="{ name: b.currency }" :class="$style.vaalHead"><WIcon :item="b.currency" size="sm" fallback="fas fa-circle" title="" /><b>{{ b.currency }}</b></span>
                <span :class="$style.count">{{ b.outcomes.length }}</span>
                <span :class="$style.headNote">{{ b.note }}</span>
              </div>
              <div v-for="o in b.outcomes" :key="o.id" :class="$style.rowWrap" :data-craft-vaal-outcome="o.id">
                <div :class="$style.row" @click="o.list && toggle(`vu|${b.id}|${o.id}`)">
                  <span><WFoldCaret v-if="o.list" :open="!!open[`vu|${b.id}|${o.id}`]" /></span>
                  <span :class="[$style.badge, $style.chip]" style="--tone: var(--w-mod-corrupted)">{{ OUTCOME_WORD[o.id] ?? b.badge }}</span>
                  <span :class="$style.rowText">{{ o.label }}<span v-if="o.list" class="w-dim" :class="$style.small"> {{ o.list.length }} · each {{ pct(1 / o.list.length) }}</span></span>
                  <span />
                </div>
                <div v-if="o.list && open[`vu|${b.id}|${o.id}`]" :class="$style.tiers" data-craft-vaal-list>
                  <div v-for="e in o.list" :key="e" :class="$style.tier"><span /><span /><span :class="$style.wrap"><CraftText :text="e" /></span><span /><span /></div>
                </div>
              </div>
            </section>
          </div>
          <CraftHeld v-if="held && action" :name="action.name" />
          <Teleport to="body">
            <div v-if="fx" :key="fx.key" :class="$style.slam" :style="{ left: `${fx.x}px`, top: `${fx.y}px` }">
              <WIcon :item="fx.name" size="lg" fallback="fas fa-coins" title="" />
            </div>
            <div v-if="menu" :class="$style.menu" :style="{ left: `${menu.x}px`, top: `${menu.y}px` }" data-craft-menu @click.stop @contextmenu.prevent.stop>
              <div :class="$style.menuHead"><CraftText :text="menu.mod.lines.map(cleanLine).join(' / ')" /></div>
              <button :class="$style.menuItem" data-craft-menu-remove @click="editMod('remove')">Remove it</button>
              <button :class="$style.menuItem" data-craft-menu-fracture @click="editMod('fracture')">{{ menu.mod.fractured ? 'Unfracture it' : 'Fracture it (keeps it through rerolls)' }}</button>
              <button :class="$style.menuItem" data-craft-menu-reroll @click="editMod('reroll')">Reroll its numbers</button>
              <button :class="$style.menuItem" @click="editMod('max')">Best roll of its tier</button>
              <div v-if="menu.tiers.length > 1" :class="$style.menuTiers">
                <span class="w-dim" :class="$style.small">Tier:</span>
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

<script lang="ts">
import { reactive } from 'vue'
const foldState = reactive<Record<string, boolean>>({})
</script>

<script setup lang="ts">
import { takeMouseNav } from '../ui/mouse-nav'
import { computed, defineAsyncComponent, shallowRef, ref, watch, nextTick, onMounted, onBeforeUnmount } from 'vue'
import { parseClipboard } from '@/parser'
import { isPoe2Data, ITEMS_ITERATOR } from '@/assets/data'
import { dataFileUrl } from '@/web/woke/app/live-data'
import { WPanel, WEmpty, WIcon, WKbd, WPrice, WTabs, WInfo, vItemTip } from '../ui'
import WFoldCaret from '../ui/WFoldCaret.vue'
import { usePrice } from '../shared/price'
import type { CraftWidget } from './widget'
import type { CraftPress } from './early'
import { ModPool, loadCraftModFile, sidesOf, template, familyParts, type CraftGame, type CraftMod, type CraftModFile, type EssenceMod, type Gen } from './pool'
import { matchMods, poe1KindOf, readCraftItem, gameClassOf, enchantLines, stillFractured, type KindOf } from './item'
import { upgradeOf, type SpecialData } from './special'
import { emotionAdds, essenceOutcome, outcomeOf, slotsOf, type Outcome } from './engine'
import { actionsFor, omensFor, omensOf, actionFamily, essenceActionFor, type CraftAction } from './actions'
import { keptMods } from './metamods'
import { anointStep, press as pressOrb, reforge, markLabel, type ForgeData, rerolled, rolledMod, pressEssence, freeOf, wellChoices, isNormalChoice, drawReveal, reveal, socket, freeSockets, simItemOf, lordOf, corruptOutcomes, corruptShape, secondEnchants, transformLine, type SimItem, type Step } from './sim'
import { modRows, boneRows, poolRows, essencesForRow, essenceRowOpen, type ModRow, type RowState, type TierRow, hasChances, listLayout, layoutCols } from './rows'
import { weaponBaseOf, weaponWith, implicitLines, cleanLine, type WeaponBase } from './weapon'
import { defenceBaseOf, defenceWith, type DefenceBase } from './defence'
import { rollRows, rollPlace, divineOutcome, lineTotals } from './divine'
import type { ItemMod } from './item'
import type { Rune, RuneGroup } from './poe2/runes'
import { craftOnly } from './rune-craft-only'
import CraftItemCard, { type CardPreview } from './CraftItemCard.vue'
import CraftText from './CraftText.vue'
import CraftModLine from './CraftModLine.vue'
import CraftSetup from './CraftSetup.vue'
import CraftScratch from './CraftScratch.vue'
import CraftEssenceGrid from './CraftEssenceGrid.vue'
import CraftAnoint from './CraftAnoint.vue'
import { ANOINT_CLASS, anointLines, anointRefusal, type AnointRecipe } from './anoint'
import { recipeCost } from '../search/lookups/anoint-list'
import type { EmotionFile, EmotionRow } from './poe2/emotions'
import { craftBases, baseCopy, carryMods, withRarity, poe1StatsOf, poe2StatsOf, type CraftBase, type StatsOf } from './setup'
import type { Rarity } from './item'
import CraftHeld, { lastMouse, trackMouse } from './CraftHeld.vue'
import { setRoll as setRollLine, rollDragBusy } from './rolls'

const props = defineProps<{ config: CraftWidget, press: CraftPress | null }>()
const emit = defineEmits<{ close: [] }>()

const SIDES: Gen[] = ['prefix', 'suffix']
// Big by default: most of the screen, up to 110rem on a wide one.
const WIDTH = 'min(calc(94vw / var(--w-ui-scale, 1)), 100rem)'
const game: CraftGame = isPoe2Data() ? 'poe2' : 'poe1'
const ACTIONS = actionsFor(game)
const OMENS = omensFor(game)
const FILTERS: Array<{ value: 'all' | RowState, label: string }> = [
  { value: 'all', label: 'All' }, { value: 'on', label: 'On item' }, { value: 'can', label: 'Can roll' }, { value: 'blocked', label: 'Locked' }, { value: 'special', label: 'Essence only' }
]
const LORDS: Record<string, string> = { Ulaman: '#7fd0ff', Amanamu: '#ff8a6a', Kurgal: '#c58bff' }

type Tab = 'mods' | 'rolls'

const file = shallowRef<CraftModFile | null>(null)
const loadError = shallowRef(false)
const notCraftable = shallowRef<string | null>(null)
const pool = shallowRef<ModPool | null>(null)
const copy = shallowRef('')
const steps = shallowRef<Step[]>([])
const pos = shallowRef(0)
const fresh = shallowRef(false)
const tick = shallowRef(0)
const essence = shallowRef<EssenceMod | null>(null)
const tab = shallowRef<Tab>('mods')
const filter = shallowRef<'all' | RowState>('all')
const open = ref<Record<string, boolean>>({})
// Folded sections, by key; kept while the app runs.
const shut = foldState
// The extra sources (essences, bones, rune pools, Bloodforged, enchantments) start folded.
const foldedFirst = (k: string) => /^(?:x\||b\||p\||imp\|ench$|log$|r\|craftonly$)/.test(k)
const isShut = (k: string) => shut[k] ?? foldedFirst(k)
function flip (k: string) { shut[k] = !isShut(k) }
const hover = shallowRef<ModRow | null>(null)
const hoverRune = shallowRef<Rune | null>(null)
// The Well's three; rolls: how many times they were drawn (2 = the game's one Abyssal Echoes reroll; more is just for fun).
const well = shallowRef<{ at: number, opts: CraftMod[], rolls: number } | null>(null)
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
const weaponBase = shallowRef<WeaponBase | null>(null)
const defenceBase = shallowRef<DefenceBase | null>(null)
let kindOf: KindOf | null = null

const modLines = (i: SimItem) => i.mods.filter(m => !m.unrevealed).flatMap(m => m.lines.map(cleanLine))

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

// What a base brings beyond its mods: its mod list, its copy (implicits) and
// its weapon or defence numbers. By base, so undo across a base change gets them back.
interface BaseCtx { pool: ModPool, copy: string, weapon: WeaponBase | null, defence: DefenceBase | null, itemClass: string }
const ctxs = new Map<string, BaseCtx>()
let extrasClass = ''
// The copy last pressed: Alt + C on it again carries on, even after a base change.
let lastPress = ''
function applyCtx (c: BaseCtx) {
  pool.value = c.pool
  copy.value = c.copy
  weaponBase.value = c.weapon
  defenceBase.value = c.defence
  if (game === 'poe2' && c.itemClass !== extrasClass) { extrasClass = c.itemClass; runes.value = []; enchants.value = []; loadPoe2Extras(c.itemClass) }
}

async function read (p: CraftPress) {
  // The same item again (Alt + C after closing): carry on where it was left.
  if (p.clipboard === lastPress && steps.value.length) return
  loadError.value = false
  notCraftable.value = null
  if (!await load() || !file.value || !kindOf) return
  const parsed = parseClipboard(p.clipboard).unwrapOr(null)
  if (!parsed) {
    steps.value = []
    notCraftable.value = "Couldn't read that item."
    return
  }
  if (parsed.isUnidentified) {
    steps.value = []
    notCraftable.value = 'Identify it first: Craft needs its modifiers.'
    return
  }
  const raw = readCraftItem(game, p.clipboard, parsed, file.value, kindOf)
  // A unique has no mod list (its mods are its own): Divine, Vaal and the like still work.
  if (!raw.kind && raw.rarity !== 'unique') {
    steps.value = []
    notCraftable.value = `No mod list for ${raw.itemClass || 'that item'} yet.`
    return
  }
  const pl = new ModPool(game, raw.kind ?? '', file.value)
  const start = simItemOf(matchMods(raw, pl), game === 'poe2' ? parsed.runeSockets ?? 0 : 0, parsed.runeMods ?? [])
  // Its anoint (PoE 2: instilled notable), both games.
  const anointed = ANOINT_CLASS.test(raw.itemClass) ? anointLines(p.clipboard) : []
  if (anointed.length) start.anoints = anointed
  // A corrupted copy's enchantments: two make it twice corrupted.
  if (game === 'poe2' && raw.corrupted) {
    const [e1, e2] = enchantLines(p.clipboard)
    start.enchant = e1 ?? null
    start.enchant2 = e2 ?? null
  }
  const weapon = weaponBaseOf(p.clipboard, [...modLines(start), ...start.runeLines])
  const defence = weapon ? null : defenceBaseOf(p.clipboard, [...modLines(start), ...start.runeLines], implicitLines(p.clipboard))
  ctxs.clear()
  extrasClass = ''
  ctxs.set(start.base, { pool: pl, copy: p.clipboard, weapon, defence, itemClass: raw.itemClass })
  begin(start, 'Your item', 'The item as you copied it')
  lastPress = p.clipboard
}

// A new first step: the hovered item, or a base started from scratch.
function begin (start: SimItem, label: string, note: string) {
  applyCtx(ctxs.get(start.base)!)
  steps.value = [{ item: start, label, note, odds: '' }]
  pos.value = 0
  fresh.value = false
  essence.value = null
  well.value = null
  open.value = {}
  // A unique shows everything in one view; a rare opens on its mods.
  tab.value = 'mods'
  held.value = false
  menu.value = null
}

// The item setup (Guy, 16 Dec)
// Each base's level, weapon numbers and implicits, for the base list and a
// base started from scratch (PoE 1: the tooltip files; PoE 2: base-drops.json).
const statsOf = shallowRef<StatsOf | undefined>(undefined)
async function loadStats () {
  try {
    if (game === 'poe2') {
      statsOf.value = poe2StatsOf(await (await fetch(dataFileUrl('poe2/base-drops.json'))).json())
    } else {
      const [b, e] = await Promise.all(['tips/bases.json', 'tips/base-extras.json'].map(async f => await (await fetch(dataFileUrl(f))).json()))
      statsOf.value = poe1StatsOf(b, e)
    }
  } catch { statsOf.value = () => undefined }
}
const bases = computed<CraftBase[]>(() => file.value && statsOf.value ? craftBases(game, ITEMS_ITERATOR('"craftable"'), file.value, statsOf.value) : [])
/** A white item of this base, read from a made-up copy like any hovered one. */
function readBase (b: CraftBase, itemLevel: number): SimItem | null {
  if (!file.value || !kindOf) return null
  const text = baseCopy(b, itemLevel)
  const parsed = parseClipboard(text).unwrapOr(null)
  if (!parsed) return null
  const raw = readCraftItem(game, text, parsed, file.value, kindOf)
  if (!raw.kind) return null
  if (!ctxs.has(b.name)) {
    const weapon = weaponBaseOf(text, [])
    ctxs.set(b.name, { pool: new ModPool(game, raw.kind, file.value), copy: text, weapon, defence: weapon ? null : defenceBaseOf(text, [], implicitLines(text)), itemClass: raw.itemClass })
  }
  return simItemOf(matchMods(raw, ctxs.get(b.name)!.pool), 0, [])
}
const modText = (m: ItemMod) => m.lines.map(cleanLine).join(' / ')
function remember (b: string, level: number) {
  props.config.lastBase = b
  props.config.lastLevel = level
}
async function startFrom (b: CraftBase, level: number) {
  if (!await load()) return
  ctxs.clear()
  extrasClass = ''
  const start = readBase(b, level)
  if (!start) { notCraftable.value = `No mod list for ${b.name} yet.`; return }
  copy.value = ''
  lastPress = ''
  remember(b.name, level)
  const c = ctxs.get(b.name)
  if ((c?.weapon || c?.defence) && !start.quality) start.quality = CRAFT_QUALITY
  begin(start, 'New', `A white ${b.name}, item level ${level}${start.quality ? `, quality ${start.quality}%` : ''}`)
}
function setBase (b: CraftBase) {
  const i = item.value
  if (!i || b.name === i.base) return
  const white = readBase(b, i.itemLevel)
  if (!white) return
  const { keep, gone } = carryMods(i.mods, ctxs.get(b.name)!.pool, white.cannotRoll)
  const sameClass = white.itemClass === i.itemClass
  const next: SimItem = { ...i, base: b.name, name: i.name === i.base ? b.name : i.name, itemClass: white.itemClass, kind: white.kind, cannotRoll: white.cannotRoll, mods: keep, fractured: stillFractured(i, keep), ...(sameClass ? {} : { runes: [], runeLines: [], sockets: 0, anoints: undefined }) }
  remember(b.name, i.itemLevel)
  push({ item: next, label: 'Base', note: gone.length ? `${b.name}: it can't roll ${gone.map(modText).join(', ')}, so ${gone.length === 1 ? 'that came' : 'those came'} off (Undo brings ${gone.length === 1 ? 'it' : 'them'} back)` : `${b.name}: every mod fits, all kept`, odds: 'Your change, not a currency' })
}
function setLevel (level: number) {
  const cur = item.value
  const p = pool.value
  if (!cur || !p) return
  // Item level changes in a row (dragging the slider) are one step: it moves
  // as you drag, and one Undo takes it all back.
  const last = steps.value[pos.value]
  const again = pos.value > 0 && pos.value === steps.value.length - 1 && last.label.startsWith('ilvl ')
  const i = again ? steps.value[pos.value - 1].item : cur
  const lo = Math.min(level, i.itemLevel)
  const hi = Math.max(level, i.itemLevel)
  const moved = p.mods.filter(m => m.level > lo && m.level <= hi).length
  remember(i.base, level)
  if (again && level === i.itemLevel) { go(pos.value - 1); steps.value = steps.value.slice(0, pos.value + 1); return }
  const step: Step = { item: { ...cur, itemLevel: level }, label: `ilvl ${level}`, note: `Item level ${i.itemLevel} → ${level}: ${moved} tier${moved === 1 ? '' : 's'} ${level > i.itemLevel ? 'open up' : 'out of reach'}`, odds: 'Your change, not a currency' }
  if (again) steps.value = [...steps.value.slice(0, pos.value), step]
  else push(step)
}
function setRarity (r: Rarity) {
  const i = item.value
  if (!i || r === i.rarity) return
  const { item: next, gone } = withRarity(i, r)
  push({ item: next, label: r[0].toUpperCase() + r.slice(1), note: `Made ${r}${gone.length ? `: no room for ${gone.map(modText).join(', ')}` : ''}`, odds: 'Your change, not a currency' })
}
function toWhite () {
  const i = item.value
  if (!i) return
  // As an Orb of Scouring: fractured mods stay.
  const mods = i.mods.filter(m => m.fractured)
  // A white item to craft on starts at 20% quality (Guy, 17 Dec), unless it has its own.
  const quality = hasQuality.value && !i.quality ? CRAFT_QUALITY : i.quality
  push({ item: { ...i, rarity: 'normal', name: i.base, mods, quality }, label: 'White', note: `Back to white${mods.length ? `, ${mods.length} fractured mod${mods.length === 1 ? '' : 's'} kept` : ''}${quality !== i.quality ? `, quality ${quality}%` : ''}`, odds: 'Your change, not a currency' })
}
// Quality (Guy, 17 Dec): weapons and armour, where it changes the numbers.
// A scratch item and Back to white start at 20%; a hovered item keeps its own.
const CRAFT_QUALITY = 20
const hasQuality = computed(() => !!weaponBase.value || !!defenceBase.value)
function setQuality (q: number) {
  const i = item.value
  if (!i || q === i.quality) return
  // Quality changes in a row (scrolling the box) are one step, as item level is.
  const last = steps.value[pos.value]
  const again = pos.value > 0 && pos.value === steps.value.length - 1 && last.label.startsWith('Q ')
  const was = again ? steps.value[pos.value - 1].item.quality : i.quality
  const step: Step = { item: { ...i, quality: q }, label: `Q ${q}%`, note: `Quality ${was}% → ${q}%`, odds: 'Your change, not a currency' }
  if (again) steps.value = [...steps.value.slice(0, pos.value), step]
  else push(step)
}
// The tiers an item level opens above another, for the slider's ticks.
function opensAt (lo: number, hi: number) {
  const p = pool.value
  if (!p) return []
  return p.mods.filter(m => m.level > lo && m.level <= hi && m.weight > 0).sort((a, b) => a.tier - b.tier || b.level - a.level)
}

// Set before the watch below runs (it runs at once).
let lastDownInCraft = false
// Opened from the game by its key: the keys are Craft's until a click elsewhere
// (Guy, 20 Dec: 1 or 2 right after Alt + C started a search instead).
watch(() => props.press, (p) => { if (p) { lastDownInCraft = true; read(p) } }, { immediate: true })

async function loadPoe2Extras (itemClass: string) {
  // A quick undo and redo across classes: only the latest class's lists land.
  const stale = () => extrasClass !== itemClass
  const r = (await import('./poe2/runes')).runesFor(itemClass)
  if (stale()) return
  runes.value = r
  try {
    const f = await (await fetch(dataFileUrl('poe2/corruption.json'))).json() as { enchants: Array<{ text: string, on: Record<string, string | null> }> }
    const cls = gameClassOf(itemClass)
    if (!stale()) enchants.value = f.enchants.filter(e => cls in e.on).map(e => e.text)
  } catch { if (!stale()) enchants.value = [] }
  try {
    special.value ??= await (await fetch(dataFileUrl('poe2/corruption-special.json'))).json() as SpecialData
  } catch { special.value = null }
  try {
    forge.value ??= await (await fetch(dataFileUrl('poe2/forgemarks.json'))).json() as ForgeData
  } catch { forge.value = null }
  if (/^Jewels?$/.test(itemClass)) {
    try {
      emotionCode.value ??= await import('./poe2/emotions')
      emotionFile.value ??= await (await fetch(dataFileUrl('poe2/emotions.json'))).json() as EmotionFile
    } catch { emotionFile.value = null }
  }
}

const item = computed<SimItem | null>(() => steps.value[pos.value]?.item ?? null)

// Anoint (PoE 1, three oils) or Instil (PoE 2, three Distilled Emotions) an
// amulet (Guy, 18 Dec, pick A). The recipes load once an amulet shows.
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
const prevItem = computed(() => fresh.value && pos.value > 0 ? steps.value[pos.value - 1].item : null)
// Undo and redo across a base change: the lists follow the item's base.
watch(() => item.value?.base, (b) => { const c = b ? ctxs.get(b) : null; if (c && c.pool !== pool.value) applyCtx(c) })

// History
function push (step: Step) {
  steps.value = [...steps.value.slice(0, pos.value + 1), step]
  pos.value = steps.value.length - 1
  fresh.value = true
  tick.value++
  well.value = null
  hover.value = null
  hoverRune.value = null
}
function go (i: number) {
  if (i < 0 || i >= steps.value.length) return
  pos.value = i
  fresh.value = false
  well.value = null
  // A mod's menu belongs to the step it opened on.
  menu.value = null
}
// Undo and redo from anywhere while the window shows: Ctrl+Z, Ctrl+Y or
// Ctrl+Shift+Z, and the mouse's Back and Forward buttons.
const shown = () => !!item.value && !!document.querySelector('[data-craft]')?.getClientRects().length
function keys (e: KeyboardEvent) {
  if (!e.ctrlKey && !e.altKey && !e.metaKey && !e.defaultPrevented && shown()) { railKeys(e); return }
  // Another window's undo (or a note's) took this press first.
  if (!e.ctrlKey || e.defaultPrevented || !shown()) return
  // Typing in a search box: its own undo.
  // (Not the item level's slider or number box: Ctrl+Z there undoes the step.)
  if ((e.target instanceof HTMLInputElement && !['range', 'number'].includes(e.target.type)) || e.target instanceof HTMLTextAreaElement) return
  const k = e.key.toLowerCase()
  if (k === 'z' && !e.shiftKey) { go(pos.value - 1); e.preventDefault() } else if (k === 'y' || (k === 'z' && e.shiftKey)) { go(pos.value + 1); e.preventDefault() }
}
// Keys 1 to 9 pick up the rail's orbs in order (again: let it go), Space uses
// the held one (Guy, 19 Dec, pick B). Never while typing, nor for another window.
// Only for a press meant for Craft: focus in its window, or nowhere (the page)
// with the last click in Craft. A click on another window's plain part leaves
// focus on the page, so focus alone can't tell.
function noteDown (e: PointerEvent) {
  lastDownInCraft = !!(e.target as Element | null)?.closest?.('[id^="widget-"]')?.querySelector('[data-craft]')
}
function railKeys (e: KeyboardEvent) {
  const t = e.target
  if (t instanceof HTMLInputElement || t instanceof HTMLTextAreaElement || t instanceof HTMLSelectElement || (t instanceof HTMLElement && t.isContentEditable)) return
  const win = (t as Element | null)?.closest?.('[id^="widget-"]')
  const page = t === document.body || t === document.documentElement || t === document || t === window
  if (win ? !win.querySelector('[data-craft]') : !(page && lastDownInCraft)) return
  if (/^[1-9]$/.test(e.key)) {
    // Craft's key even past the last orb or held down: never a search.
    e.preventDefault()
    const a = railActions.value[Number(e.key) - 1]
    if (a && !e.repeat) pickUp(gradeOf(a).id)
  } else if (e.key === ' ' || e.code === 'Space') {
    // Space never clicks the focused button instead (the orb last clicked).
    e.preventDefault()
    const a = action.value
    // As a click on the item does: the slam, and a bone let go after it.
    if (!e.repeat && a && held.value && canUse.value && a.op !== 'forgemark') slam()
  }
}
function mouseKeys (e: MouseEvent) {
  if ((e.button !== 3 && e.button !== 4) || e.defaultPrevented || !shown()) return
  // A press on another window is that window's Back (mouse-nav.ts), not Craft's.
  const win = (e.target as Element | null)?.closest?.('[id^="widget-"]')
  if (win && !win.querySelector('[data-craft]')) return
  e.preventDefault()
  takeMouseNav(e)
  go(pos.value + (e.button === 3 ? -1 : 1))
}

// The rail: the orbs this item's rarity takes, Normal / Greater / Perfect under them.
const family = (a: CraftAction | null | undefined) => a ? actionFamily(a) : ''
const railActions = computed(() => {
  const i = item.value
  if (!i) return []
  return ACTIONS.filter(a => {
    // The bone that fits: Gnawed up to item level 64, Preserved above.
    if (a.op === 'desecrate') return a.name.startsWith(i.itemLevel <= 64 ? 'Gnawed' : 'Preserved') && !!a.classes?.test(i.itemClass) && a.takes.includes(i.rarity)
    // Architect's Orb: only once the item is corrupted.
    if (a.op === 'architect') return i.corrupted
    // The Vaal Cultivation Orb and the Orbs of Sacrifice: only on a corrupted item they take.
    if (a.op === 'cultivate' || a.op === 'sacrifice') return i.corrupted && a.takes.includes(i.rarity) && (!a.classes || a.classes.test(i.itemClass))
    // Forgemarks: the metal, hide or gold for this gear (Crimson ones up to item level 35), its Bloodvials.
    if (a.op === 'forgemark') return !a.id.includes(':') && !i.corrupted && a.takes.includes(i.rarity) && !!a.classes?.test(i.itemClass) && (!a.maxItemLevel || i.itemLevel <= a.maxItemLevel)
    return !a.id.includes(':') && a.takes.includes(i.rarity)
  })
})
function gradesOf (a: CraftAction) {
  const list = a.op === 'desecrate'
    ? ACTIONS.filter(x => x.op === 'desecrate' && x.classes === a.classes)
    : ACTIONS.filter(x => x.id.split(':')[0] === a.id)
  return list.map(x => ({
    id: x.id,
    empty: !!x.minLevel && gradeEmpty(x),
    short: x.op === 'desecrate' ? x.name[0] : x.id.endsWith(':greater') ? 'II' : x.id.endsWith(':perfect') ? 'III' : 'I',
    title: `${x.name}${x.minLevel ? `: modifiers of level ${x.minLevel} or more` : ''}`
  }))
}
// Each orb's grade: the held one's own, else the last picked for that orb (Normal first).
const gradeMemo = ref<Record<string, string>>({})
function gradeOf (a: CraftAction): CraftAction {
  const ids = gradesOf(a).map(g => g.id)
  const cur = props.config.action && ids.includes(props.config.action) ? props.config.action : gradeMemo.value[a.id]
  return ACTIONS.find(x => x.id === cur && ids.includes(x.id)) ?? a
}
watch(() => props.config.action, (id) => {
  const a = id ? railActions.value.find(x => gradesOf(x).some(g => g.id === id)) : null
  if (a) gradeMemo.value = { ...gradeMemo.value, [a.id]: id! }
})
// The wheel over an orb: up a grade or down one; on the held orb it switches the held grade.
function gradeWheel (a: CraftAction, e: WheelEvent) {
  const list = gradesOf(a)
  if (list.length < 2 || !e.deltaY) return
  const at = list.findIndex(g => g.id === gradeOf(a).id)
  const next = list[Math.max(0, Math.min(list.length - 1, at + (e.deltaY < 0 ? 1 : -1)))]
  if (next.id === list[at]?.id) return
  gradeMemo.value = { ...gradeMemo.value, [a.id]: next.id }
  if (family(a) === family(action.value) && !essence.value) pick(next.id)
}
const shortName = (a: CraftAction) => a.id === 'emotion' ? a.name.replace(/^(?:Ancient )?(?:Diluted |Concentrated |Potent )?Liquid /, '') : a.op === 'essence' ? (/ Alloy$/.test(a.name) ? 'alloy' : 'essence') : a.op === 'desecrate' ? a.name : a.name.replace(/^Orb of /, '').replace(/ Orb$/, '')

const essenceActionOf = (e: EssenceMod): CraftAction => essenceActionFor(e, game)
const essenceAction = computed<CraftAction | null>(() => essence.value ? essenceActionOf(essence.value) : null)
const action = computed<CraftAction | null>(() => {
  if (essence.value) return essenceAction.value
  return ACTIONS.find(a => a.id === props.config.action) ?? null
})

const omenChoices = computed(() => action.value ? omensOf(action.value, OMENS) : [])
const activeOmens = computed(() => omenChoices.value.filter(o => props.config.omens.includes(o.name)))

function pick (id: string) {
  essence.value = null
  const a = ACTIONS.find(x => x.id === id)
  if (family(a) !== family(action.value)) props.config.omens = []
  props.config.action = id
  // Each currency opens what it does: the Vaal Orb its outcomes (unfolded), the
  // Divine Orb the rolls, a bone the desecrated pool; the rest the mod lists.
  if (a?.op === 'corrupt' || a?.op === 'architect' || a?.op === 'cultivate' || a?.op === 'sacrifice') {
    tab.value = 'mods'
    const next = { ...open.value }
    for (const o of corruptList.value) if (o.list) next[`vaal|${o.id}`] = true
    open.value = next
  } else if (a?.op === 'values') tab.value = 'rolls'
  else tab.value = 'mods'
  unfoldLit()
}

// Picking a currency puts it on the mouse; click the item to use it, as in game.
const held = shallowRef(false)
// A new item keeps the last one's currency only if it takes it: an Architect's
// Orb kept from a corrupted item made a new one's Corruption tab show its
// outcomes instead of the Vaal Orb's.
watch(() => steps.value[0]?.item, (start) => {
  const a = ACTIONS.find(x => x.id === props.config.action)
  if (start && a && !railActions.value.some(x => family(x) === family(a))) {
    props.config.action = null
    props.config.omens = []
    held.value = false
  }
}, { immediate: true })
const fx = shallowRef<{ x: number, y: number, key: number, name: string } | null>(null)
const scale = () => parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--w-ui-scale')) || 1
// Clicking the picked orb again lets it go: no longer held, lit, or filtering
// the lists (Guy, 17 Dec: putting it down left it lit and still in use).
function letGo () {
  held.value = false
  menu.value = null
  essence.value = null
  props.config.action = null
  props.config.omens = []
}
function pickUp (id: string) {
  if (props.config.action === id && !essence.value) { letGo(); return }
  pick(id)
  held.value = true
  // Another currency in hand folds the essence grid (Guy, 17 Dec); the Essence button opens it again.
  shut.ess = true
}
function drop () {
  held.value = false
  menu.value = null
}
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
  // Closed or hidden (another tool, back to the game): nothing stays on the mouse.
  trackMouse(e)
  // Closed or hidden: checked at most a few times a second (it asks for layout).
  const now = e.timeStamp
  if (held.value && now - lastShownCheck > 250) {
    lastShownCheck = now
    if (!shown()) drop()
  }
}
function escape (e: KeyboardEvent) {
  if (e.key === 'Escape') drop()
  else keys(e)
}
// Back/Forward also navigate the page in Chromium: stop that on mousedown.
const noNav = (e: MouseEvent) => { if ((e.button === 3 || e.button === 4) && shown()) e.preventDefault() }
function closeMenu () { menu.value = null }
onMounted(() => {
  window.addEventListener('mousemove', track, { passive: true })
  window.addEventListener('keydown', escape)
  window.addEventListener('pointerdown', noteDown, true)
  window.addEventListener('blur', drop)
  window.addEventListener('mouseup', mouseKeys)
  window.addEventListener('mousedown', noNav)
  window.addEventListener('click', closeMenu)
})
// The left column scrolls on its own (Guy, 17 Dec): it is as tall as the
// window's visible part, so once it sticks its bottom is never out of reach.
const leftEl = ref<HTMLElement | null>(null)
let leftFit: ResizeObserver | null = null
watch(leftEl, (el) => {
  leftFit?.disconnect()
  leftFit = null
  if (!el) return
  let box = el.parentElement
  while (box && !/(auto|scroll)/.test(getComputedStyle(box).overflowY)) box = box.parentElement
  if (!box) return
  const scroller = box
  const fit = () => {
    const cs = getComputedStyle(scroller)
    el.style.setProperty('--left-max', `${scroller.clientHeight - parseFloat(cs.paddingTop) - parseFloat(cs.paddingBottom)}px`)
  }
  leftFit = new ResizeObserver(fit)
  leftFit.observe(scroller)
  fit()
})
onBeforeUnmount(() => leftFit?.disconnect())
// The bar between the left side and the lists. The window may be zoomed (UI
// size), so screen px are turned into the column's own px first.
const LEFT_MIN = 240
const MAIN_MIN = 380
const dragging = ref(false)
function splitDown (e: PointerEvent) {
  const el = leftEl.value
  const layout = el?.parentElement
  if (!el || !layout || e.button !== 0) return
  e.preventDefault()
  const bar = e.currentTarget as HTMLElement
  bar.setPointerCapture(e.pointerId)
  dragging.value = true
  const rect = el.getBoundingClientRect()
  const scale = rect.width ? el.offsetWidth / rect.width : 1
  const from = el.offsetWidth
  const max = Math.max(LEFT_MIN, layout.clientWidth - (el.offsetLeft - layout.offsetLeft) - MAIN_MIN)
  // By how far the pointer moved, so the bar doesn't jump on the first move.
  const move = (m: PointerEvent) => {
    if (!(m.buttons & 1)) return up()
    props.config.leftW = Math.round(Math.min(max, Math.max(LEFT_MIN, from + (m.clientX - e.clientX) * scale)))
  }
  // Lost capture covers the game taking focus mid-drag: pointerup never comes then.
  const ends = ['pointerup', 'pointercancel', 'lostpointercapture'] as const
  function up () {
    dragging.value = false
    bar.removeEventListener('pointermove', move)
    for (const t of ends) bar.removeEventListener(t, up)
  }
  bar.addEventListener('pointermove', move)
  for (const t of ends) bar.addEventListener(t, up)
}
onBeforeUnmount(() => {
  window.removeEventListener('mousemove', track)
  window.removeEventListener('keydown', escape)
  window.removeEventListener('pointerdown', noteDown, true)
  window.removeEventListener('blur', drop)
  window.removeEventListener('mouseup', mouseKeys)
  window.removeEventListener('mousedown', noNav)
  window.removeEventListener('click', closeMenu)
})

// A mod on the card: click goes to its line, tiers open; right-click changes it.
const flash = shallowRef<string | null>(null)
function focusMod (m: ItemMod) {
  const mod = m.mod
  if (!mod) return
  tab.value = 'mods'
  filter.value = 'all'
  const rows = m.gen === 'prefix' ? prefixRows.value : suffixRows.value
  const key = `${m.gen}|${mod.family}|${template(mod.text)}`
  const row = rows.find(r => r.key === key) ?? rows.find(r => r.state === 'on' && r.tiers.some(t => t.onItem && t.tier === mod.tier && t.text === mod.text))
  if (!row) return
  open.value = { ...open.value, [row.key]: true }
  flash.value = row.key
  setTimeout(() => { if (flash.value === row.key) flash.value = null }, 1400)
  nextTick(() => document.querySelector(`[data-craft-key="${CSS.escape(row.key)}"]`)?.scrollIntoView({ block: 'center', behavior: 'smooth' }))
}
const menu = shallowRef<{ x: number, y: number, mod: ItemMod, tiers: CraftMod[] } | null>(null)
function openMenu (m: ItemMod, e: MouseEvent) {
  const i = item.value
  const p = pool.value
  if (!i || !p || !m.mod) return
  held.value = false
  const tpl = template(m.mod.text)
  const tiers = p.mods.filter(x => x.gen === m.gen && x.family === m.mod!.family && template(x.text) === tpl && x.level <= i.itemLevel).sort((a, b) => a.tier - b.tier)
  const s = scale()
  menu.value = { x: Math.min(e.clientX / s, window.innerWidth / s - 300), y: Math.min(e.clientY / s, window.innerHeight / s - 220), mod: m, tiers }
}
function editMod (how: 'remove' | 'fracture' | 'reroll' | 'max' | 'tier', tier?: CraftMod) {
  const i = item.value
  const m = menu.value?.mod
  menu.value = null
  if (!i || !m) return
  const text = (x: ItemMod) => x.lines.map(cleanLine).join(' / ')
  let next: ItemMod | null = m
  let note = ''
  if (how === 'remove') { next = null; note = `Removed ${text(m)}` } else if (how === 'fracture') { next = { ...m, fractured: !m.fractured }; note = `${m.fractured ? 'Unfractured' : 'Fractured'} ${text(m)}` } else if (how === 'reroll') { next = { ...m, lines: rerolled(m, Math.random) }; note = `Rerolled ${text(next)}` } else if (how === 'max') { next = { ...m, lines: rerolled(m, () => 0.999999) }; note = `Best roll: ${text(next)}` } else if (tier) { next = rolledMod(tier, Math.random, { fractured: m.fractured, crafted: m.crafted, desecrated: m.desecrated }); note = `Set to T${tier.tier}: ${text(next)}` }
  const mods = next ? i.mods.map(x => x === m ? next! : x) : i.mods.filter(x => x !== m)
  push({ item: { ...i, mods, fractured: stillFractured(i, mods) }, label: 'Edit', note, odds: 'Your change, not a currency' })
}
// An essence-only mod row: pick the essence that adds it, the best one this
// item takes (a Perfect one on a PoE 2 rare, a lower one on a magic item).
function essenceFromRow (r: ModRow) {
  const i = item.value
  const p = pool.value
  if (!i || !p) return
  const all = essencesForRow(r.key, p)
  const e = all.find(x => essenceOutcome(i, p, x, essenceActionOf(x), []).ok) ?? all[0]
  if (!e) return
  if (essence.value?.essence !== e.essence) pickEssence(e)
}
// Liquid Emotions (PoE 2 jewels): the jewel's colour picks each one's mod.
const emotionList = computed<EmotionRow[]>(() => game === 'poe2' && emotionCode.value && emotionFile.value && pool.value ? emotionCode.value.emotionRows(emotionFile.value, pool.value.kind, pool.value) : [])
const emotionHold = (r: EmotionRow, side?: Gen | null) => emotionCode.value?.emotionHold(r, side) ?? null
// A row in the Prefixes or Suffixes group: judged by that side's mod alone.
function takesEmotion (r: EmotionRow, side: Gen | null = null) {
  const i = item.value
  const p = pool.value
  const h = side ? emotionCode.value?.emotionSide(r, side) ?? null : emotionHold(r)
  return !!i && !!p && !!h && essenceOutcome(i, p, h, essenceActionOf(h)).ok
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
  shut.ess = false
  // Picked from a list it goes on the mouse, like a currency: click the item to use it.
  held.value = true
  unfoldLit()
}
function toggleOmen (name: string) {
  const omen = OMENS.find(o => o.name === name)!
  const on = props.config.omens.includes(name)
  // Omens that pull the same way don't stack: Sinistral and Dextral, two counts, two lords.
  let next = props.config.omens.filter(n => n !== name)
  if (!on) {
    next = next.filter(n => {
      const o = OMENS.find(x => x.name === n)
      return !o || !((o.side && omen.side) || (o.count && omen.count) || (o.most && omen.most) || (o.lord && omen.lord))
    })
    next.push(name)
  }
  props.config.omens = next
}

const outcome = computed<Outcome | null>(() => {
  const i = item.value
  const p = pool.value
  const a = action.value
  if (!i || !p || !a) return null
  if (essence.value) return essenceOutcome(i, p, essence.value, a, activeOmens.value)
  return outcomeOf(i, p, a, activeOmens.value)
})
// A Liquid Emotion with two mods: the ones it can add now, each with its own
// side (all of them when none fits, so the card still says what it adds).
const forcedAdds = computed<EssenceMod[]>(() => {
  const f = outcome.value?.forced
  const i = item.value
  if (!f?.emotion?.alts?.length || !i) return []
  const fit = emotionAdds(i, f)
  return fit.length ? fit : [f, ...f.emotion.alts]
})
const canUse = computed(() => !!outcome.value?.ok && !item.value?.destroyed && (!item.value?.corrupted || ['architect', 'cultivate', 'sacrifice'].includes(action.value?.op ?? '')))

// A Greater or Perfect orb on a low item: how much is left for it to roll.
const addsOf = (o: Outcome) => [...o.adds.prefix, ...o.adds.suffix].filter(l => l.tiers.some(t => t.chance))
function gradeEmpty (a: CraftAction) {
  const i = item.value
  const p = pool.value
  if (!i || !p) return false
  const o = outcomeOf(i, p, a)
  return o.ok && (a.op === 'add' || a.op === 'swap' || a.op === 'reroll') && !addsOf(o).length
}
const gradeWarn = computed(() => {
  const a = action.value
  const o = outcome.value
  const i = item.value
  if (!a?.minLevel || !o?.ok || !i) return ''
  const n = addsOf(o).length
  if (n > 6) return ''
  return n
    ? `Only ${n} modifier${n === 1 ? '' : 's'} on an item level ${i.itemLevel} item reach this orb's level ${a.minLevel}.`
    : `Nothing on an item level ${i.itemLevel} item reaches this orb's level ${a.minLevel}: pick a lower grade.`
})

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
    : pressOrb(i, p, a, activeOmens.value, Math.random, { game, corruptions: enchants.value, shape: shape.value, special: special.value, target })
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
  well.value = { at: pos.value, opts: drawReveal(wellPool.value, Math.random), rolls: (well.value?.rolls ?? 0) + 1 }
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
const lordColour = (m: CraftMod) => normalMod(m) ? NORMAL_TONE : LORDS[lordOf(m) ?? ''] ?? 'var(--w-mod-desecrated)'
// The Well's own-mod choices: a plain chip, not a lord's colour.
const NORMAL_TONE = 'var(--w-text-dim, #a89f8c)'
const lordColourOf = (l: string | null | undefined) => LORDS[l ?? ''] ?? 'var(--w-mod-desecrated)'

// Runes
const transform = computed(() => {
  const t: Record<string, string> = {}
  for (const name of item.value?.runes ?? []) Object.assign(t, runes.value.find(r => r.name === name)?.effect.transform ?? {})
  return Object.keys(t).length ? t : undefined
})
const runeText = (name: string) => runes.value.find(r => r.name === name)?.lines ?? []
const freeRuneSockets = computed(() => item.value ? freeSockets(item.value) : 0)
function putRune (r: Rune) {
  const i = item.value
  if (!i || !freeRuneSockets.value) return
  push({ item: socket(i, r), label: 'Rune', note: `Socketed ${r.name}: ${r.lines.join(' / ')}`, odds: 'A rune always gives this', used: r.name })
}
const GROUPS: Array<[RuneGroup, string, string]> = [
  ['special', 'Changes what the item can have', 'they change the lists, not only add a line'],
  ['legacy', 'Legacy runes', 'several lines each'],
  ['rune', 'Runes', 'the best tier of each'],
  ['named', 'Named runes', ''],
  ['core', 'Soul cores', ''],
  ['other', 'Idols and others', '']
]
// On a unique, runes that only change crafting fold away at the end (Guy, 20 Dec, pick B).
const runeGroups = computed(() => {
  const away = stacked.value ? runes.value.filter(craftOnly) : []
  const kept = runes.value.filter(r => !away.includes(r))
  const out: Array<{ id: string, title: string, sub: string, runes: Rune[] }> = GROUPS.map(([id, title, sub]) => ({ id, title, sub, runes: kept.filter(r => r.group === id) }))
  if (away.length) out.push({ id: 'craftonly', title: 'Only matter when crafting', sub: 'no use on a unique', runes: away })
  return out.filter(g => g.runes.length)
})
const runeHead = computed(() => {
  const i = item.value
  if (!i) return ''
  if (!i.sockets) return 'This item has no rune sockets.'
  if (i.corrupted) return 'Corrupted: no rune can be added now.'
  if (i.runeLines.length) return 'Its sockets already hold runes (the copy shows their lines, not which runes). Hover one to compare.'
  return `${freeRuneSockets.value} of ${i.sockets} sockets free. Hover a rune to see it on the item and the DPS change.`
})
function runeNote (r: Rune) {
  const e = r.effect
  if (e.extra?.suffix) return `Room for ${e.extra.suffix} more suffix: full suffixes open up`
  if (e.extra?.prefix) return `Room for ${e.extra.prefix} more prefix`
  if (e.transform) return `Turns ${Object.keys(e.transform).join(', ')} modifiers to ${Object.values(e.transform)[0]}: hover to see the item`
  if (e.unlocks) return `Unlocks ${e.unlocks} modifiers: hover to light them under Prefixes and Suffixes`
  return ''
}

// The weapon block
// The base with the item's quality now (a Vaal Orb can raise it).
const withQ = <B extends { quality: number }>(b: B, i: SimItem): B => i.quality !== b.quality ? { ...b, quality: i.quality } : b
const statLines = (i: SimItem, t = transform.value, extraRunes: string[] = []) => [
  ...modLines(i).map(l => transformLine(l, t)),
  ...i.runeLines,
  ...i.runes.flatMap(runeText),
  ...extraRunes
]
const stats = computed(() => item.value && weaponBase.value ? weaponWith(withQ(weaponBase.value, item.value), statLines(item.value)) : null)
const prevStats = computed(() => prevItem.value && weaponBase.value ? weaponWith(withQ(weaponBase.value, prevItem.value), statLines(prevItem.value)) : null)
const defence = computed(() => item.value && defenceBase.value ? defenceWith(withQ(defenceBase.value, item.value), statLines(item.value)) : null)
// The base item's own numbers, no mods and no quality: shown before the total (Guy, 17 Dec).
const baseStats = computed(() => weaponBase.value ? weaponWith({ ...weaponBase.value, quality: 0, fixed: [] }, []) : null)
const baseDefence = computed(() => defenceBase.value ? defenceWith({ ...defenceBase.value, quality: 0, fixed: [] }, []) : null)
const prevDefence = computed(() => prevItem.value && defenceBase.value ? defenceWith(withQ(defenceBase.value, prevItem.value), statLines(prevItem.value)) : null)

// The Divine view
const rolls = computed(() => item.value ? rollRows(item.value) : [])
function totalsOf (i: SimItem) {
  const lines = statLines(i)
  const out: Array<{ key: string, label: string, value: number }> = []
  const w = weaponBase.value ? weaponWith(withQ(weaponBase.value, i), lines) : null
  if (w) out.push({ key: 'pdps', label: 'Physical DPS', value: w.pdps }, { key: 'edps', label: 'Elemental DPS', value: w.edps + w.cdps }, { key: 'dps', label: 'Total DPS', value: w.dps })
  const d = defenceBase.value ? defenceWith(withQ(defenceBase.value, i), lines) : null
  if (d) for (const k of defenceBase.value!.has) out.push({ key: k, label: { ar: 'Armour', ev: 'Evasion', es: 'Energy Shield' }[k], value: d[k] })
  return [...out.filter(x => x.value), ...lineTotals(lines)]
}
// Only the totals a Divine can move.
const divineStats = computed(() => showRolls.value && item.value ? divineOutcome(item.value, totalsOf, Math.random).filter(s => s.best - s.worst > 0.05) : [])
const fmt = (key: string, v: number) => key.endsWith('dps') ? v.toFixed(1) : String(Math.round(v))
const placeColour = (p: number) => p >= 0.8 ? 'var(--w-up)' : p <= 0.25 ? 'var(--w-down)' : 'var(--w-accent)'
const implicits = computed(() => copy.value ? implicitLines(copy.value) : [])

// Hovering an outcome (Guy, 17 Dec, pick A): the card lights the lines it can
// hit, and a dashed line shows where an added one lands. Nothing moves.
const hoverOutcome = shallowRef<string | null>(null)
const useHover = shallowRef(false)
const OUTCOME_WORD: Record<string, string> = { 'none': 'same', 'enchant': 'enchant', 'reroll': 'reroll', 'multiply': 'values', 'socket': 'socket', 'quality': 'quality', 'headhunter': 'enchant', 'to-rare': 'rare', 'implicit': 'implicit', 'sockets': 'sockets', 'brick': 'reroll', 'arch-enchant': 'enchant', 'arch-destroy': 'destroyed' }
const OUTCOME_TONE: Record<string, string> = { 'none': '#8a8070', 'enchant': '#b88ad8', 'headhunter': '#b88ad8', 'arch-enchant': '#b88ad8', 'implicit': '#b88ad8', 'reroll': '#d0a050', 'brick': '#d0a050', 'multiply': '#d0a050', 'socket': '#7ab0d8', 'sockets': '#7ab0d8', 'quality': '#8888ff', 'to-rare': '#e8e070', 'arch-destroy': '#c0503a' }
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
// Set a roll from the card's bar: the number in place, its range kept. Moves in
// a row on one line are one step, as the item level is.
function setRoll (m: ItemMod, j: number, k: number, value: number) {
  const i = item.value
  if (!i || i.corrupted) return
  const line = m.lines[j]
  if (line == null) return
  const next = setRollLine(line, k, value)
  if (next === line) return
  const mod: ItemMod = { ...m, lines: m.lines.map((l, x) => x === j ? next : l) }
  const last = steps.value[pos.value]
  // By its place on the item: a unique's mods have no data entry to tell them apart.
  const at = i.mods.indexOf(m)
  const again = pos.value > 0 && pos.value === steps.value.length - 1 && last.label === 'Roll' && last.rollAt === at && last.rollLine === j
  const base = again ? steps.value[pos.value - 1].item : i
  const target = again ? base.mods[at] ?? m : m
  const step: Step = { item: { ...i, mods: i.mods.map(x => x === m ? mod : x) }, label: 'Roll', note: `Set ${cleanLine(target.lines[j])} → ${cleanLine(next)}`, odds: 'Your change, not a currency', rollAt: at, rollLine: j }
  if (again) steps.value = [...steps.value.slice(0, pos.value), step]
  else push(step)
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
  if (!r || !i || !weaponBase.value) return null
  const t = r.effect.transform ? { ...transform.value, ...r.effect.transform } : transform.value
  return weaponWith(withQ(weaponBase.value, i), statLines(i, t, r.lines))?.dps ?? null
})

const free = computed(() => item.value ? freeOf(item.value) : { prefix: 0, suffix: 0 })
const slotText = computed(() => {
  const i = item.value
  if (!i) return ''
  const s = slotsOf(i)
  return `Prefixes ${s.used.prefix}/${s.limits.prefix} · Suffixes ${s.used.suffix}/${s.limits.suffix}`
})
const sidePips = computed(() => {
  const i = item.value
  if (!i) return []
  const s = slotsOf(i)
  return SIDES.map(side => ({ side, label: side === 'prefix' ? 'P' : 'S', used: s.used[side], limit: s.limits[side], full: s.used[side] >= s.limits[side] }))
})
const sideFull = (side: Gen) => !!sidePips.value.find(p => p.side === side)?.full
// The press can't go on because no slot is free: the pips say it.
const slotsFull = computed(() => !!outcome.value && !outcome.value.ok && /no free|full/i.test(outcome.value.why ?? '') && sidePips.value.some(p => p.full))
// A row's share as a bar, against the biggest share on its side.
function shareWidth (side: Gen, p: number) {
  const max = Math.max(0, ...listOf(side).map(r => r.chance ?? r.open ?? 0))
  return max ? `${Math.max(4, Math.round(p / max * 100))}%` : '0%'
}
const sideUse = computed(() => {
  const i = item.value
  if (!i) return { prefix: '', suffix: '' }
  const s = slotsOf(i)
  return { prefix: `${s.used.prefix}/${s.limits.prefix}`, suffix: `${s.used.suffix}/${s.limits.suffix}` }
})

const BURST: Record<string, string> = { exalt: 'rgba(226,187,94,.85)', chaos: 'rgba(143,180,90,.85)', annul: 'rgba(185,200,216,.85)', divine: 'rgba(243,220,154,.85)', vaal: 'rgba(192,57,43,.85)', bone: 'rgba(197,139,255,.85)' }
const burst = computed(() => {
  const s = steps.value[pos.value]
  if (s?.label === 'Rune') return 'rgba(143,216,255,.85)'
  if (s?.label === 'Reveal') return 'rgba(197,139,255,.85)'
  const a = ACTIONS.find(x => x.name === s?.used)
  return BURST[family(a)] ?? 'rgba(226,187,94,.7)'
})

// The lists
const rowsFor = (side: Gen) => item.value && pool.value ? modRows(item.value, pool.value, side, outcome.value, action.value) : []
const prefixRows = computed(() => rowsFor('prefix'))
const suffixRows = computed(() => rowsFor('suffix'))
// Search: every word must appear (case ignored), in a mod's text or an essence's name.
const modQuery = ref('')
const words = (q: string) => q.toLowerCase().split(/\s+/).filter(Boolean)
const hasAll = (text: string, ws: string[]) => { const t = text.toLowerCase(); return ws.every(w => t.includes(w)) }
const matches = (text: string) => hasAll(text, words(modQuery.value))
// Whether the item takes this essence now (a PoE 2 magic item no Perfect one, a rare only those).
const takesEssence = (e: EssenceMod) => {
  const i = item.value
  const p = pool.value
  return !!i && !!p && essenceOutcome(i, p, e, essenceActionOf(e), []).ok
}
// One list per side (Guy, 16 Dec): every mod in one steady order (by spawn
// weight), the item's own in place, essence-only ones last. A filter chip, the
// search and, while a currency is held, its focus narrow it.
const lists = computed(() => ({ prefix: listFor(prefixRows.value, 'prefix'), suffix: listFor(suffixRows.value, 'suffix') }))
const listOf = (side: Gen) => lists.value[side]
// From the side's whole list, so columns don't come and go while searching or filtering.
const layouts = computed(() => ({ prefix: listLayout(prefixRows.value), suffix: listLayout(suffixRows.value) }))
function listFor (rows: ModRow[], side: Gen): ModRow[] {
  return rows
    .filter(r => (filter.value === 'all' || r.state === filter.value) && matches(r.text) && inFocus(`m|${side}|${r.state}`))
    .sort((a, b) => Number(a.key.includes('|essence|')) - Number(b.key.includes('|essence|')) || (b.weight ?? 0) - (a.weight ?? 0))
}
// Why a row can't roll now, for its lock: its group is on the item, the side
// is full, the item level is too low. null: it can.
// An essence-only row on a full side locks only when no essence that gives it
// works: a Perfect essence removes a mod itself.
function specialFull (r: ModRow) {
  const i = item.value
  const p = pool.value
  return r.state === 'special' && free.value[r.gen] <= 0 && !(i && p && essenceRowOpen(i, p, r.key))
}
function lockOf (r: ModRow): string | null {
  if (r.state === 'blocked') return r.why ? `${r.badge}: ${r.why}` : r.badge
  if (specialFull(r)) return `${r.gen === 'prefix' ? 'Prefixes' : 'Suffixes'} full: room opens if one is removed`
  return null
}
// Which mark a row that can't roll shows: a full side shows its faded odds instead of a lock.
function markOf (r: ModRow): ModRow['lock'] | null {
  const lock = r.state === 'blocked' ? r.lock ?? 'other' : specialFull(r) ? 'full' : null
  // No odds to fade (a currency's chances show, or an essence-only row): the lock stays.
  return lock === 'full' && r.open == null && !r.unknown ? 'other' : lock
}
// The held currency's grade (II, III) for a row it is too high for.
const heldGrade = computed(() => {
  const a = action.value
  if (!a) return ''
  return gradesOf(a).find(g => g.id === a.id)?.short || (a.minLevel ? `L${a.minLevel}` : '')
})
// The essence an essence-only row's mod comes from (the best one), for its tag.
const essenceOf = (r: ModRow) => pool.value ? essencesForRow(r.key, pool.value)[0]?.essence ?? null : null
// Mods that exclude each other (one mod group), as Craft of Exile shows: each
// row's others, and the ones lit red while its tab is hovered.
const clashes = computed(() => {
  const out: Record<string, string[]> = {}
  for (const rows of [prefixRows.value, suffixRows.value]) {
    const fam = rows.filter(r => r.family).map(r => ({ key: r.key, parts: familyParts(r.family!) }))
    for (const a of fam) {
      const others = fam.filter(b => b.key !== a.key && b.parts.some(p => a.parts.includes(p))).map(b => b.key)
      if (others.length) out[a.key] = others
    }
  }
  return out
})
const clashOn = ref<string[]>([])
// The new mod's chance of landing on each side: the two add up to 100%.
const sideChance = computed(() => {
  const sum = (rows: ModRow[]) => rows.reduce((n, r) => n + (r.state === 'can' ? r.chance ?? 0 : 0), 0)
  const p = sum(prefixRows.value)
  const q = sum(suffixRows.value)
  return { prefix: p > 0 ? p : null, suffix: q > 0 ? q : null }
})
const bones = computed(() => ({
  prefix: tab.value === 'mods' && item.value && pool.value ? boneRows(item.value, pool.value, 'prefix').filter(r => matches(r.text)) : [],
  suffix: tab.value === 'mods' && item.value && pool.value ? boneRows(item.value, pool.value, 'suffix').filter(r => matches(r.text)) : []
}))
// What a Vaal Orb can do to this item: socket, quality, or a unique's values.
const shape = computed(() => corruptShape(item.value?.itemClass ?? '', item.value?.rarity ?? 'rare', runes.value.length > 0, item.value?.name, special.value))
// The Corruption tab: the Vaal Orb's outcomes, or once corrupted the Architect's Orb's.
const architectNow = computed(() => !!item.value?.corrupted && (action.value?.op === 'architect' || game === 'poe2'))
type CorruptOutcome = { id: string, label: string, list?: string[] }
const corruptList = computed<CorruptOutcome[]>(() => corruptListFor(action.value?.op, architectNow.value))
function corruptListFor (op: string | undefined, architect: boolean): CorruptOutcome[] {
  const i = item.value
  if (op === 'cultivate' && i) {
    const own = special.value?.cultivation[i.name]
    return own
      ? [{ id: 'cult', label: '1 or 2 of its modifiers replaced from its own pool', list: own }]
      : [{ id: 'cult-other', label: "Not a Vaal unique: replaced by another corrupted unique of its class (which one isn't in our data)" }]
  }
  if (op === 'sacrifice' && i) {
    const up = (e: string | null | undefined) => e && special.value ? upgradeOf(special.value, e, i.itemClass) : null
    const ups = [i.enchant, i.enchant2].filter((e): e is string => !!e).map(e => `${e}  →  ${up(e) ?? 'its upgrade (not in our data)'}`)
    return [{ id: 'sac', label: 'Its corruption enchantment upgraded, and a random modifier removed', list: ups }]
  }
  return architect
    ? [
        { id: 'arch-enchant', label: 'Gains a second corruption enchantment', list: i ? secondEnchants(i, enchants.value) : [] },
        { id: 'arch-destroy', label: 'The item is destroyed' }
      ].filter(o => o.id !== 'arch-enchant' || o.list?.length)
    : corruptOutcomes(game, enchants.value, shape.value).filter(o => o.id !== 'enchant' || o.list?.length)
}
// A unique in one view (Guy, 20 Dec): what each corrupting currency can do to it
// now, whatever is held. Not corrupted: the Vaal Orb (with Headhunter's and
// Strugglescream's own outcomes). Corrupted, PoE 2: the Architect's Orb (once)
// and the Vaal Cultivation Orb (a Vaal unique's own pool, else another unique).
const corruptBlocks = computed<Array<{ id: string, currency: string, badge: string, note: string, outcomes: CorruptOutcome[] }>>(() => {
  const i = item.value
  if (!i || !stacked.value) return []
  if (!i.corrupted) {
    const list = corruptListFor('corrupt', false)
    return [{ id: 'vaal', currency: 'Vaal Orb', badge: 'Vaal', note: `each ${pct(1 / list.length)} · odds not published`, outcomes: list }]
  }
  if (game !== 'poe2') return [{ id: 'none', currency: 'Vaal Orb', badge: 'Vaal', note: 'Corrupted: none of the currencies here changes it now.', outcomes: [] }]
  const out = []
  if (!i.enchant2) {
    const list = corruptListFor('architect', true)
    out.push({ id: 'architect', currency: "Architect's Orb", badge: 'Architect', note: 'half and half, by guides', outcomes: list })
  }
  out.push({ id: 'cultivate', currency: 'Vaal Cultivation Orb', badge: 'Cultivation', note: special.value?.cultivation[i.name] ? 'a Vaal unique: its own pool' : 'not a Vaal unique', outcomes: corruptListFor('cultivate', false) })
  return out
})
const corruptBadge = computed(() => ({ cultivate: 'Cultivation', sacrifice: 'Sacrifice' } as Record<string, string>)[action.value?.op ?? ''] ?? (architectNow.value ? 'Architect' : 'Vaal'))

// A unique has no mod list: one stacked view, no tabs (Guy, 20 Dec, pick A).
const stacked = computed(() => item.value?.rarity === 'unique')
const showMods = computed(() => tab.value === 'mods' || stacked.value)
const showRolls = computed(() => tab.value === 'rolls' || stacked.value)
const tabs = computed(() => {
  const out: Array<{ value: Tab, label: string, count?: number }> = [{ value: 'mods', label: 'Modifiers' }]
  if (rolls.value.length) out.push({ value: 'rolls', label: 'Rolls', count: rolls.value.length })
  return out
})

// The mods runes unlock (PoE 2), by side and pool, and the rune each needs.
const pools = computed(() => {
  const i = item.value
  const p = pool.value
  const of = (side: Gen) => i && p && tab.value === 'mods' ? poolRows(i, p, side).map(s => ({ ...s, rows: s.rows.filter(r => matches(r.text)) })).filter(s => s.rows.length) : []
  return { prefix: of('prefix'), suffix: of('suffix') }
})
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
const implicitCount = computed(() => implicitOn.value.length ? String(implicitOn.value.length) : '')
const implicitsEmpty = computed(() => !implicitOn.value.length && !(enchants.value.length && !item.value?.corrupted && !corruptHeld.value && !stacked.value))
const corruptHeld = computed(() => ['corrupt', 'architect', 'cultivate', 'sacrifice'].includes(action.value?.op ?? ''))

// What the picked currency touches: those sections light up and unfold.
const lit = computed<string[]>(() => {
  const a = action.value
  if (!a) return []
  const both = (k: string) => SIDES.map(s => k.replace('#', s))
  if (essence.value) return essence.value.emotion ? ['emo'] : ['ess']
  if (corruptHeld.value) return ['imp']
  if (a.op === 'desecrate') return both('b|#')
  // A forge mark lights what it can become; an Upgrading or Blood mark, the mods it can go on.
  if (a.op === 'forgemark' && a.mark === 'blood') return ['x|suffix|blood', ...both('m|#|on')]
  if (a.op === 'forgemark' && a.mark === 'upgrade') return both('m|#|on')
  if (a.op === 'values') return both('m|#|on')
  return hasChances(outcome.value) ? both('m|#|can') : []
})
// Held, the lists narrow to what it touches: what it rolls (Can roll), the item's
// own mods when it may take some off, and what lights up. Show all undoes it.
const showAll = ref(false)
const focusKeys = computed<string[] | null>(() => {
  const o = outcome.value
  if (!held.value || !o || essence.value) return null
  // Per side: what it can roll there (an omen may keep it to one side), and
  // the item's mods there when it may take one off.
  const lands = (s: Gen) => o.adds[s].length > 0 || (sideChance.value[s] ?? 0) > 0
  // A bone's list only on a side it can land on.
  const keys = new Set(lit.value.filter(k => !k.startsWith('b|') || lands(k.split('|')[1] as Gen)))
  for (const s of SIDES) {
    if (hasChances(o) && lands(s)) keys.add(`m|${s}|can`)
    if (o.removes.some(r => r.mod.gen === s)) keys.add(`m|${s}|on`)
  }
  return keys.size ? [...keys] : null
})
const focusOn = computed(() => !!focusKeys.value && !showAll.value)
watch(() => action.value?.id, () => { showAll.value = false })
const inFocus = (k: string) => !focusOn.value || focusKeys.value!.includes(k)
// A side shows while focused only when one of its sections would show there.
function sideInFocus (side: Gen) {
  if (!focusOn.value) return true
  const all = filter.value === 'all'
  return listOf(side).length > 0 ||
    (all && ((bones.value[side].length > 0 && inFocus(`b|${side}`)) ||
      pools.value[side].some(x => inFocus(`p|${side}|${x.pool}`)) ||
      (side === 'suffix' && bloodRows.value.length > 0 && inFocus('x|suffix|blood'))))
}
const isLit = (k: string) => lit.value.includes(k) || (/^m\|(prefix|suffix)$/.test(k) && lit.value.some(x => x.startsWith(`${k}|`))) || (!!hoverRune.value?.effect.unlocks && k.startsWith('p|') && k.endsWith(`|${hoverRune.value.effect.unlocks}`))
function unfoldLit () {
  nextTick(() => {
    for (const k of lit.value) {
      shut[k] = false
      // A row state's key lights its side's one list.
      if (k.startsWith('m|')) shut[k.split('|').slice(0, 2).join('|')] = false
      const side = /^(?:m|x|b)\|(prefix|suffix)\|?/.exec(k)?.[1]
      if (side) shut[`side|${side}`] = false
    }
  })
}
// The essence grid under the card (Guy, 17 Dec, pick A); the rail button folds it.
const essencesOpen = computed(() => !isShut('ess'))
function showEssences () { flip('ess') }
// The search box narrows the grid too.
const essenceShown = computed(() => {
  const ws = words(modQuery.value)
  return ws.length ? essenceList.value.filter(e => hasAll(`${e.essence} ${e.text}`, ws)) : essenceList.value
})
// The rail's Essence button shows a real essence (Guy, 17 Dec, pick A): the
// held one, else the best this item takes.
const essenceIcon = computed(() => (essence.value?.emotion ? null : essence.value?.essence) ??
  [...essenceList.value].filter(e => !e.alloy).sort((a, b) => b.level - a.level).find(takesEssence)?.essence ??
  essenceList.value.find(e => !e.alloy)?.essence ?? 'Essence of Greed')

// Click a line to put it on the item, while its side has room.
const roomFor = (g: Gen) => !!item.value && !item.value.corrupted && item.value.rarity !== 'unique' && free.value[g] > 0
const addable = (r: ModRow) => r.state === 'can' && roomFor(r.gen) && (!!r.mod || r.tiers.filter(t => !t.tooHigh).length === 1)
const tierAddable = (r: ModRow, t: TierRow) => r.state === 'can' && roomFor(r.gen) && !t.tooHigh && !t.onItem
function rowClick (r: ModRow) {
  if (r.state === 'special') essenceFromRow(r)
  else if (r.tiers.length > 1) toggle(r.key)
  else if (addable(r)) addMod(r.mod ?? r.tiers.find(t => !t.tooHigh)!.mod)
}
// A mod on the item comes off by hand from its row (Guy, 18 Dec), as the card's
// right-click Remove does; a fractured one stays, as in the game.
const removable = (r: ModRow) => r.state === 'on' && !!r.onMod && !r.onMod.fractured && !!item.value?.mods.includes(r.onMod)
function removeRowMod (r: ModRow, e: MouseEvent) {
  e.stopPropagation()
  const i = item.value
  const m = r.onMod
  if (!i || !m || !removable(r)) return
  hover.value = null
  push({ item: { ...i, mods: i.mods.filter(x => x !== m) }, label: 'Remove', note: `Removed ${m.lines.map(cleanLine).join(' / ')}`, odds: 'Your pick, not a currency' })
}
function addMod (mod: CraftMod, extra: Partial<ItemMod> = {}) {
  const i = item.value
  if (!i || !roomFor(mod.gen)) return
  const m = rolledMod(mod, Math.random, extra)
  push({ item: { ...i, mods: [...i.mods, m], fractured: i.fractured || m.fractured }, label: 'Add', note: `Added ${m.lines.map(cleanLine).join(' / ')}`, odds: 'Your pick, not a currency' })
}

const essenceList = computed(() => {
  const p = pool.value
  if (!p) return []
  return [...p.essences].sort((a, b) => a.family.localeCompare(b.family) || b.level - a.level || a.essence.localeCompare(b.essence))
})

function toggle (key: string) { open.value = { ...open.value, [key]: !open.value[key] } }
function barWidth (r: ModRow, p: number | null) {
  const max = Math.max(0, ...r.tiers.map(t => t.chance ?? 0))
  return p && max ? `${Math.round(p / max * 100)}%` : '0%'
}
function pct (p: number) {
  const v = p * 100
  if (v >= 10) return `${v.toFixed(0)}%`
  if (v >= 0.1) return `${v.toFixed(1)}%`
  return v > 0 ? '<0.1%' : '0%'
}

const prices = usePrice()
const price = (name: string) => prices.priceOf(name, { ns: 'ITEM' })?.chaos ?? null
const spent = computed(() => {
  // An anoint's three oils count one by one.
  const used = steps.value.slice(1, pos.value + 1).flatMap(s => s.uses ?? (s.used ? [s.used] : []))
  return { count: used.length, chaos: used.reduce<number | null>((n, u) => { const p = price(u); return p == null ? n : (n ?? 0) + p }, null) }
})

const dataSource = computed(() => file.value ? `${file.value.source}, ${file.value.built}` : '')
</script>

<style module>
.page { display: flex; flex-direction: column; gap: var(--w-s2); padding: 0 var(--w-s3) var(--w-s3) var(--w-s1); }
.bar { display: flex; align-items: center; gap: var(--w-s2); flex-wrap: wrap; }
.arrows { display: inline-flex; gap: 2px; }
.steps { display: flex; align-items: center; flex: 1; min-width: 0; overflow-x: auto; }
.step { display: flex; align-items: center; gap: var(--w-s1); min-width: 26px; height: 26px; justify-content: center; padding: 0 var(--w-s1); border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); background: var(--w-chip-ground, transparent); font-size: var(--w-fs-sm); white-space: nowrap; flex: none; }
.step img { width: 18px; height: 18px; object-fit: contain; }
.flagStep { color: var(--w-gold, #d9b25a); }
.link { width: 8px; height: 1px; flex: none; background: var(--w-frame, var(--w-border)); }
.stepOn { border-color: var(--w-frame-lit, var(--w-accent)); background: var(--w-chip-on, transparent); box-shadow: 0 0 0 1px var(--w-frame-lit, var(--w-accent)), 0 0 8px rgba(227, 183, 95, 0.35); }
.stepAfter { opacity: 0.5; }
/* The left column a little narrower (Guy, 17 Dec): the mod rows get the room. */
.layout { display: grid; grid-template-columns: auto var(--left-w, minmax(18rem, 22rem)) minmax(0, 1fr); gap: var(--w-s3); align-items: start; }
/* The resize bar sits in the gap left of the lists, the full height of the layout. */
.layout > .main { grid-row: 1; grid-column: 3; }
.split { grid-row: 1; grid-column: 3; align-self: stretch; justify-self: start; width: var(--w-s3); margin-left: calc(-1 * var(--w-s3)); cursor: col-resize; touch-action: none; position: relative; z-index: 1; }
.split::after { content: ''; position: absolute; top: 0; bottom: 0; left: 50%; width: 2px; transform: translateX(-50%); border-radius: 1px; background: transparent; transition: background 0.12s; }
.split:hover::after, .split.dragging::after { background: var(--w-gold, #d9b25a); opacity: 0.6; }
/* The left column stays put while the mod lists scroll (Guy, 17 Dec, pick A). */
.left { display: flex; flex-direction: column; gap: var(--w-s2); min-width: 0; position: sticky; top: 0; max-height: var(--left-max, calc(92vh - 9rem)); overflow-y: auto; overscroll-behavior: contain; scrollbar-width: thin; }
.log { border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: rgba(0, 0, 0, 0.25); display: flex; flex-direction: column; }
.logHead { display: flex; align-items: center; gap: var(--w-s2); padding: var(--w-s1) var(--w-s2); cursor: pointer; font-family: var(--w-head); font-size: var(--w-fs-md); color: var(--w-gold, #d9b25a); }
.logRow { display: flex; align-items: center; gap: var(--w-s2); padding: 2px var(--w-s2); font-size: var(--w-fs-sm); text-align: left; border-top: 1px solid rgba(255, 255, 255, 0.04); }
.logRow:hover { background: rgba(255, 255, 255, 0.04); }
.logOn { background: rgba(226, 187, 94, 0.1); }
.heldList { border-top: 1px solid rgba(255, 255, 255, 0.06); margin-top: var(--w-s1); }
.lastPress { display: flex; align-items: center; gap: var(--w-s1); min-width: 0; font-size: var(--w-fs-md); overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
.railGap { display: block; flex: none; align-self: stretch; height: 1px; margin: 3px 6px; background: var(--w-frame, var(--w-border)); }
.keyMark { position: absolute; left: 1px; top: 0; font-family: var(--w-num-face, inherit); font-size: var(--w-fs-xs); line-height: 1; color: var(--w-text-faint, #6a6256); pointer-events: none; }
.tierText { justify-self: start; align-self: center; color: var(--w-text-faint, #6a6256); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 100%; font-family: var(--w-num-face, inherit); }
.faded { opacity: 0.45; cursor: help; }
.gradeWord { font-family: var(--w-num-face, inherit); }
.fullRow { display: flex; align-items: center; gap: var(--w-s2); }
.oddsStrip { display: flex; height: 18px; border: 1px solid var(--w-frame, var(--w-border)); border-radius: 2px; overflow: hidden; font-size: var(--w-fs-xs); }
.oddsStrip > span { min-width: 0; display: flex; align-items: center; justify-content: center; color: #1a1410; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; cursor: default; }
.oddsStrip > span + span { border-left: 1px solid rgba(0, 0, 0, 0.5); }
.pips { display: inline-flex; align-items: center; gap: 3px; }
.pips b { width: 7px; height: 7px; border-radius: 50%; background: var(--w-gold, #d9c08a); }
.pips b.pipEmpty { background: transparent; border: 1px solid var(--w-gold-fade, #7a6340); }
.pipsFull b { background: #c06a4a; }
.pipSide { font-size: var(--w-fs-xs); color: var(--w-text-dim); margin-right: 2px; }
.sideLock { font-size: var(--w-fs-xs); color: #c9a070; margin-right: 4px; }
.sideFull > .sideHead > span:first-child { opacity: 0.6; }
.hoverRow { background: var(--w-row-fade, rgba(255, 255, 255, 0.06)); }
.share { display: flex; align-items: center; justify-content: flex-end; gap: 4px; color: var(--w-text-dim); }
.shareBar { display: block; height: 4px; max-width: 1.4rem; border-radius: 1px; background: var(--w-gold-fade, #7a6340); flex: none; }
.tabRow { display: flex; align-items: flex-end; gap: var(--w-s2); flex-wrap: wrap; }
.tabRow > :first-child { flex: none; }
.searchBox { flex: 1; min-width: 18rem; display: flex; align-items: center; gap: 3px; flex-wrap: wrap; padding: 2px 4px 2px var(--w-s2); background: var(--w-well, rgba(0, 0, 0, 0.4)); border: 1px solid var(--w-well-line, var(--w-border)); border-radius: var(--w-r-sm); box-shadow: var(--w-well-shadow, none); }
.searchBox:focus-within { border-color: var(--w-frame-hi, var(--w-accent)); }
.searchIcon { color: var(--w-text-faint, #6a6256); font-size: var(--w-fs-xs); }
.searchInput { flex: 1; min-width: 10rem; background: none; border: 0; outline: 0; color: var(--w-text); font: inherit; font-size: var(--w-fs-md); padding: 2px 4px; }
.inChip { font-size: var(--w-fs-xs); }
.panelHead { margin: calc(-1 * var(--w-s2)) calc(-1 * var(--w-s2)) var(--w-s1); padding: 3px var(--w-s2); font-family: var(--w-caps-face); text-transform: var(--w-caps-case); font-size: var(--w-fs-caps, var(--w-fs-xs)); letter-spacing: 0.04em; color: var(--w-text-dim); background: rgba(255, 255, 255, 0.04); border-bottom: 1px solid var(--w-border); border-radius: var(--w-r-md) var(--w-r-md) 0 0; }
.label { font-family: var(--w-caps-face); text-transform: var(--w-caps-case); font-size: var(--w-fs-caps, var(--w-fs-xs)); color: var(--w-text-dim); }
.small { font-size: var(--w-fs-sm); }
.wrap { min-width: 0; overflow-wrap: anywhere; }
.rail { display: flex; flex-direction: column; gap: var(--w-s1); position: sticky; top: 0; }
.railItem { display: flex; flex-direction: column; align-items: center; gap: 2px; }
/* The grade as a small framed numeral, I / II / III (Guy, 17 Dec, pick A). */
.gradeMark { position: absolute; right: 1px; bottom: 1px; min-width: 13px; padding: 1px 2px; text-align: center; font-family: var(--w-head); font-size: calc(11px * var(--w-text-scale, 1)); font-weight: 700; line-height: 1; color: var(--w-gold-hi, #ffe2a0); background: rgba(10, 8, 5, 0.88); border: 1px solid var(--w-frame, #6b5a3a); border-radius: 2px; pointer-events: none; }
.orb { position: relative; width: 42px; height: 42px; display: flex; align-items: center; justify-content: center; overflow: hidden; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); background: var(--w-chip-ground, transparent); }
.orb img { width: 34px; height: 34px; object-fit: contain; }
.orb:hover { border-color: var(--w-accent); }
.grades { display: flex; gap: 1px; }
.grade { min-width: 14px; padding: 0 2px; height: 16px; font-family: var(--w-head); font-size: var(--w-fs-xs); line-height: 1; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: 2px; color: var(--w-text-dim); }
.gradeEmpty { opacity: 0.35; text-decoration: line-through; }
.gradeOn { border-color: var(--w-accent); color: var(--w-text); background: var(--w-chip-on, rgba(255, 255, 255, 0.08)); }
.on { opacity: 1; border-color: var(--w-frame-lit, var(--w-accent)); box-shadow: 0 0 0 1px var(--w-frame-lit, var(--w-accent)), 0 0 12px rgba(227, 183, 95, 0.55); background: var(--w-chip-on, transparent); }
.off { opacity: 0.35; }
.main { container-type: inline-size; min-width: 0; display: flex; flex-direction: column; gap: var(--w-s2); }
.picked { border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); padding: var(--w-s2); background: linear-gradient(180deg, rgba(226, 187, 94, 0.07), rgba(0, 0, 0, 0.25)); display: flex; flex-direction: column; gap: var(--w-s1); }
.pickedTop { display: flex; gap: var(--w-s2); align-items: center; }
.help { display: inline-flex; align-items: center; justify-content: center; width: 1.2em; height: 1.2em; border-radius: 50%; border: 1px solid var(--w-border); color: var(--w-text-dim); font-style: normal; font-size: 0.75em; font-weight: 700; cursor: help; vertical-align: middle; }
.help:hover { color: var(--w-text); border-color: var(--w-text-dim); }
.search { width: 100%; padding: 3px var(--w-s2); font-size: var(--w-fs-md); }
.modSearch { width: 16rem; flex: none; }
.pickedName { font-size: var(--w-fs-md); font-weight: 600; display: flex; align-items: center; gap: var(--w-s2); flex-wrap: wrap; }
.omens { display: flex; align-items: center; gap: var(--w-s1); flex-wrap: wrap; }
.omen { width: 30px; height: 30px; display: flex; align-items: center; justify-content: center; overflow: hidden; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); opacity: 0.6; }
.omen img { width: 24px; height: 24px; object-fit: contain; }
.omen:hover { opacity: 1; }
.essence { display: grid; grid-template-columns: auto 13rem minmax(0, 1fr); gap: var(--w-s2); align-items: center; text-align: left; padding: 2px var(--w-s1); border-radius: var(--w-r-sm); border: 1px solid transparent; font-size: var(--w-fs-sm); }
.pickRow { cursor: pointer; }
.pickRow:hover { background: color-mix(in srgb, #c98bff 12%, transparent); }
.essRow { display: grid; grid-template-columns: 1rem minmax(0, 1fr); align-items: center; }
.essRank { padding-left: var(--w-s3); }
.essFold { cursor: pointer; display: flex; justify-content: center; }
/* A section the held currency touches. */
.lit { box-shadow: 0 0 0 1px color-mix(in srgb, var(--w-accent) 70%, transparent), 0 0 12px color-mix(in srgb, var(--w-accent) 25%, transparent); }
.implicitLines { padding: var(--w-s1) var(--w-s2); font-size: var(--w-fs-md); color: var(--w-mod-implicit, #8888ff); }
.addTier { cursor: pointer; }
.addTier:hover { background: color-mix(in srgb, var(--w-up) 12%, transparent); }
.runeChip { display: inline-flex; align-items: center; gap: 4px; margin-top: 2px; }
.vials { display: flex; gap: 2px; flex-wrap: wrap; }
.vial { display: inline-flex; }
.essence:hover { border-color: var(--w-border); }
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
.lord { font-weight: 700; font-size: var(--w-fs-xs); }
.filters { display: flex; align-items: center; gap: var(--w-s1); flex-wrap: wrap; }
.sides { display: grid; grid-template-columns: minmax(0, 1fr); gap: var(--w-s2) var(--w-s4); align-items: start; }
/* Side by side from 36rem (Guy, 17 Dec): the essences left this column, so its rows are short. */
@container (min-width: 36rem) { .sides { grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); } }
.side { display: flex; flex-direction: column; gap: var(--w-s2); min-width: 0; border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: rgba(0, 0, 0, 0.28); padding: 0 var(--w-s2) var(--w-s2); }
.sideHead { display: flex; align-items: center; gap: var(--w-s2); margin: 0 calc(-1 * var(--w-s2)); padding: var(--w-s1) var(--w-s3); font-family: var(--w-head); font-size: var(--w-fs-lg); color: var(--w-gold, #d9b25a); background: linear-gradient(180deg, rgba(226, 187, 94, 0.12), rgba(226, 187, 94, 0.03)); border-bottom: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md) var(--w-r-md) 0 0; }
.sideHead > span:first-child { margin-right: auto; }
.use { font-family: var(--w-num-face, inherit); font-size: var(--w-fs-sm); color: var(--w-text); padding: 0 var(--w-s2); border: 1px solid var(--w-border); border-radius: var(--w-r-pill, 999px); background: rgba(0, 0, 0, 0.3); }
.runeGrid { display: grid; grid-template-columns: repeat(auto-fill, minmax(26rem, 1fr)); column-gap: 1px; background: var(--w-border); }
.runeGrid > .runeRow { background: var(--w-surface, #15120d); border-top: none; }
.group { display: flex; flex-direction: column; border: 1px solid var(--w-border); border-radius: var(--w-r-sm); overflow: hidden; }
.groupHead { --tone: var(--w-text-dim); display: flex; gap: var(--w-s2); align-items: center; padding: 3px var(--w-s2); font-size: var(--w-fs-md); background: color-mix(in srgb, var(--tone) 12%, transparent); border-bottom: 1px solid color-mix(in srgb, var(--tone) 35%, transparent); }
.groupHead b { color: var(--tone); font-weight: 600; }
[data-craft-fold] { cursor: pointer; user-select: none; }
[data-craft-fold]:hover { filter: brightness(1.15); }
.fold { display: inline-flex; width: 1em; margin-right: 2px; }
.shut > :not([data-craft-fold]) { display: none !important; }
.shut.side { padding-bottom: 0; }
.count { font-size: var(--w-fs-xs); line-height: 1.5; min-width: 1.6em; text-align: center; padding: 0 5px; border-radius: var(--w-r-pill, 999px); border: 1px solid color-mix(in srgb, var(--tone) 50%, transparent); color: var(--tone); }
.headNote { margin-left: auto; font-size: var(--w-fs-sm); color: var(--w-text-dim); }
.rowWrap + .rowWrap, .group > .row + .row, .runeRow + .runeRow, .roll + .roll { border-top: 1px solid rgba(255, 255, 255, 0.05); }
.chip { --tone: var(--w-text-dim); justify-self: start; align-self: center; padding: 0 6px; border-radius: var(--w-r-pill, 999px); border: 1px solid color-mix(in srgb, var(--tone) 55%, transparent); background: color-mix(in srgb, var(--tone) 12%, transparent); color: var(--tone); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; max-width: 100%; }
.pill { align-self: center; justify-self: end; padding: 0 6px; border-radius: var(--w-r-pill, 999px); background: rgba(143, 224, 138, 0.1); border: 1px solid rgba(143, 224, 138, 0.35); color: var(--w-up); }
.rowWrap { display: flex; flex-direction: column; }
/* Rows on one line where they can (Guy, 17 Dec): a narrow tier column, the chance as wide as it needs. */
.row { display: grid; grid-template-columns: var(--row-cols, 1em 4.2rem minmax(0, 1fr) minmax(2.6rem, auto)); gap: var(--w-s1) var(--w-s2); align-items: center; font-size: var(--w-fs-md); line-height: 1.3; padding: 3px var(--w-s1); cursor: default; }
/* Lists whose rows never fold drop the caret column (Guy, 20 Dec, pick A). */
.noCaret { --row-cols: 4.2rem minmax(0, 1fr) minmax(2.6rem, auto); }
.row:hover { background: var(--w-row-fade, rgba(255, 255, 255, 0.04)); }
.dimRow { opacity: 0.6; }
.listNote { margin-left: auto; font-family: var(--w-body, inherit); font-size: var(--w-fs-xs); white-space: nowrap; }
/* One list per side: the item's own mods green in place, a lock where a mod can't roll now. */
.onRow { background: linear-gradient(90deg, color-mix(in srgb, var(--w-up) 16%, transparent), color-mix(in srgb, var(--w-up) 4%, transparent)); box-shadow: inset 3px 0 0 var(--w-up); }
.onNote { justify-self: end; font-size: var(--w-fs-xs); color: var(--w-up); }
/* "on item" and "✕ remove" share one cell, so the swap on hover never moves anything */
.canRemove { display: inline-grid; justify-items: end; cursor: pointer; }
.canRemove > .onWord, .canRemove > .rmWord { grid-area: 1 / 1; white-space: nowrap; }
.rmWord { visibility: hidden; color: var(--w-down, #e06c5a); }
.row:hover .canRemove > .onWord, .tier:hover .canRemove > .onWord { visibility: hidden; }
.row:hover .canRemove > .rmWord, .tier:hover .canRemove > .rmWord { visibility: visible; }
.canRemove:hover > .rmWord { text-decoration: underline; }
.lockRow .rowText { color: var(--w-text-dim); }
.lock { justify-self: end; color: #c9a070; font-size: var(--w-fs-xs); cursor: help; padding: 0 4px; }
.essTag { display: inline-flex; align-items: center; justify-content: center; cursor: help; width: 20px; height: 20px; padding: 0; border-radius: 3px; }
.emptySide { padding-bottom: 0; }
.vaalHead { display: inline-flex; align-items: center; gap: var(--w-s1); }
.dataInfo { align-self: center; margin-left: auto; font-family: serif; font-weight: 400; }
/* A group tab: the mods it excludes light up red while it's hovered. */
.grpTab { display: inline-flex; align-items: center; gap: 3px; margin-left: 6px; padding: 0 4px; font-family: var(--w-num, inherit); font-size: var(--w-fs-xs); color: var(--w-text-dim); border: 1px solid var(--w-border); border-radius: var(--w-r-sm); cursor: help; vertical-align: 1px; }
.grpTab:hover { color: #ff9a8a; border-color: #a04a40; }
.clash { box-shadow: inset 0 0 0 1px #c0504a; background: rgba(192, 80, 74, 0.16); }
.clash .rowText { color: #ffb4a8; }
.badge { font-size: var(--w-fs-xs); font-weight: 600; line-height: 1.5; }
.rowText { min-width: 0; overflow-wrap: anywhere; }
.chance { text-align: right; white-space: nowrap; font-size: var(--w-fs-sm); }
.tiers { display: flex; flex-direction: column; margin: 0 var(--w-s2) var(--w-s2) calc(1em + var(--w-s3)); padding: var(--w-s1) var(--w-s2); background: rgba(0, 0, 0, 0.35); border: 1px solid var(--w-border); border-radius: var(--w-r-sm); }
.tier + .tier { border-top: 1px solid rgba(255, 255, 255, 0.04); }
.tier { display: grid; grid-template-columns: 2rem 3.2rem minmax(0, 1fr) 3rem 4.2rem; gap: var(--w-s2); align-items: center; font-size: var(--w-fs-sm); padding: 2px 0; }
.tierOn { background: var(--w-chip-on, rgba(217, 178, 90, 0.12)); }
.barCell { height: 6px; background: var(--w-well, rgba(255, 255, 255, 0.05)); border-radius: 3px; overflow: hidden; }
.fill { display: block; height: 100%; background: var(--w-accent); }
.runeRow { display: grid; grid-template-columns: auto 9rem minmax(0, 1fr) auto; gap: var(--w-s2); align-items: center; padding: 4px var(--w-s2); font-size: var(--w-fs-md); }
.runeRow img { width: 20px; height: 20px; object-fit: contain; }
.runeRow:hover { background: var(--w-row-fade, rgba(255, 255, 255, 0.04)); }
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
.divine { border-collapse: collapse; font-size: var(--w-fs-md); width: 100%; max-width: 46rem; }
.divine th { text-align: right; font-weight: 400; color: var(--w-text-dim); font-size: var(--w-fs-sm); padding: 0 var(--w-s2); }
.divine td { text-align: right; padding: 1px var(--w-s2); border-top: 1px solid var(--w-border); }
.divine td:first-child, .divine th:first-child { text-align: left; }
.roll { display: grid; grid-template-columns: 4rem minmax(0, 1fr) auto; gap: var(--w-s2); align-items: center; font-size: var(--w-fs-md); padding: 4px var(--w-s2); }
.rollBars { display: flex; flex-direction: column; gap: 2px; }
.rollBar { display: grid; grid-template-columns: 7rem 3rem; gap: var(--w-s1); align-items: center; font-size: var(--w-fs-sm); text-align: right; }
.track { position: relative; height: 6px; border-radius: 3px; background: var(--w-well, rgba(255, 255, 255, 0.08)); }
.mark { position: absolute; top: -2px; width: 4px; height: 10px; margin-left: -2px; border-radius: 2px; }
@keyframes slam { 0% { transform: translate(-40%, -40%) scale(1.5); opacity: 1; } 70% { transform: translate(-40%, -40%) scale(0.55); opacity: 1; } 100% { transform: translate(-40%, -40%) scale(0.4); opacity: 0; } }
@keyframes flash { 0%, 40% { background: rgba(226, 187, 94, 0.28); } 100% { background: transparent; } }
@keyframes rise { from { opacity: 0; transform: translateY(6px); } to { opacity: 1; transform: none; } }
@media (prefers-reduced-motion: reduce) { .wellOpt, .slam, .flash { animation: none; } }
</style>
