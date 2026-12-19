<template>
  <!-- The page on the left, its ground in a side panel on the right that
       folds to a strip (Guy's S1, 2026-11-29). -->
  <div :class="[$style.shell, { [$style.embedded]: onlyCat }]">
  <div :class="$style.wrap" class="w-scroll">
    <!-- onlyCat: one section unfolded on the Always on page (Guy's 1A, 2026-11-30), its rows only. -->
    <div v-if="!onlyCat" :class="$style.top" data-goto-spot="loot-on">
      <!-- Short label, the rest on hover (Guy 2026-11-30: less text, detail on hover). -->
      <WToggle v-model="c.on" :aria-label="TOGGLE_NAME" :title="`${TOGGLE_NAME}. ${statusText}`">Prices decide</WToggle>
      <WInfo :text="INFO" />
      <span v-if="!statusOk" class="w-faint text-xs">{{ statusText }}</span>
      <span class="flex-1" />
      <span v-if="kind === 'uniques' && c.slotV !== 1" :class="$style.minLab" data-loot-size-cut :title="`Big uniques count part of their price: 2x2 75%, 2x3 60%, 2x4 50%. Chase and Always sections skip it. ${eff.sizeOn ? 'On' : 'Off'} now.`">Size cut
        <StateChip :model-value="c.sizeCut ?? 'auto'" :options="SIZE_CUTS" :title="`Size cut (${eff.sizeOn ? 'on' : 'off'} now)`" dflt="auto" @update:model-value="v => c.sizeCut = v === 'auto' ? undefined : v as 'on' | 'off'" /></span>
      <WButton v-if="changed" size="sm" variant="ghost" icon="fas fa-undo" aria-label="Defaults" title="Defaults: min price, step prices and section price bias back to the start. Your item edits stay" data-loot-defaults @click="reset" />
    </div>

    <!-- All loot (Guy's H1, 2026-11-28): one card above the page list and the page, so it reads as the global one: Strictness, Maps and the ruler every page and section follows. -->
    <Teleport v-if="!onlyCat" :to="topTo || 'body'" :disabled="!topTo" defer>
    <div :class="$style.allCard" data-loot-all>
    <!-- One line unless opened (Guy 2026-11-28: it took too much room): Strictness, Maps and the step prices; open it to drag the ruler. -->
    <div :class="$style.allLine" data-currency-main-ruler data-currency-all-steps data-currency-min data-goto-spot="own-filter">
      <button type="button" :class="$style.allFold" :aria-expanded="allOpen" :title="`All loot: every page and section, unless it has custom steps${ownCount ? ` (${ownCount} on this page do)` : ''}. Steps start at ${allPrices.map(p => `${p.name} ${p.off ? 'off' : p.price}`).join(', ')}. Click to ${allOpen ? 'fold' : 'open'} the step prices`" data-loot-all-open @click="allOpen = !allOpen"><i class="fas text-xs" :class="allOpen ? 'fa-chevron-down' : 'fa-chevron-right'" /> <b>All loot</b></button>
      <StrictnessSlider :store="store" :config="config" tune />
      <!-- Palette as an icon (Guy 2026-11-30); the native select sits over it, see-through. -->
      <label :class="$style.palBtn" data-goto-spot="palette" :title="`Palette: ${PALETTES.find(p => p.id === (c.palette ?? 'classic'))!.name}. ${PALETTES.find(p => p.id === (c.palette ?? 'classic'))!.desc}`">
        <i class="fas fa-palette" aria-hidden="true" />
        <select :value="c.palette ?? 'classic'" aria-label="Palette" data-loot-palette @change="setPalette(($event.target as HTMLSelectElement).value as Palette)">
          <option v-for="p in PALETTES" :key="p.id" :value="p.id" :title="p.desc">{{ p.name }}</option>
        </select>
      </label>
      <button v-if="ownAll && openAlways" type="button" :class="$style.ownAll" :aria-label="`${ownAll} custom steps`" :title="`Custom steps: ${ownAll} ${ownAll === 1 ? 'page or section' : 'pages and sections'} not on All loot's steps. Strictness still moves them. Click to list`" data-loot-own-all @click="openAlways()"><i class="fas fa-sliders-h" aria-hidden="true" /> {{ ownAll }}</button>
    </div>
    <template v-if="allOpen">
    <StepRuler main toggles :level-name="levelName" :c="c" :eff="eff" :cat="sampleCat" :faint-look="faintSample" :faint-on="c.faint.on" :off="allOff" :samples="stepSample" :built-in="builtInAll" built-in-name="Built-in" :faint-active="faintActive" :others="SAMPLE_CATS.filter(x => x !== sampleCat)"
      @look="setStepPatch" @faint="setFaint" @set="setShown" @toggle="toggleAll" @strictness="backToStrictness(null)" />
    </template>
    </div>
    </Teleport>

    <!-- The category's own bar (Guy 2026-11-28: "1 bar at the top for all loot, then one per category that override it"): a full ruler, All loot's until you drag a handle or click a dot here. -->
    <div v-if="kind !== 'gold' && !onlyCat" :class="$style.pageCard" data-currency-page-ruler>
      <!-- The page's name sits on its bar's line, the how-to in its hover (Guy 2026-11-30). -->
      <span :class="$style.ownHead" :data-currency-page-own="pageCustom ? 'custom' : 'all'">
        <b :title="pageCustom ? `${PAGE_LABEL}: custom steps, instead of All loot's${c.rulers[kind] ? '. Strictness still moves its prices' : ''}` : `${PAGE_LABEL}: same as All loot. Drag a handle or click a dot to give ${KIND_NAME[kind]} custom steps`">{{ PAGE_LABEL }}<i v-if="pageCustom" :class="$style.customDot" role="img" aria-label="custom" /></b>
        <span :class="$style.pageActs">
        <button v-if="c.offBy[kind] != null" type="button" class="w-icon-btn" :title="`${PAGE_LABEL} steps back to All loot's`" :aria-label="`${PAGE_LABEL} steps back to All loot's`" @click="setOff(kind, null)"><i class="fas fa-undo" /></button>
        <button v-if="c.rulers[kind]" type="button" class="w-icon-btn" :title="`${PAGE_LABEL} back to All loot's step prices`" :aria-label="`${PAGE_LABEL} back to All loot's step prices`" data-currency-page-undo @click="setRuler(kind, null)"><i class="fas fa-sliders-h" /></button>
        </span>
      </span>
      <StepRuler toggles :page="kind" :level-name="levelName" :page-name="PAGE_LABEL" :c="c" :eff="eff" :cat="sampleCat" :faint-look="faintSample" :faint-on="c.faint.on" :off="pageOff" :samples="{}" :built-in="builtInPage" built-in-name="All loot's" :faint-active="faintActive" :others="SAMPLE_CATS.filter(x => x !== sampleCat)"
        @look="setStepPatch" @faint="setFaint" @set="(i, v) => setOwn(kind, i, v)" @toggle="togglePageOff" @strictness="backToStrictness(kind)" />
    </div>

    <ExceptionalUniques v-if="showExceptional && !onlyCat" :c="c" />

    <!-- Gold has no price: its page's ruler steps piles by size. -->
    <div v-if="kind === 'gold' && !onlyCat" :class="$style.goldRuler">
      <StepRuler gold toggles page-name="Gold" :c="c" :eff="eff" cat="gold" :faint-look="faintSample" :faint-on="c.faint.on" :off="stepsOffIn(c, 'gold')" :samples="{}" :faint-active="faintActive" @look="setStepPatch" @faint="setFaint" @set="setGold" @toggle="toggleGoldOff" @gold-small="setGoldSmall" />
      <!-- One switch for every gold sound (Guy 2026-11-30). -->
      <WToggle :model-value="c.goldSound !== false" data-loot-gold-sound title="Big and Tink gold piles play a sound of their own (14), which no other drop uses. Smaller piles are always silent" @update:model-value="(v: boolean) => { if (v) delete c.goldSound; else c.goldSound = false }">Gold sound</WToggle>
    </div>

    <slot name="extra" />

    <div v-if="!onlyCat" :class="$style.tools">
      <input v-if="!shared" v-model="query" type="search" placeholder="Find an item" :class="$style.search" aria-label="Find an item">
      <!-- Icons and numbers, the words on hover (Guy 2026-11-30). Edited counts a custom price bias too. -->
      <WChip clickable :active="only === 'all'" title="All items" :aria-label="`All ${rows.length}`" @click="only = 'all'"><i class="fas fa-list" aria-hidden="true" /> {{ rows.length }}</WChip>
      <WChip clickable :active="only === 'shown'" title="Can show" :aria-label="`Can show ${shownCount}`" @click="only = 'shown'"><i class="fas fa-eye" aria-hidden="true" /> {{ shownCount }}</WChip>
      <WChip clickable :active="only === 'hidden'" title="Always hidden: never shows in maps" :aria-label="`Always hidden ${rows.length - shownCount}`" data-currency-hidden @click="only = 'hidden'"><i class="fas fa-eye-slash" aria-hidden="true" /> {{ rows.length - shownCount }}</WChip>
      <WChip clickable :active="only === 'edited'" title="Edited, custom price bias included" :aria-label="`Edited ${editedCount}`" @click="only = 'edited'"><i class="fas fa-pen" aria-hidden="true" /> {{ editedCount }}</WChip>
    </div>

    <div v-if="!rows.length" class="w-faint text-sm">{{ emptyText }}</div>
    <!-- Icons, the words on hover, like the item rows' head (Guy's pick A, WOKEPOET-1093: no uppercase eyebrows). -->
    <div v-else :class="$style.colHead" data-loot-col-head><span /><span /><span /><span title="Looks: the section's label on each step" aria-label="Looks"><i class="fas fa-palette" aria-hidden="true" /></span><span :class="$style.num" title="Shows: how many of its items can show" aria-label="Shows"><i class="fas fa-eye" aria-hidden="true" /></span><span :class="$style.wide" title="By step: its items on each step" aria-label="By step"><i class="fas fa-layer-group" aria-hidden="true" /></span><span title="When they show: by price, always or hidden" aria-label="When they show"><i class="fas fa-sliders-h" aria-hidden="true" /></span></div>
    <Teleport to="body">
      <div v-if="ladTip" :class="$style.ladCard" :style="{ left: `${ladTip.x}px`, top: `${ladTip.y}px` }" data-currency-ladder-card data-no-item-tip="label look samples, not item rows">
        <b>{{ ladTip.name }}: an item on each step</b>
        <div v-for="s in [5, 4, 3, 2, 1]" :key="s" :class="$style.ladLine">
          <span>{{ CSTEP_NAMES[s] }}</span><span v-if="ladTip.picks[s]" :class="$style.ladSample" data-ladder-pick :style="lookOf(currencyFullLook(s as CStep, ladTip.cat, c, { conds: ladTip.picks[s]?.conds, name: ladTip.picks[s]?.name }))">{{ ladTip.picks[s]?.name }}</span><span v-else :class="[$style.ladSample, $style.ladNone]" :style="miniLook(s as 1 | 2 | 3 | 4 | 5, ladTip.cat)">none on this step</span><span :class="$style.num">{{ countOf(ladTip.steps[s] ?? 0, 'item') }}</span>
        </div>
      </div>
    </Teleport>
    <div v-for="g in groups" :key="g.cat.id" :class="$style.cat" :data-currency-cat="g.cat.id">
      <div :class="$style.catHead" role="button" tabindex="0" :aria-expanded="isOpen(g.cat.id)" :data-goto-spot="g.cat.id === 'lgchron' ? 'league-always' : g.cat.id === 'mapend' ? 'map-looks' : g.cat.id === 'jewplain' ? 'jewels-no-price' : g.cat.id === 'orbs' ? 'own-lists' : g.cat.id === 'uniqbossmix' ? 'boss-world' : undefined" @click="toggle(g.cat.id)" @keydown.enter.prevent="toggle(g.cat.id)" @keydown.space.prevent="toggle(g.cat.id)">
        <i class="fas text-xs w-dim" :class="isOpen(g.cat.id) ? 'fa-chevron-down' : 'fa-chevron-right'" />
        <WIcon :src="sectionIcon(g.cat).src ?? undefined" :fallback="sectionIcon(g.cat).fa" :title="g.cat.name" size="sm" />
        <span :class="$style.nameCell"><span :class="$style.catName">{{ g.cat.name }}</span><span v-if="g.edited" :class="$style.edited">{{ g.edited }} custom</span>
          <!-- Guy's H4 + I3 (2026-11-30): the section's settings are two icons that show on hover; one that's set stays lit. -->
          <span :class="$style.secTools" :data-goto-spot="g.cat.id === 'orbs' ? 'section-ruler' : undefined" @click.stop @keydown.enter.stop @keydown.space.stop>
            <button type="button" class="w-icon-btn" :class="{ [$style.lit]: !!c.cats[g.cat.id], [$style.act]: panelIs(g.cat.id, 'look') }" :aria-label="`${g.cat.name} look`" :aria-expanded="panelIs(g.cat.id, 'look')"
              :title="`Look: ${g.cat.name}'s colour, map icon and beam${c.cats[g.cat.id] ? ' (custom)' : ''}`" :data-goto-spot="g.cat.id === 'orbs' ? 'section-look' : undefined" data-currency-cat-look-open @click="openPanel(g.cat.id, 'look')"><i class="fas fa-palette" aria-hidden="true" /></button>
            <button type="button" class="w-icon-btn" :class="{ [$style.lit]: secCustom(g.cat.id), [$style.act]: panelIs(g.cat.id, 'steps') }" :aria-label="`Customize ${g.cat.name}`" :aria-expanded="panelIs(g.cat.id, 'steps')"
              :title="secCustom(g.cat.id) ? `Customize (custom: ${secCustomText(g.cat.id)})` : 'Customize'" :data-custom="secCustom(g.cat.id) ? '' : undefined" data-currency-cat-customize
              :data-goto-spot="g.cat.id === 'orbs' ? 'section-steps' : undefined" @click="openPanel(g.cat.id, 'steps')"><i class="fas fa-sliders-h" aria-hidden="true" /></button>
          </span></span>
        <span :class="$style.ladStrip" data-currency-ladder data-no-item-tip="the section's label looks, named in the hover card" @mouseenter="showLad(g, $event)" @mouseleave="ladTip = null"><i v-for="s in LADDER_STEPS" :key="s" :style="miniLook(s, g.cat.id)">{{ CSTEP_NAMES[s][0] }}</i></span>
        <span :class="$style.count" :title="`${g.shown} of ${g.all} items can show`"><b>{{ g.shown }}</b> of {{ g.all }}</span>
        <span :class="[$style.bar, $style.wide]" data-currency-bar><i v-for="b in barOf(g.steps)" :key="b.step" :class="{ [$style.barOff]: !b.step }" :style="{ flexGrow: b.n, background: b.step ? STEP_CSS[b.step] : undefined }" :title="`${CSTEP_NAMES[b.step]}: ${countOf(b.n, 'item')}`" /></span>
        <span v-if="g.cat.id === 'mapnormal'" :class="$style.mode" data-loot-section-mode data-loot-map-normal-mode data-goto-spot="map-normal-mode" @click.stop @keydown.stop>
          <StateChip :model-value="c.mapNormal ?? 'tier'" :options="NORMAL_MAP_MODES" title="Normal maps" dflt="tier" @update:model-value="v => setMapNormal(v)" /><WInfo :text="NORMAL_MAP_HELP" />
        </span>
        <span v-else :class="$style.mode" data-loot-section-mode>
          <StateChip :model-value="sectionMode(c, g.cat.id)" :options="SECTION_MODES" :title="g.cat.name" :dflt="sectionMode({ catMode: {} }, g.cat.id)" @update:model-value="v => setCatMode(g.cat.id, v)" />
        </span>
      </div>
      <div v-if="isOpen(g.cat.id)" :class="$style.catBody" role="table" :aria-label="`${g.cat.name} and when they show`">
        <div v-if="panelIs(g.cat.id, 'look')" :class="[$style.catLook, $style.secPanel]" data-currency-cat-look>
          <span :class="$style.lookLab" :title="g.sample ? `How a Normal ${g.cat.name} label looks: ${g.sample.name} is on Normal now` : `How a Normal ${g.cat.name} label looks`" data-currency-cat-sample-tip>Look</span>
          <span :class="$style.catSample" data-currency-cat-sample><LabelPreview :text="g.sample?.name ?? catArt(g.cat.id)" :actions="[]" :style-override="currencyFullLook(2, g.cat.id, c, { conds: g.sample?.conds, name: g.sample?.name })" visibility="Show" :extras="false" :scale="0.75" /></span>
          <template v-if="g.cat.id === 'uniqchase'">
            <span :class="$style.lookLab">Style</span>
            <select :value="chaseLookOf(c.chaseLook).id" :class="$style.sel2" aria-label="Chase uniques style" title="The ground, edge and icon colour every chase base gets" data-loot-chase-look
              @change="setChaseLook(($event.target as HTMLSelectElement).value)">
              <option v-for="l in CHASE_LOOKS" :key="l.id" :value="l.id">{{ l.name }}</option>
            </select>
          </template>
          <template v-if="kindOf(g.cat.id) === 'maps'">
            <span :class="$style.lookLab">Style</span>
            <select :value="c.mapLook ?? 'tint'" :class="$style.sel2" aria-label="Special maps style" :title="MAP_STYLES.find(m => m.id === (c.mapLook ?? 'tint'))!.desc + '. One style for every special map.'" data-loot-map-look
              @change="setMapLook(($event.target as HTMLSelectElement).value as MapStyle)">
              <option v-for="m in MAP_STYLES" :key="m.id" :value="m.id" :title="m.desc">{{ m.name }}</option>
            </select>
          </template>
          <span :class="$style.lookLab">Colour</span>
          <input type="color" :value="hexOf(catColour(g.cat.id, c).rgb)" :class="$style.swatch" :aria-label="`${g.cat.name} colour`" :title="`${g.cat.name} colour`"
            @change="setCatLook(g.cat.id, { text: [...rgbOf(($event.target as HTMLInputElement).value), 255] })">
          <span :class="$style.lookLab" title="Map icon and beam">Icon</span>
          <select :value="catColour(g.cat.id, c).shape" :class="$style.sel2" :aria-label="`${g.cat.name} map icon shape`" :title="`${g.cat.name} map icon shape`"
            @change="setCatIcon(g.cat.id, { shape: ($event.target as HTMLSelectElement).value })">
            <option v-for="sh in ICON_SHAPES" :key="sh" :value="sh">{{ shapeGlyph(sh) }} {{ sh }}</option>
          </select>
          <select :value="catColour(g.cat.id, c).color" :class="$style.sel2" :aria-label="`${g.cat.name} map icon and beam colour`" :title="`${g.cat.name} map icon and beam colour`"
            @change="setCatIcon(g.cat.id, { color: ($event.target as HTMLSelectElement).value })">
            <option v-for="col in POE_COLOURS" :key="col" :value="col" :style="{ color: col.toLowerCase() }">● {{ col }}</option>
          </select>
          <button v-if="c.cats[g.cat.id]" type="button" class="w-icon-btn" :title="`${g.cat.name} back to its own colours`" :aria-label="`Reset ${g.cat.name} colours`" @click="setCatLook(g.cat.id, null)"><i class="fas fa-undo" /></button>
          <!-- Size, edge, ground, sound and beam too (Guy 2026-11-30, full section looks). -->
          <LookBox v-if="g.cat.id !== 'mapnormal'" :class="$style.secLookBox" :base="secLookBase(g.cat.id, g.sample?.conds)" :after="currencyFullLook(2, g.cat.id, c, { conds: g.sample?.conds, name: g.sample?.name })" :look="c.cats[g.cat.id]" :text="g.sample?.name ?? catArt(g.cat.id)" :scope="`every item in ${g.cat.name}`" back-to="its own colours"
            data-currency-cat-look-box @patch="p => setCatLook(g.cat.id, p)" @reset="setCatLook(g.cat.id, null)" />
        </div>
        <div v-if="panelIs(g.cat.id, 'steps')" :class="$style.secPanel" data-currency-cat-customize-panel>
          <StepRuler v-if="g.cat.id !== 'gold'" toggles :level-name="levelName" :page-name="g.cat.name" :c="c" :eff="eff" :cat="g.cat.id" :faint-look="faintSample" :faint-on="c.faint.on" :off="stepsOffIn(c, g.cat.id)" :samples="{}" :built-in="builtInSec(g.cat.id)" :built-in-name="`${secBase}'s`" :bias="c.bias[g.cat.id] ?? 100" own-cat
            :faint-active="faintActive" :others="SAMPLE_CATS.filter(x => x !== g.cat.id)" @look="setStepPatch" @faint="setFaint" @bias="n => setBias(g.cat.id, n)" @cat-icon="p => setCatIcon(g.cat.id, p)"
            @set="(i, v) => setOwn(g.cat.id, i, v)" @toggle="s => toggleSecOff(g.cat.id, s)" @strictness="backToStrictness(g.cat.id)" />
          <div v-else :class="$style.secLine">
            <span :class="$style.lookLab">Steps</span>
            <label v-for="s in [1, 2, 3, 4]" :key="s" :class="$style.offTog"><input type="checkbox" :checked="!stepsOffIn(c, g.cat.id).includes(s)" :aria-label="`Show ${CSTEP_NAMES[s]} in ${g.cat.name}`" @change="toggleSecOff(g.cat.id, s)"> {{ CSTEP_NAMES[s] }}</label>
          </div>
          <div v-if="g.cat.id !== 'gold'" :class="$style.secLine">
            <span :class="$style.lookLab" title="Every item in this section counts at this share of its price. An item's own bias is on its Alt + F card">Price bias</span>
            <BiasSlider :model-value="c.bias[g.cat.id] ?? 100" :label="`${g.cat.name} price bias`" :disabled="biasDead(g.cat.id) || sectionMode(c, g.cat.id) === 'off'" data-cat-bias @update:model-value="n => setBias(g.cat.id, n)" />
            <span v-if="secStateText(g.cat.id)" class="w-faint text-xs" :title="secStateTip(g.cat.id)" data-cat-custom-state>{{ secStateText(g.cat.id) }}</span>
            <button v-if="secCustom(g.cat.id)" type="button" class="w-icon-btn" :title="`${g.cat.name}: steps, step prices and price bias back to ${secBase}'s`" :aria-label="`${g.cat.name} back to ${secBase}'s`" data-cat-custom-reset @click="resetSec(g.cat.id)"><i class="fas fa-undo" aria-hidden="true" /></button>
          </div>
        </div>
        <!-- Guy's A (2026-11-30): icons over the item columns, kept on top while the rows scroll. -->
        <div v-if="kind !== 'gold'" :class="[$style.row, $style.rowHead]" data-loot-row-head>
          <span />
          <span><i class="fas fa-eye" title="Click a row's spot here: the price decides, hidden, or always shown (pinned)" aria-label="Shows" /></span>
          <span :class="$style.price" title="Price for one, poe.ninja" aria-label="Price"><WIcon currency="Chaos Orb" size="sm" /></span>
          <span />
          <span title="Its step by pile size, from 1 to a full stack. Hover a piece for its sizes" aria-label="Step by pile size"><i class="fas fa-layer-group" aria-hidden="true" /> 1 &#8594; full</span>
          <span />
        </div>
        <template v-for="sg in g.subs" :key="sg.id">
        <div v-if="sg.name" :class="$style.subHead" :data-currency-sub="sg.name">
          <span :class="$style.subFold" role="button" tabindex="0" :aria-expanded="isOpen(`${g.cat.id}/${sg.name}`)"
            @click="toggle(`${g.cat.id}/${sg.name}`)" @keydown.enter.prevent="toggle(`${g.cat.id}/${sg.name}`)" @keydown.space.prevent="toggle(`${g.cat.id}/${sg.name}`)">
            <i class="fas text-xs w-dim" :class="isOpen(`${g.cat.id}/${sg.name}`) ? 'fa-chevron-down' : 'fa-chevron-right'" />
            <span v-item-tip="g.cat.id === 'jewclus' && sg.name !== 'Any size' ? { name: sg.name } : null" :class="$style.subName">{{ sg.name }}</span>
            <span :class="$style.count">{{ sg.shown }} of {{ sg.all.length }} show</span>
            <span :class="$style.bar" :style="{ width: '8rem' }" data-currency-bar><i v-for="b in barOf(stepsOf(sg.all))" :key="b.step" :class="{ [$style.barOff]: !b.step }" :style="{ flexGrow: b.n, background: b.step ? STEP_CSS[b.step] : undefined }" :title="`${CSTEP_NAMES[b.step]}: ${countOf(b.n, 'item')}`" /></span>
          </span>
          <span class="flex-1" />
          <span :class="$style.whole">{{ kind === 'gems' ? 'Whole band' : g.cat.id === 'jewclus' ? 'Whole size' : 'Whole tier' }}
            <StateChip :model-value="sg.step" :options="sg.step === 'mixed' ? [...SECTION_MODES, MIXED] : SECTION_MODES" :title="`Every ${sg.name} item`" dflt="auto" data-loot-whole-mode @update:model-value="v => setSubMode(sg.all, v)" /></span>
        </div>
        <template v-for="r in (sg.name && !isOpen(`${g.cat.id}/${sg.name}`) ? [] : sg.rows)" :key="r.it.name">
          <!-- Guy's D1: a line where one of an item stops reaching a step. -->
          <div v-if="sg.cuts.get(r.it.name)" :class="$style.cut" :title="cutTip(sg.cuts.get(r.it.name)!)" data-loot-step-cut>
            <span :class="$style.cutChip" :style="miniLook(sg.cuts.get(r.it.name)!.step, g.cat.id)">{{ CSTEP_NAMES[sg.cuts.get(r.it.name)!.step] }}</span>
            <span v-if="sg.cuts.get(r.it.name)!.price != null" :class="$style.cutPrice">{{ chaosText(sg.cuts.get(r.it.name)!.price!) }}</span>
          </div>
          <WItemRow :item="tipOf(r.it)" :class="[$style.row, { [$style.sel]: sel === r.it.name, [$style.never]: r.never }]" role="row" action="pick" :data-currency-item="r.it.name" @pick="sel = sel === r.it.name ? null : r.it.name">
            <span :class="$style.name"><button v-if="r.it.type !== 'gold'" type="button" :class="[$style.state, $style['st_' + r.state]]" :disabled="rowLocked(r.it)" :aria-label="`${rowName(r.it)}: ${STATE_WORDS[r.state]}. Click for ${STATE_WORDS[nextState(r)]}`"
              :title="rowTip(r)" :data-loot-row-state="r.state" :data-loot-unique-on="kind === 'uniques' ? '' : undefined" :data-goto-spot="r.it.name === focusItem ? 'loot-pin' : undefined" @click.stop="cycleRow(r)" @keydown.stop><i :class="STATE_ICON[r.state]" aria-hidden="true" /></button><span v-else :class="$style.state" /><button v-if="kind === 'cards'" type="button" :class="[$style.star, { [$style.starOn]: c.items[r.it.name]?.min }]" :aria-pressed="!!c.items[r.it.name]?.min"
              :aria-label="`Collecting ${r.it.name}`" title="Collecting: every stack shows as at least Normal" data-loot-collect @click.stop="toggleCollect(r.it.name)" @keydown.stop><i class="fas fa-star" aria-hidden="true" /></button>{{ rowName(r.it) }}<span v-if="gemCorrupted(r.it)" :class="$style.corr" title="Corrupted: this price is for a corrupted gem of this level and quality"><WIcon currency="Vaal Orb" size="sm" />Corrupted</span><span v-if="r.it.top" :class="$style.uniqTop" :title="r.it.of && r.it.of > 1 ? `The most valuable of ${r.it.of} uniques that drop on it` : 'The unique that drops on it'"> · {{ r.it.top }}<template v-if="r.it.of && r.it.of > 1"> +{{ r.it.of - 1 }}</template></span><span v-if="r.it.avg && r.it.of && r.it.of > 1" :class="$style.uniqTop" :title="`Priced by an average drop: each of the ${r.it.of} uniques that drop on it, counted by how often it turns up`"> · average of {{ r.it.of }}</span><span v-if="r.it.uniques?.some(u => u.out)" :class="$style.uniqTop" title="You left these out of the average"> · left out: {{ r.it.uniques.filter(u => u.out).map(u => u.name).join(', ') }}</span><span v-if="r.it.chase" :class="$style.uniqTop" :title="`The rarest kind of unique (T0): it doesn't count in the average; the base shows in Chase uniques with its own look`"> · chase: {{ r.it.chase.map(x => `${x.name} ${chaosText(x.chaos)}`).join(', ') }}</span><span v-if="c.slotV === 1 && slotsOf(r.it) > 1" :class="$style.uniqTop" :title="`Takes ${slotsOf(r.it)} slots: it shows from ${slotWeightText(r.it)} times Small's price`"> · {{ r.it.size }}</span><span v-if="sizeCutNow(r.it, eff) < 1" :class="$style.uniqTop" :title="`Size cut: a ${r.it.size} item counts ${Math.round(sizeCutNow(r.it, eff) * 100)}% of its price`"> · {{ r.it.size }} · {{ Math.round(sizeCutNow(r.it, eff) * 100) }}%</span><span v-if="r.pinned" :class="$style.edited" data-loot-pinned> · always</span><span v-if="r.bias" :class="$style.edited"> · bias {{ r.bias }}</span><span v-else-if="r.edited && !r.onlyPin" :class="$style.edited"> edited</span></span>
            <span :class="$style.price" data-loot-price :title="fixedOf(r.it, c.items[r.it.name], sectionMode(c, r.it.cat)) != null ? 'No price: a filter can\'t see which implicit or mods it has, so it shows at a set step. Set a step or price to change it' : r.it.type === 'gold' ? 'No price: the Gold ruler steps each pile by its size' : r.it.own ? 'Your price' : r.it.none ? (isPoe2Loot() ? 'No price now or last league: always shown. Set a step or price to change it' : `No price now or last league: counts as ${lootPriceText(1)}. Set a step or price to change it`) : r.it.free ? `No price on poe.ninja: counts as ${lootPriceText(1)}` : r.it.why ? `${r.it.why}. Set a step or price to change it` : r.it.est ? 'No usable price: a guess. Set a step or price to change it' : r.it.held ? heldTitle(r.it.held) : 'poe.ninja'">
              <template v-if="r.it.type === 'gold'">by size</template><template v-else-if="fixedOf(r.it, c.items[r.it.name], sectionMode(c, r.it.cat)) != null"><WPrice :chaos="null" none="No price: a filter can't see which implicit or mods a jewel has, so it shows at a set step" /></template><template v-else-if="r.it.none"><WPrice :chaos="null" none="No price on poe.ninja now or last league" /></template><template v-else>{{ chaosText(r.it.chaos) }}</template>
            </span>
            <!-- The price's tag in its own column, so every price's digits line up (Guy's pick, WOKEPOET-1093). -->
            <span :class="$style.est"><template v-if="r.it.type !== 'gold' && fixedOf(r.it, c.items[r.it.name], sectionMode(c, r.it.cat)) == null && !r.it.none"><template v-if="r.it.est">est.</template><span v-else-if="r.it.held" data-loot-held :title="heldTitle(r.it.held)">{{ r.it.held.review ? 'waits' : r.it.held.kept ? 'kept' : r.it.held.snoozed != null ? 'later' : 'held' }}<template v-if="r.it.held.live > 0 && r.it.held.ref"> · now {{ chaosText(r.it.chaos * r.it.held.live / r.it.held.ref) }}</template></span></template></span>
            <span v-if="r.segs" :class="$style.stack" :title="r.pills.map(p => p.text).join(' · ')" role="img" :aria-label="r.pills.map(p => p.text).join(', ')" data-loot-stack-bar>
              <span :class="$style.stackBar"><i v-for="(sg, j) in r.segs" :key="j" :class="{ [$style.segOff]: !sg.step || sg.off, [$style.segPin]: r.pinnable && !r.pinned && !sg.step && !sg.off }" :style="{ width: `${r.widths![j]}%`, ...(sg.step && !sg.off ? segLook(sg.step, r.it.cat) : {}) }" :title="segText(sg, CSTEP_NAMES, r.under, r.why) + (r.pinnable && !r.pinned && !sg.step && !sg.off ? `. Click to always show ${rowName(r.it)} (at least Small)` : '')" :data-loot-pin-seg="r.pinnable && !r.pinned && !sg.step && !sg.off ? '' : undefined" data-tip-now @click="e => { if (r.pinnable && !r.pinned && !sg.step && !sg.off) { e.stopPropagation(); togglePin(r.it.name) } }">{{ sg.step && !sg.off ? CSTEP_NAMES[sg.step][0] : '' }}</i></span>
              <span v-if="r.note" :class="$style.stackNote">{{ r.note }}</span>
              <span v-else-if="r.it.full >= 2" :class="$style.stackNote">1–{{ Math.floor(r.it.full).toLocaleString() }}</span>
            </span>
            <span v-else :class="$style.pills">
              <span v-for="p in r.pills" :key="p.text" :class="$style.pill" :style="{ background: STEP_CSS[p.step], color: p.step >= 3 ? '#140f08' : '#efe4cc' }">{{ p.text }}</span>
            </span>
            
            <i class="fas fa-pen w-faint" :class="$style.pen" aria-hidden="true" />
          </WItemRow>
          <!-- Guy's L1 (2026-11-30): the row opens the Alt+F card's body under it. -->
          <div v-if="sel === r.it.name" :class="$style.rowBody" data-currency-editor data-goto-spot="loot-kit">
            <CurrencyCard :store="store" :config="config" :name="r.it.bt ?? r.it.name" :stack="r.it.full" :row="baseByName.get(r.it.name) ?? r.it" in-row />
          </div>
        </template>
        </template>
      </div>
    </div>
    <slot name="after" />
  </div>
  <aside v-if="!onlyCat && (PILES[kind] || baseItems.length)" :class="[$style.side, { [$style.shut]: !groundOpen }]" data-loot-page-preview>
    <button v-if="!groundOpen" type="button" :class="$style.strip" title="Open the drops preview: how this page's loot drops as it is now" aria-label="Open Drops preview" data-loot-ground-open @click="groundOpen = true">
      <i class="fas fa-chevron-left text-xs" aria-hidden="true" /><span>Drops preview</span>
    </button>
    <div v-else :class="$style.sideIn" class="w-scroll">
      <MapsPile v-if="PILES[kind]" :doc="store.doc.value" :priced="pricedNames" :pile="PILES[kind]!.pile" :hint="PILES[kind]!.hint" @go="goTo">
        <template #bar><button type="button" class="w-icon-btn" :aria-label="`${PAGE_LABEL} legend`" title="Legend: every class from Small to Tink, with its map icon" data-loot-legend-open @click="askLegend(kind)"><i class="fas fa-book-open" aria-hidden="true" /></button><button type="button" class="w-icon-btn" :class="$style.fold" title="Fold the drops preview to a strip" aria-label="Fold Drops preview" data-loot-ground-fold @click="groundOpen = false"><i class="fas fa-chevron-right" /></button></template>
      </MapsPile>
      <CurrencyPile v-else :items="items" :cfg="eff" :faint="faintActive" :tip="tipOf" @go="goTo">
        <template #bar><button type="button" class="w-icon-btn" :aria-label="`${PAGE_LABEL} legend`" title="Legend: every class from Small to Tink, with its map icon" data-loot-legend-open @click="askLegend(kind)"><i class="fas fa-book-open" aria-hidden="true" /></button><button type="button" class="w-icon-btn" :class="$style.fold" title="Fold the drops preview to a strip" aria-label="Fold Drops preview" data-loot-ground-fold @click="groundOpen = false"><i class="fas fa-chevron-right" /></button></template>
      </CurrencyPile>
    </div>
  </aside>
  </div>
</template>

<script setup lang="ts">
import { isPoe2Loot, lootPriceText } from './loot-game'
import ExceptionalUniques from './ExceptionalUniques.vue'
import { LEVEL_NAMES } from './strictness'
import { defineAsyncComponent } from 'vue'
import { LOOT_STEP_CSS } from './step-css'
import { NORMAL_MAP_MODES } from './map-classes'
// Currency weights (beta, currency-weights.ts), Guy's design A (2026-11-27):
// the steps and where they start, one ground pile, then every item in its
// category, each with the stack it needs for each step and an editor.
import { computed, nextTick, onBeforeUnmount, ref, watch, inject } from 'vue'
import type { Ref } from 'vue'
import { closeOnHide } from './close-on-hide'
import { WButton, WChip, WIcon, WInfo, WItemRow, WPrice, WToggle, vItemTip } from '../ui'
import CurrencyPile from './CurrencyPile.vue'
import { lootTipRef } from './base-tip'
import { clusterPricesFor } from './cluster-ninja'
import MapsPile from './MapsPile.vue'
import { jewelPile } from './jewel-pile'
import { leaguePile } from './league-pile'
import type { MapDrop } from './map-pile'
import StateChip from './StateChip.vue'
import { countOf } from './store'
import { sectionIcon } from './section-icons'
import { SECTION_MODES } from './section-modes'
import LabelPreview from './LabelPreview.vue'
import LookBox from './LookBox.vue'
import type { FilterCondition } from './parse'
import StepRuler from './StepRuler.vue'
import BiasSlider from './BiasSlider.vue'
import StrictnessSlider from './StrictnessSlider.vue'
import { allOpen } from './all-open'
import { groundOpen } from './ground-open'
import { ICON_SHAPES, POE_COLOURS, shapeGlyph } from './colours'
import type { StylePatch } from './edits'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import { CHASE_LOOKS, chaseLookOf } from './unique-classes'
import { MAP_STYLES, PALETTES } from './currency-weights'
import { heldTitle, withHold } from './step-hold'
import { cycleEdit, pinEdit, pinnable, pinnedOf, rowState, withoutOff } from './row-pin'
import type { RowState } from './row-pin'
import { cssColour } from './label-style'
import { askLegend } from './legend-ask'
import type { MapStyle, Palette } from './currency-weights'
import { segText, segWidths, stackSegs } from './stack-bar'
import { alwaysLists } from './always-on'
import { tuning } from './tuning'
import { rulerSmallMult, stepDown, withEdit, CSTEP_NAMES, ALL_CATEGORIES, kindOf, SUBGROUPS, catColour, currencyFullLook, subgroupOf, CURRENCY_TYPE, LINE_MAX, LINE_MIN, catMult, currencyItems, defaultCurrency, offSteps, pileSteps, stacksFor, stepOfPile, levelOf, strictMult, scaled, faintLook, faintOn, forcedHidden, fixedOf, sectionMode, sizeCutNow, stepStarts, stepsOffIn, slotMult, slotsOf, slotWeight, shownLevel, startCapped } from './currency-weights'
import type { CStep, CurrencyItem, ItemEdit, LootKind, SectionMode } from './currency-weights'
import { cardFacts, loadCardFacts } from './card-facts'
import { loadOwnTables, ownTables } from './own-lists'
import { gemBand, gemLinesOf } from './gem-classes'
// Normal maps' Show it help (kept in this file: help-format reads it here).
const NORMAL_MAP_HELP = `Normal maps' Show it:
- **From tier**: the tier slider decides (Loot › Maps).
- **By price estimate**: each tier by its price; the slider is greyed.
- **Always show** / **Always hide**: every tier.
- A tier row set to Always show or Always hide wins over all of these.`

const props = withDefaults(defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  // The Loot tab's class: Currency or Fragments, one engine and one ladder.
  kind?: LootKind
  // An item to open and scroll to (Alt+F's "Open on the Loot tab").
  focusItem?: string | null
  // Where the All loot card goes (the Loot tab's top, above its page list);
  // unset, it stays at the top of this page (Equipment's Special gear).
  topTo?: string
  // Only this section, unfolded, with no page bar or side panel (Always on).
  onlyCat?: string
}>(), { kind: 'currency', focusItem: null, topTo: undefined, onlyCat: undefined })
const KIND_NAME: Record<LootKind, string> = { currency: 'currency', gold: 'gold', fragments: 'fragments', cards: 'divination cards', uniques: 'uniques', gems: 'gems', maps: 'special maps', jewels: 'jewels', league: 'league items', special: 'special gear', flasks: 'life and mana flasks' }
const CATS = computed(() => ALL_CATEGORIES.filter(x => props.onlyCat ? x.id === props.onlyCat : kindOf(x.id) === props.kind))
// The "?" (help format A: a lead line and bullets, checked by help-format.test.ts).
const BY = 'poe.ninja price'
const INFO = props.kind === 'gold'
  ? `In maps (area level 68+), a gold pile shows by its size, in place of NeverSink's tiers.
- Slide where each step starts on the **ruler**: bigger piles get a louder step.
- **Strictness** scales every size.
- Untick **Show** on a step to hide its piles.
- The section's chip sets **Hide**, **By price** or **Always**.

Only this profile. Your own rules, build rules and presets still win.`
  : `In maps (area level 68+), ${KIND_NAME[props.kind]} show by ${BY}, in place of NeverSink's tiers.
${props.kind === 'currency' || props.kind === 'fragments' || props.kind === 'cards' ? '- A stack counts at its whole price. Big stacks of cheap items count less.' : ''}
- Under the **line** it hides. Above it, each step starts at the price you set.
- A step's dot on the ruler hides it everywhere. A section can set its own.
- Each section's chip sets **Hide**, **By price** or **Always**, and a **Price bias**.
- [[Click]] an item to set its step, price or look by hand.
- No solid price: a guess, marked **est.** None at all: **no price**.

Only this profile. Your own rules, build rules and presets still win.`

const c = computed(() => props.config.presets.currency)
// PoE 2's Uniques page: the exceptional unique multipliers.
const showExceptional = computed(() => props.kind === 'uniques' && isPoe2Loot())
// Pages and sections whose steps or ruler win over All loot (Guy's K2): said
// on the All loot line, a click opens Always on.
const ownAll = computed(() => alwaysLists(c.value, props.store.currencyItems.value).shown.find(g => g.id === 'ownsteps')?.rows.length ?? 0)
const openAlways = inject<(() => void) | null>('lootOpenAlways', null)
const STEP_CSS = LOOT_STEP_CSS

// The ruler hands back a price as shown (after Strictness); store it as yours.
// The Gold ruler shows sizes after Strictness: take it off again.
function setGold (i: number, shown: number) {
  // From Very strict Small gold is squeezed onto Normal: the first handle is Normal's.
  if (i === 0 && !c.value.goldSmall && (eff.value.level ?? 0) >= tuning().goldSmallOffFrom) i = 1
  const gold = [...c.value.gold]
  gold[i] = Math.max(1, Math.round(shown / mult.value))
  for (let j = i + 1; j < 5; j++) gold[j] = Math.max(gold[j], gold[i])
  for (let j = i - 1; j >= 0; j--) gold[j] = Math.min(gold[j], gold[i])
  c.value.gold = gold
}
function setShown (i: number, shown: number) {
  // The ruler shows the picked section's prices: take its Strictness off too.
  const n = Number((shown / stepDiv(i) / catMult(c.value, sampleCat.value)).toPrecision(3))
  if (i === 0) {
    c.value.line = Math.min(LINE_MAX, Math.max(LINE_MIN, n))
    return
  }
  const k = i - 1
  const from = [...c.value.from] as typeof c.value.from
  from[k] = Math.min(1e6, Math.max(0.01, n))
  // Each step starts at or above the one below it, and at or below the one above.
  for (let j = k + 1; j < 4; j++) from[j] = Math.max(from[j], from[k])
  for (let j = k - 1; j >= 0; j--) from[j] = Math.min(from[j], from[k])
  c.value.from = from
}

// The items as the filter lists them, with prices before any of yours; while
// off, read from the filter as it is.
const baseItems = computed<CurrencyItem[]>(() => {
  const doc = props.store.doc.value
  const lookup = props.store.prices.lootLookup.value
  if (!doc || !lookup) return []
  if (props.kind === 'cards') loadCardFacts()
  loadOwnTables()
  return withHold(currencyItems({ ...doc, blocks: doc.blocks.filter(b => b.type !== CURRENCY_TYPE) }, lookup, {}, cardFacts.value, props.kind === 'gems' ? gemLinesOf(props.store.prices.items.value) : null, ownTables.value, props.kind === 'jewels' ? clusterPricesFor(props.store.prices.currentLeague.value) : null), props.store.stepHold.value, props.store.prices.doubt).filter(it => props.onlyCat ? it.cat === props.onlyCat : kindOf(it.cat) === props.kind)
})
// The row editor is the Alt+F card's body (lazy, like the card).
const CurrencyCard = defineAsyncComponent(() => import('./CurrencyCard.vue'))
const baseByName = computed(() => new Map(baseItems.value.map(i => [i.name, i])))
// With your own prices on top.
const items = computed<CurrencyItem[]>(() => baseItems.value.map(it => withEdit(it, c.value.items[it.name])))
// Pages whose ground drops real items of every kind (a row name isn't a label).
const PILES: Partial<Record<LootKind, { pile?: (seed: number) => MapDrop[], hint?: string }>> = {
  maps: {},
  // PoE 1's ground piles (abyss and cluster jewels, Heist): not PoE 2's.
  ...(isPoe2Loot() ? {} : {
    jewels: { pile: jewelPile, hint: 'click a jewel to open its row' },
    league: { pile: leaguePile, hint: 'click an item to open its row' }
  })
}
// Each row's and ground label's tooltip: a unique base lists its uniques.
const tipOf = (it: CurrencyItem) => lootTipRef(it, props.store.prices.breakdown.value, props.config.safetyNet.minChaos)
// The Maps page's ground opens a priced map (a blighted tier) on click.
const pricedNames = computed(() => new Set(baseItems.value.map(it => it.name)))
// A gem row: "Eclipse Support 4/23", with a Corrupted mark instead of a bare "c".
const gemVariant = (it: CurrencyItem) => it.type === 'gems' && it.bt && it.name.startsWith(`${it.bt} `) ? it.name.slice(it.bt.length + 1) : null
function gemCorrupted (it: CurrencyItem): boolean {
  const v = gemVariant(it)
  return v != null && gemBand(v)?.corrupted === true
}
function rowName (it: CurrencyItem): string {
  // A cluster row sits in its size's fold: the size isn't said again.
  if (it.cat === 'jewclus') return it.name.replace(/^(Large|Medium|Small) Cluster Jewel, /, '')
  return gemCorrupted(it) ? it.name.replace(/c$/, '') : it.name
}

// Every section: Hide / By price / Always (Guy 2026-11-27; words W1 2026-11-28).
function setMapNormal (v: string) {
  if (v === 'auto' || v === 'always' || v === 'off') c.value.mapNormal = v
  else delete c.value.mapNormal
}
function setCatMode (cat: string, v: string) {
  const next = Object.fromEntries(Object.entries(c.value.catMode).filter(([k]) => k !== cat))
  if (v !== sectionMode({ catMode: {} }, cat)) next[cat] = v as SectionMode
  c.value.catMode = next
}
// Faint (Guy's T1): on below a Strictness you choose.
const faintActive = computed(() => faintOn(startCapped(props.store.liveCurrency.value, props.store.doc.value?.strictness ?? null), props.store.doc.value?.strictness ?? null))
const faintSample = computed(() => faintLook(catColour(sampleCat.value, c.value).rgb))

interface Pill { step: CStep, text: string }
function pillsOf (stacks: Array<number | null>, edit: ItemEdit | undefined, it: CurrencyItem, off: number[]): Pill[] {
  const under = forcedHidden(it, c.value) || !faintActive.value ? 'Hidden' : 'Faint'
  if (stacks.every(k => k == null)) return [{ step: 0, text: edit?.step === 0 ? 'Hidden, set by you' : sectionMode(c.value, it.cat) === 'off' && under === 'Hidden' ? 'Hidden, section off' : `${under} at any stack` }]
  if (edit?.step != null) return [{ step: edit.step, text: `${CSTEP_NAMES[edit.step]} at any stack, set by you` }]
  const fx = fixedOf(it, edit, sectionMode(c.value, it.cat))
  if (fx != null) return [{ step: fx, text: CSTEP_NAMES[fx] }]
  const out: Pill[] = []
  if (stacks[0] != null && stacks[0] > 1) out.push({ step: 0, text: stacks[0] === 2 ? `${under} at 1` : `${under} 1–${stacks[0] - 1}` })
  stacks.forEach((k, i) => {
    if (k == null) return
    const next = stacks.slice(i + 1).find(v => v != null)
    if (next === k) return
    const from = k === 1 ? 'any' : `${k.toLocaleString()}+`
    // A step turned off: those piles hide.
    if (off.includes(i + 1)) out.push({ step: 0, text: `Hidden ${from} (${CSTEP_NAMES[i + 1]} off)` })
    else out.push({ step: (i + 1) as CStep, text: `${CSTEP_NAMES[i + 1]} ${from}` })
  })
  return out
}

const rows = computed(() => items.value
  .map(it => {
    const stacks = stacksFor(it, eff.value)
    const edit = c.value.items[it.name]
    const off = offSteps(it, eff.value)
    const pills = pillsOf(stacks, edit, it, off)
    // The stack bar (Guy's C3): gold keeps its size chips; a step or Off set
    // by hand keeps its words beside the bar.
    const segs = it.type === 'gold' ? null : stackSegs(stacks, off, it.full)
    // Words beside the bar when a rule, not the price, decides: a step or
    // Off set by hand, a section off, a row's set step (jewels, special gear).
    const ruled = stacks.every(k => k == null) && /set by you|section off/.test(pills[0]?.text ?? '')
    const hand = edit?.step != null || ruled || fixedOf(it, edit, sectionMode(c.value, it.cat)) != null
    const faint = faintActive.value && !forcedHidden(it, c.value)
    const shows = pileSteps(stacks, off).some(([, , hidden]) => !hidden)
    return { it, one: stepOfPile(stacks, 1, off), shows, never: !shows && !faint && !pinnedOf(edit), pinned: pinnedOf(edit), state: rowState(edit), onlyPin: pinnedOf(edit) && Object.keys(edit ?? {}).length === 1, pinnable: pinnable(edit, { gold: it.type === 'gold', fixed: fixedOf(it, withoutOff(edit), sectionMode(c.value, it.cat)) != null }), under: faint ? 'Faint' : 'hidden', why: ruled ? pills[0].text : '', pills, segs, widths: segs ? segWidths(segs) : null, note: hand ? pills[0].text : '', edited: edit != null, bias: biasText(edit?.mult) }
  })
  .sort((x, y) => y.it.chaos - x.it.chaos || x.it.name.localeCompare(y.it.name)))
const shownCount = computed(() => rows.value.filter(r => r.shows).length)
const editedCount = computed(() => rows.value.filter(r => r.edited).length)
// An item's own Price bias as the Alt+F card words it ("+25%"), or ''.
function biasText (m: number | undefined) {
  const p = m == null ? 100 : Math.round(m * 100)
  return p === 100 ? '' : `${p}%`
}

// On the Loot tab the editor's toolbar search filters this page (Guy's pick
// A, WOKEPOET-1093); elsewhere (Equipment's Special gear) the page keeps its own box.
const toolbarSearch = inject<Ref<string> | null>('lootSearch', null)
const shared = !!toolbarSearch && !!props.topTo && !props.onlyCat
const query = shared ? toolbarSearch! : ref('')
const only = ref<'all' | 'shown' | 'hidden' | 'edited'>('all')
const visible = computed(() => {
  const q = query.value.trim().toLowerCase()
  return rows.value.filter(r =>
    (!q || r.it.name.toLowerCase().includes(q)) &&
    (only.value === 'all' ||
      (only.value === 'shown' && r.shows) ||
      (only.value === 'hidden' && !r.shows) ||
      (only.value === 'edited' && r.edited)))
})

const groups = computed(() => CATS.value.map(cat => {
  const all = rows.value.filter(r => r.it.cat === cat.id)
  const rowsHere = visible.value.filter(r => r.it.cat === cat.id)
  const names = SUBGROUPS[cat.id]
  const subs = names
    ? names.map(name => {
        const inSub = all.filter(r => subgroupOf(r.it.name, cat.id) === name)
        const here = rowsHere.filter(r => subgroupOf(r.it.name, cat.id) === name)
        return { id: name, name, all: inSub, shown: inSub.filter(r => r.shows).length, step: wholeStep(inSub), rows: here, cuts: cutsOf(here, cat.id) }
      }).filter(sg => sg.rows.length)
    : [{ id: '', name: '', all, shown: 0, step: 'auto', rows: rowsHere, cuts: cutsOf(rowsHere, cat.id) }]
  return { cat, all: all.length, shown: all.filter(r => r.shows).length, edited: all.filter(r => r.edited).length, rows: rowsHere, subs, steps: stepsOf(all), sample: normalSample(all) }
}).filter(g => g.rows.length))

type Row = (typeof rows.value)[number]
// Guy's D1 (2026-11-30): rows run priciest first, so a line goes above the
// first row where one of an item no longer reaches a step, with that step and
// the price it starts at. Rows a rule decides (a step by hand, a set step)
// don't count. Uniques get no price: slots and the size cut make one number wrong.
interface Cut { step: 1 | 2 | 3 | 4 | 5, price: number | null }
function cutsOf (list: Row[], cat: string): Map<string, Cut> {
  const out = new Map<string, Cut>()
  if (props.kind === 'gold') return out
  const starts = stepStarts(eff.value, cat)
  const off = stepsOffIn(c.value, cat)
  const seen = new Set<number>()
  let prev: number | null = null
  for (const r of list) {
    if (r.note || !r.segs?.length) continue
    // Only rows whose price decides where one lands: a supply, Collecting, a
    // floor, a guess or the size cut put others out of price order.
    const worth = r.it.chaos * sizeCutNow(r.it, eff.value)
    let byPrice = 0
    for (let k = starts.length; k >= 1; k--) if (worth >= starts[k - 1]) { byPrice = k; break }
    const s = r.segs[0].step
    if (s !== byPrice || r.it.est) continue
    if (prev != null && s < prev && !seen.has(prev)) {
      seen.add(prev)
      // A step turned off hides what lands on it: no line for it.
      if (!off.includes(prev)) out.set(r.it.name, { step: prev as Cut['step'], price: props.kind === 'uniques' ? null : starts[prev - 1] ?? null })
    }
    prev = s
  }
  return out
}
const cutTip = (k: Cut) => k.price != null ? `Above: one shows as at least ${CSTEP_NAMES[k.step]}. Below: one is under ${chaosText(k.price)}` : `Above: one shows as at least ${CSTEP_NAMES[k.step]}. Below: one doesn't`
// Guy's L1: the section's Look shows an item that's on Normal now (the middle
// one by price), or the section's own art when none is.
function normalSample (list: Row[]): CurrencyItem | null {
  const at = list.filter(r => r.one === 2 && !r.note).map(r => r.it).sort((a, b) => a.chaos - b.chaos)
  return at.length ? at[Math.floor(at.length / 2)] : null
}
// Show it for every item of a sub-group (Guy's M2): the one they all have,
// 'mixed' when they differ.
const MIXED = { value: 'mixed', label: 'Mixed', desc: 'Its items are set differently.', dot: 'var(--w-faint)', hollow: true }
const modeOf = (e: ItemEdit | undefined) => e?.step === 0 ? 'off' : (e?.step ?? 0) > 0 || (e?.supply === 1 && e?.step == null) ? 'always' : 'auto'
function wholeStep (list: Row[]): string {
  const modes = new Set(list.map(r => modeOf(c.value.items[r.it.name])))
  return modes.size === 1 ? [...modes][0] : 'mixed'
}
// Sets Show it on every item of a sub-group; their other edits stay.
function setSubMode (list: Row[], v: string) {
  if (v === 'mixed') return
  const next = { ...c.value.items }
  for (const r of list) {
    const rest = Object.fromEntries(Object.entries(next[r.it.name] ?? {}).filter(([k, x]) => k !== 'step' && !(k === 'supply' && x === 1))) as ItemEdit
    next[r.it.name] = v === 'off' ? { ...rest, step: 0 } : v === 'always' ? { ...rest, supply: 1 } : rest
  }
  c.value.items = Object.fromEntries(Object.entries(next).filter(([, e]) => Object.keys(e).length))
}

// Folded by default; a search or a filter chip opens what it finds.
const open = ref(new Set<string>(props.onlyCat ? [props.onlyCat] : props.kind === 'gold' ? ['gold'] : []))
const filtering = computed(() => query.value.trim() !== '' || only.value !== 'all')
const isOpen = (id: string) => filtering.value || open.value.has(id)
// One open settings panel at a time, under its section's header (Guy's H4).
const secOpen = ref<{ cat: string, p: 'look' | 'steps' } | null>(null)
const panelIs = (cat: string, p: 'look' | 'steps') => secOpen.value?.cat === cat && secOpen.value.p === p && isOpen(cat)
function openPanel (cat: string, p: 'look' | 'steps') {
  // A folded section opens on its panel; an open one toggles the panel.
  if (!isOpen(cat)) { secOpen.value = { cat, p }; toggle(cat); return }
  secOpen.value = panelIs(cat, p) ? null : { cat, p }
}
// Price bias counts only on price steps: not under custom step prices (the section's or the page's), not on Gold.
const biasDead = (cat: string) => !!c.value.rulers[cat] || !!c.value.rulers[props.kind] || cat === 'gold'
const secBase = computed(() => c.value.offBy[props.kind] != null || c.value.rulers[props.kind] ? PAGE_LABEL : 'All loot')
const secCustom = (cat: string) => c.value.offBy[cat] != null || !!c.value.rulers[cat] || (c.value.bias[cat] ?? 100) !== 100
function secCustomText (cat: string) {
  const off = c.value.offBy[cat]
  return [off != null ? (off.length ? `${off.map(s => CSTEP_NAMES[s]).join(', ')} off` : 'every step on') : '', c.value.rulers[cat] ? 'step prices' : '', (c.value.bias[cat] ?? 100) !== 100 ? `price bias ${c.value.bias[cat]}%` : ''].filter(Boolean).join(', ')
}
// A short label only (Guy 2026-11-30: no hint sentences); the why on hover.
function secStateText (cat: string) {
  if (c.value.rulers[cat]) return 'Custom step prices'
  if (c.value.rulers[props.kind]) return `${PAGE_LABEL} step prices`
  if (sectionMode(c.value, cat) === 'off') return 'Hidden'
  return secCustom(cat) ? 'Custom' : ''
}
function secStateTip (cat: string) {
  if (c.value.rulers[cat]) return 'Strictness still moves them; price bias not used'
  if (c.value.rulers[props.kind]) return `${PAGE_LABEL} has custom step prices: price bias not used`
  if (sectionMode(c.value, cat) === 'off') return 'Price bias not used while hidden'
  return secCustom(cat) ? secCustomText(cat) : undefined
}
function resetSec (cat: string) {
  setOff(cat, null)
  if (c.value.rulers[cat]) setRuler(cat, null)
  setBias(cat, 100)
}
function toggle (id: string) {
  const next = new Set(open.value)
  if (next.has(id)) next.delete(id)
  else next.add(id)
  open.value = next
}

const sel = ref<string | null>(null)
// Once its item is listed (prices can come in after the tab opens).
let focused: string | null = null
watch([() => props.focusItem, () => items.value.length], ([name]) => {
  if (!name) { focused = null; return }
  if (name === focused || !items.value.some(i => i.name === name)) return
  focused = name
  goTo(name).catch(() => {})
}, { immediate: true })
async function goTo (name: string) {
  const it = items.value.find(i => i.name === name)
  if (!it) return
  query.value = ''
  only.value = 'all'
  // Its sub-fold too (essences by tier), or the row isn't on the page.
  const sub = subgroupOf(it.name, it.cat)
  open.value = new Set([...open.value, it.cat, ...(sub ? [`${it.cat}/${sub}`] : [])])
  sel.value = name
  await nextTick()
  document.querySelector(`[data-currency-item="${CSS.escape(name)}"]`)?.scrollIntoView({ block: 'center', behavior: 'smooth' })
}

// The strictness multiplier: the player's own, or NeverSink's level's.
const level = computed(() => levelOf(props.store.doc.value?.strictness ?? null))
// League start mode's cap on, as the filter uses it.
const mult = computed(() => startCapped(props.store.liveCurrency.value, props.store.doc.value?.strictness ?? null).mult ?? strictMult(level.value))
// What Strictness does to a ruler price: per slot only Small (0) follows it;
// before, every step did.
// The times Small's price a big item needs (PoE 2: the square root of its slots).
const slotWeightText = (it: CurrencyItem) => { const w = slotWeight(it); return Number.isInteger(w) ? String(w) : w.toFixed(1) }
const stepDiv = (i: number) => c.value.slotV === 1 ? (i ? 1 : slotMult(liveLevel.value)) : mult.value
// League start mode's cap on (store.liveCurrency).
const eff = computed(() => scaled(props.store.liveCurrency.value, props.store.doc.value?.strictness ?? null))
const liveLevel = computed(() => shownLevel(startCapped(props.store.liveCurrency.value, props.store.doc.value?.strictness ?? null), props.store.doc.value?.strictness ?? null))
// PoE 2's pages sample their own sections.
const SAMPLE_CATS2: Partial<Record<LootKind, string[]>> = { jewels: ['jewels2'], league: ['relics2', 'logbook2'], gems: ['gemskill2', 'gemspirit2', 'gemsup2'] }
const SAMPLE_CATS = (isPoe2Loot() ? SAMPLE_CATS2[props.kind] : undefined) ?? ({ gold: ['gold'], maps: ['mapblight', 'mapravaged'], jewels: ['jewabyss', 'jewplain'], league: ['lgexped', 'lgheist', 'lgviscera'], special: ['sgveil', 'sgmods', 'sginfl'], flasks: ['flasklife'], gems: ['gemexc', 'gemawk', 'gemtrans', 'gemsup', 'gemskill'], uniques: ['uniqplain', 'uniqvar', 'uniqearly', 'uniqboss', 'uniqfoul'], cards: ['cardcur', 'carduniq', 'cardgem', 'cardgear', 'cardmap'], fragments: isPoe2Loot() ? ['frag2', 'tablets2', 'keys2'] : ['invites', 'uber', 'shaper', 'crests', 'emblems'] } as Partial<Record<LootKind, string[]>>)[props.kind] ?? (isPoe2Loot() ? ['orbs2', 'essences2', 'omens2', 'catalysts2'] : ['orbs', 'essences', 'oils', 'fossils', 'catalysts'])
// The colours the step ruler shows.
const sampleCat = ref(SAMPLE_CATS[0])
// Each step card's sample: an item of the picked category that one of shows
// at that step, the one in the middle of the step's price range (Guy: the
// sample should be something that really lands there).
const stepSample = computed(() => {
  const out: Record<number, string> = {}
  for (const s of [1, 2, 3, 4, 5]) {
    const at = rows.value.filter(r => r.one === s && !c.value.items[r.it.name]?.step)
    const pool = at.filter(r => r.it.cat === sampleCat.value)
    const list = (pool.length ? pool : at).map(r => r.it).sort((a, b) => a.chaos - b.chaos)
    if (list.length) out[s] = list[Math.floor(list.length / 2)].name
  }
  return out
})
const catArt = (id: string) => ALL_CATEGORIES.find(x => x.id === id)?.art ?? id
function loudOnly (p: StylePatch): StylePatch {
  const out: StylePatch = {}
  if (p.fontSize !== undefined) out.fontSize = p.fontSize
  if (p.sound !== undefined) out.sound = p.sound
  if (p.effect !== undefined) out.effect = p.effect
  if (p.icon !== undefined) out.icon = p.icon
  return out
}
// A section's own ruler (Guy's pick A): starts where its steps are now
// (main ruler × its bias), before Strictness; undo returns to the main one.
function setRuler (cat: string, r: number[] | null) {
  const next = Object.fromEntries(Object.entries(c.value.rulers).filter(([k]) => k !== cat))
  if (r) next[cat] = r
  c.value.rulers = next
}
// The Strictness level's name, for the rulers' hover on a step it puts off.
const levelName = computed(() => LEVEL_NAMES[liveLevel.value])
// A step turned on under Strictness (its ruler's line lowered to it), off
// again: the ruler's line goes back to where Strictness puts it.
function backToStrictness (key: string | null) {
  const d = defaultCurrency().line
  if (!key) { c.value.line = d; return }
  const r = c.value.rulers[key]
  if (!r) return
  // What this ruler falls back to without its own (a section: its page's
  // ruler, else All loot's with its bias); its line is Strictness's.
  const page = key === props.kind
  const rest = Object.fromEntries(Object.entries(c.value.rulers).filter(([k]) => k !== key))
  const plain = stepStarts({ ...c.value, line: d, rulers: rest }, page ? '' : key)
  const line = plain[0]
  const next = [line, ...r.slice(1).map(v => Math.max(v, line))]
  setRuler(key, next.every((v, n) => Math.abs(v - plain[n]) < 1e-9) ? null : next)
}
// The ruler hands back a price after Strictness: stored before it.
function setOwn (cat: string, i: number, shown: number) {
  const r = [...(c.value.rulers[cat] ?? stepStarts(c.value, cat))]
  const div = c.value.slotV === 1 ? (i ? 1 : rulerSmallMult(cat, liveLevel.value)) : stepDiv(i)
  r[i] = Math.min(1e6, Math.max(0.01, Number((shown / div).toPrecision(3))))
  for (let j = i + 1; j < 5; j++) r[j] = Math.max(r[j], r[i])
  for (let j = i - 1; j >= 0; j--) r[j] = Math.min(r[j], r[i])
  setRuler(cat, r)
}

// Steps off (Guy's H1, 2026-11-28): the ruler's dots are All loot's, every
// page and section; a section's own Steps row is that section's only. No
// page level: a page's steps saved before go to each of its sections that
// had none, the first time the page opens.
const allOff = computed(() => c.value.offBy.all ?? [])
// The folded All loot line's step prices, after Strictness; a step turned
// off everywhere is left out.
// Each shows as its own label (Guy 2026-11-28: colour coded, labels not
// numbers); a step off everywhere is struck through, as on the ruler.
const allPrices = computed(() => stepStarts({ ...eff.value, rulers: {} }).map((v, i) => ({ step: (i + 1) as CStep, name: CSTEP_NAMES[i + 1], price: chaosText(v), off: allOff.value.includes(i + 1) })))
// A step turned on or off on All loot goes to every page and section that
// sets its own steps too (Guy 2026-11-30: Normal off on All loot, yet single
// tattoos still showed Normal from the Tattoos section's own list); a list
// left the same as the one above it follows again.
function toggleAll (s: number) {
  c.value.offBy = stepDown(c.value.offBy, 'all', s, !allOff.value.includes(s))
}
// The page's own steps (Guy 2026-11-28 brought the page bar back): All
// loot's until you change them; back to the same as All loot follows it again.
const PAGE_LABEL = KIND_NAME[props.kind].replace(/^./, x => x.toUpperCase())
const pageOff = computed(() => c.value.offBy[props.kind] ?? allOff.value)
function togglePageOff (s: number) {
  const next = stepDown({ ...c.value.offBy, [props.kind]: [...pageOff.value] }, props.kind, s, !pageOff.value.includes(s))
  c.value.offBy = next
}
const ownCount = computed(() => CATS.value.filter(x => c.value.offBy[x.id] != null || c.value.rulers[x.id]).length)
const flip = (list: readonly number[], s: number) => list.includes(s) ? list.filter(x => x !== s) : [...list, s].sort((a, b) => a - b)
function setOff (key: string, list: number[] | null) {
  const next = Object.fromEntries(Object.entries(c.value.offBy).filter(([k]) => k !== key))
  if (list) next[key] = list
  c.value.offBy = next
}
// Back to the same steps as All loot: follows it again.
// Gold's steps on and off: its own list, or All loot's when it's the same.
// Gold's Small squeezed out by Strictness: turned on again, or back to Strictness.
function setGoldSmall (on: boolean) {
  if (on) c.value.goldSmall = true
  else delete c.value.goldSmall
}
function toggleGoldOff (s: number) {
  const list = flip(stepsOffIn(c.value, 'gold'), s)
  setOff('gold', list.join() === allOff.value.join() ? null : list)
}
function toggleSecOff (cat: string, s: number) {
  if (cat === 'gold') { toggleGoldOff(s); return }
  const list = flip(stepsOffIn(c.value, cat), s)
  setOff(cat, list.join() === pageOff.value.join() ? null : list)
}
// Step looks: loudness only, for every category (Guy's L1); the ruler step
// popover's edits (null: back to built-in).
function setStepPatch (s: number, p: StylePatch | null) {
  setStepLook(s, p && { ...c.value.steps[String(s)], ...loudOnly(p) })
}
function setFaint (p: Partial<typeof c.value.faint>) {
  c.value.faint = { ...c.value.faint, ...p }
}
// What each ruler's start prices are without your change there (after
// Strictness): All loot's built-in, a page's All loot's, a section's its page's.
const builtInAll = computed(() => {
  const d = defaultCurrency()
  return stepStarts({ ...scaled({ ...props.store.liveCurrency.value, line: d.line, from: d.from }, props.store.doc.value?.strictness ?? null), rulers: {} }, sampleCat.value)
})
const builtInPage = computed(() => stepStarts({ ...eff.value, rulers: {} }, props.kind))
function builtInSec (cat: string) {
  return stepStarts({ ...eff.value, rulers: Object.fromEntries(Object.entries(eff.value.rulers).filter(([k]) => k !== cat)) }, cat)
}
function setStepLook (s: number, p: StylePatch | null) {
  const next = Object.fromEntries(Object.entries(c.value.steps).filter(([k]) => k !== String(s)))
  if (p && Object.keys(p).length) next[String(s)] = p
  c.value.steps = next
}
// Category colours: the colour, the map icon's shape and the icon and beam colour.
// A section's look without its own patch (the look box's "before").
function secLookBase (id: string, conds?: FilterCondition[]): StylePatch {
  const cats = Object.fromEntries(Object.entries(c.value.cats).filter(([k]) => k !== id))
  return currencyFullLook(2, id, { ...c.value, cats }, { conds })
}
function setCatLook (id: string, p: StylePatch | null) {
  const next = Object.fromEntries(Object.entries(c.value.cats).filter(([k]) => k !== id))
  if (p) next[id] = { ...c.value.cats[id], ...p }
  c.value.cats = next
}
const SIZE_CUTS = [
  { value: 'auto', label: 'Auto', desc: 'On from Strict (×1.25) up.', dot: 'var(--w-gold)' },
  { value: 'on', label: 'On', desc: 'Big uniques always count part of their price.', dot: 'var(--w-gold-hi)' },
  { value: 'off', label: 'Off', desc: 'Every unique counts its whole price.', dot: 'var(--w-faint)', hollow: true }
]
// The Chase uniques style: a picked style drops your own colours for the section.
function setChaseLook (id: string) {
  c.value.chaseLook = id
  setCatLook('uniqchase', null)
}
// The palette (Guy 2026-11-29): Classic, the default, or Colourful.
function setPalette (id: Palette) {
  if (id === 'classic') delete c.value.palette
  else c.value.palette = id
}
// The special maps style, one for every map kind; the tinted card is the default.
function setMapLook (id: MapStyle) {
  if (id === 'tint') delete c.value.mapLook
  else c.value.mapLook = id
}
function setCatIcon (id: string, p: { shape?: string, color?: string }) {
  const cur = catColour(id, c.value)
  setCatLook(id, { icon: { size: 1, color: p.color ?? cur.color, shape: p.shape ?? cur.shape } })
}
const hexOf = (rgb: number[]) => '#' + rgb.slice(0, 3).map(v => v.toString(16).padStart(2, '0')).join('')
const rgbOf = (hex: string): [number, number, number] => [1, 3, 5].map(i => parseInt(hex.slice(i, i + 2), 16)) as [number, number, number]

// The section's look from Small to Tink, as a strip on its header (Guy
// 2026-11-29, idea 8).
const LADDER_STEPS = [1, 2, 3, 4, 5] as const
// Items per step, Hidden first (Guy's R2: one even bar per section).
function stepsOf (list: Array<{ one: number }>): number[] {
  const n = [0, 0, 0, 0, 0, 0]
  for (const r of list) n[r.one] = (n[r.one] ?? 0) + 1
  return n
}
// The bar's pieces, loudest first, empty steps left out.
function barOf (steps: number[]) {
  return steps.map((n, step) => ({ step, n })).filter(b => b.n > 0).reverse()
}
// The swatches' hover card (Guy's L2): each step's name, its look and how many items are on it.
// Each step shows a real item of the section that lands on it (Guy 2026-11-29): the middle one by price, so it's typical.
const ladTip = ref<{ name: string, cat: string, picks: Array<CurrencyItem | null>, steps: number[], x: number, y: number } | null>(null)
onBeforeUnmount(closeOnHide(() => { ladTip.value = null }))
function showLad (g: { cat: { id: string, name: string }, steps: number[] }, e: MouseEvent) {
  const r = (e.currentTarget as HTMLElement).getBoundingClientRect()
  const here = rows.value.filter(x => x.it.cat === g.cat.id)
  const picks = [0, 1, 2, 3, 4, 5].map(s => { const at = here.filter(x => x.one === s); return at.length ? at[Math.floor(at.length / 2)].it : null })
  ladTip.value = { name: g.cat.name, cat: g.cat.id, picks, steps: g.steps, x: Math.max(8, Math.min(window.innerWidth - 340, r.left)), y: r.bottom + 6 }
}
function miniLook (s: 1 | 2 | 3 | 4 | 5, cat: string) {
  return lookOf(currencyFullLook(s, cat, c.value))
}
// Guy's Y: a stack bar piece in its step's label look; Hidden keeps the stripes.
function segLook (s: CStep, cat: string) {
  const l = lookOf(currencyFullLook(s, cat, c.value))
  return { background: l.background === 'transparent' ? '#2a261e' : l.background, color: l.color, boxShadow: `inset 0 0 0 1px ${l.borderColor}` }
}
function lookOf (l: ReturnType<typeof currencyFullLook>) {
  return { background: l.background ? cssColour(l.background) : 'transparent', borderColor: l.border ? cssColour(l.border) : 'transparent', color: l.text ? cssColour(l.text) : 'inherit' }
}
function setBias (cat: string, v: number) {
  const next = Object.fromEntries(Object.entries(c.value.bias).filter(([k]) => k !== cat))
  if (v !== 100) next[cat] = v
  c.value.bias = next
}

// Collecting (Guy's star N): the card shows at least Normal, at any stack.
function toggleCollect (name: string) {
  const { min, ...rest } = c.value.items[name] ?? {}
  setEdit(name, min ? (Object.keys(rest).length ? rest : null) : { ...rest, min: 2 })
}
// Always show (Guy's pin, 2026-12-15, WOKEPOET-1004): every stack shows, at
// least Small, whatever its price or Strictness. The same as the editor's
// stack of 1. Pinning a row you'd unticked shows it again (row-pin.ts).
function togglePin (name: string) {
  setEdit(name, pinEdit(c.value.items[name]))
}
// Every row's tick box (Guy 2026-11-28, the Jewels way on every section):
// the header decides for all rows; untick hides this one (its own Off,
// which wins over the section's Always), ticked again it follows the
// header. A section on Hide greys the boxes out, unless the row has its
// own rule that shows it (its own step, Always or Collecting).
const ownShow = (e: ItemEdit | undefined) => e?.supply === 1 || (e?.step != null && e.step !== 0) || !!e?.min
function rowLocked (it: CurrencyItem): boolean {
  const e = c.value.items[it.name]
  return sectionMode(c.value, it.cat) === 'off' && e?.step !== 0 && !ownShow(e)
}
function rowOn (it: CurrencyItem): boolean {
  return c.value.items[it.name]?.step !== 0 && !rowLocked(it)
}
function rowTip (r: { it: CurrencyItem, state: RowState, pinnable: boolean }): string {
  if (rowLocked(r.it)) return 'This section is on Hide. Set its header to show its rows'
  const now = r.state === 'hidden' ? 'Hidden by you' : r.state === 'always' ? 'Always shows: every stack, at least Small, at every Strictness' : 'Shows in maps as its price decides'
  return `${now}. Click: ${STATE_WORDS[nextState(r)]}`
}
// The row's one state spot (Guy's pick, WOKEPOET-1093): price, hidden, always.
const STATE_WORDS: Record<RowState, string> = { price: 'the price decides', hidden: 'hidden by you', always: 'always shows (pinned)' }
const STATE_ICON: Record<RowState, string> = { price: 'fas fa-eye', hidden: 'fas fa-eye-slash', always: 'fas fa-thumbtack' }
function nextState (r: { state: RowState, pinnable: boolean }): RowState {
  return r.state === 'price' ? 'hidden' : r.state === 'hidden' && r.pinnable ? 'always' : 'price'
}
function cycleRow (r: { it: CurrencyItem, pinnable: boolean }) {
  if (rowLocked(r.it)) return
  setEdit(r.it.name, cycleEdit(c.value.items[r.it.name], r.pinnable))
}
function setEdit (name: string, e: ItemEdit | null) {
  const next = Object.fromEntries(Object.entries(c.value.items).filter(([k]) => k !== name))
  if (e) next[name] = e
  c.value.items = next
}

const emptyText = computed(() => {
  const what = props.kind === 'currency' ? 'currency' : KIND_NAME[props.kind]
  if (!props.store.doc.value) return `Load a NeverSink filter to see its ${what}.`
  if (!props.store.prices.lookup.value) return 'Waiting for prices from poe.ninja.'
  // Gem rows come from poe.ninja's gem prices, not from the filter.
  if (props.kind === 'gems') return 'No gem prices from poe.ninja yet.'
  if (props.kind === 'maps') return 'No blighted map prices from poe.ninja yet.'
  return `No ${what} found in this filter.`
})
const statusText = computed(() => {
  if (!c.value.on) return 'Off: NeverSink decides'
  const n = props.store.currencyRules.value
  if (!n) return props.store.prices.lookup.value ? 'No rules written' : 'Waiting for prices: NeverSink decides meanwhile'
  const kb = Math.max(1, Math.round(props.store.currencyChars.value / 1024))
  return `${n.toLocaleString()} rules · ${kb} KB`
})
// Rules written: the count moves into the toggle's hover. Off or waiting stays on the line.
const statusOk = computed(() => c.value.on && props.store.currencyRules.value > 0)
const TOGGLE_NAME = props.kind === 'currency' ? 'Prices decide endgame currency' : `Prices decide endgame currency and ${KIND_NAME[props.kind]}`
// The page has custom steps (a step turned off here, or custom step prices).
const pageCustom = computed(() => !!c.value.rulers[props.kind] || c.value.offBy[props.kind] != null)

const changed = computed(() => {
  const d = defaultCurrency()
  const mine = (o: Record<string, unknown>) => Object.keys(o).some(k => catIds.value.has(k))
  return mine(c.value.catMode) || c.value.faint.on !== d.faint.on || c.value.faint.until !== d.faint.until || c.value.line !== d.line || c.value.from.some((v, i) => v !== d.from[i]) || mine(c.value.bias) || Object.keys(c.value.steps).length > 0 || mine(c.value.cats) || mine(c.value.offBy) || mine(c.value.rulers) || c.value.mult != null
})
// This class's categories: Defaults leaves the other classes' sections (and
// the League items' Offs) as they are.
const catIds = computed(() => new Set(CATS.value.map(x => x.id)))
function reset () {
  const d = defaultCurrency()
  const others = <T>(o: Record<string, T>) => Object.fromEntries(Object.entries(o).filter(([k]) => !catIds.value.has(k)))
  // Your item edits are a list you built: Defaults keeps them. The steps are shared by every class.
  Object.assign(c.value, { line: d.line, from: d.from, bias: others(c.value.bias), steps: d.steps, cats: others(c.value.cats), offBy: others(c.value.offBy), rulers: others(c.value.rulers), mult: d.mult, catMode: others(c.value.catMode), faint: d.faint })
}

const chaosText = lootPriceText
</script>

<style module>
.allLine { display: flex; align-items: center; gap: 4px 10px; flex-wrap: wrap; }
.allFold { display: inline-flex; align-items: center; gap: 5px; background: none; border: 0; padding: 0; color: var(--w-text); cursor: pointer; font-size: var(--w-fs-sm); }
.shell { display: flex; flex: 1 1 auto; min-height: 0; max-height: min(40rem, calc(78vh / var(--w-ui-scale, 1))); }
:global([data-w-sized]) .shell { max-height: none; }
.shell.embedded, :global([data-w-sized]) .shell.embedded { max-height: 24rem; }
/* The ground's own panel: full height beside the page, scrolls on its own. */
.side { flex: 0 1 22rem; min-width: 14rem; display: flex; border-left: 1px solid var(--w-line); background: var(--w-panel); }
.side.shut { flex-basis: auto; min-width: 0; }
.sideIn { flex: 1 1 auto; min-width: 0; padding: 6px 8px 10px; }
.strip { display: flex; flex-direction: column; align-items: center; gap: 8px; padding: 10px 5px; background: none; border: 0; color: var(--w-accent, #c8a565); cursor: pointer; font-family: var(--w-font-display, inherit); }
.strip:hover { background: var(--w-panel-2); }
.strip span { writing-mode: vertical-rl; }
.fold { order: -1; }
.pageCard { display: flex; align-items: center; gap: 10px; padding: 4px 8px 2px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); }
.pageCard > .ownHead { flex: none; flex-direction: column; align-items: flex-start; gap: 2px; }
.pageCard > :last-child { flex: 1; min-width: 0; }
.pageActs { display: flex; gap: 2px; }
.allCard { display: flex; flex-direction: column; gap: 6px; padding: 5px 10px; border: 1px solid var(--w-accent, #c8a565); border-radius: var(--w-r-sm); background: var(--w-panel); }
.wrap {
  flex: 1 1 auto;
  /* The ruler needs 34rem: on a narrow window the ground panel gives way first. */
  min-width: min(36rem, 100%);
  min-height: 0;
  padding: 6px var(--w-pad) 10px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.top, .tools { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.search {
  flex: 0 1 12rem;
  background: var(--w-panel-2);
  border: 1px solid var(--w-line);
  border-radius: var(--w-r-sm);
  color: inherit;
  padding: 1px 6px;
}
.cat { border: 1px solid var(--w-line); border-radius: var(--w-r-sm); max-width: 60rem; }
.count { font-size: var(--w-fs-xs); color: var(--w-dim); white-space: nowrap; font-variant-numeric: tabular-nums; text-align: right; }
.count b { color: var(--w-fg); font-weight: 600; }
/* Guy's R2: every part of a section row in a fixed column, so the rows line up.
   The bar is the only column that stretches; on a narrow page it and the tags drop out. */
.catHead, .colHead { display: grid; grid-template-columns: 10px 18px minmax(7rem, 14rem) calc(5.6rem * var(--w-text-scale, 1)) calc(4.2rem * var(--w-text-scale, 1)) minmax(4rem, 1fr) calc(10.5rem * var(--w-text-scale, 1)); align-items: center; column-gap: 10px; padding: 4px 8px; }
.catHead { cursor: pointer; }
.colHead { padding-block: 0; color: var(--w-faint, #7d735f); font-size: var(--w-fs-xs); max-width: 60rem; }
.colHead > span[title] { cursor: help; }
.colHead > span { white-space: nowrap; overflow: hidden; }
.num { text-align: right; font-variant-numeric: tabular-nums; }
.cat, .colHead { container-type: inline-size; }
@container (max-width: 34rem) {
  .catHead, .colHead { grid-template-columns: 10px 18px minmax(4rem, 1fr) calc(5.6rem * var(--w-text-scale, 1)) calc(4.2rem * var(--w-text-scale, 1)) 0 calc(10.5rem * var(--w-text-scale, 1)); column-gap: 8px; }
  .wide { visibility: hidden; }
}
.mode { min-width: 0; overflow: hidden; display: flex; }
.nameCell { display: flex; align-items: baseline; gap: 8px; min-width: 0; overflow: hidden; }
.nameCell > span:not(:first-child) { flex: 0 1 auto; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.nameCell > span.secTools { flex: none; display: inline-flex; gap: 1px; margin-left: auto; overflow: visible; align-self: center; }
.secTools button { opacity: 0; transition: opacity .12s; padding: 1px 3px; }
.catHead:hover .secTools button, .secTools:focus-within button, .secTools .lit, .secTools .act, .secTools[data-goto-flashed] button, .secTools button[data-goto-flashed] { opacity: 1; }
.secTools .lit { color: var(--w-accent); }
.secTools .act { color: var(--w-accent); background: var(--w-panel-2); }
.secPanel { margin: 2px 0 4px; padding: 6px 8px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); background: var(--w-panel-2); }
div.secPanel:not(.catLook) { display: flex; flex-direction: column; gap: 4px; }
.secLine { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; }
.bar { display: flex; height: 10px; border-radius: 2px; overflow: hidden; background: var(--w-panel-2); min-width: 0; }
.bar i { display: block; flex: 1 1 0; min-width: 2px; height: 100%; border-right: 1px solid var(--w-panel); }
.bar i:last-child { border-right: 0; }
.barOff { background: repeating-linear-gradient(135deg, #3a352b 0 3px, #2a261e 3px 6px); }
.ladCard { position: fixed; z-index: 1000; pointer-events: none; display: flex; flex-direction: column; gap: 4px; padding: 7px 9px; background: var(--w-bg, #0f0e0b); border: 1px solid var(--w-frame, #5a4f39); border-radius: var(--w-r-sm); font-size: var(--w-fs-sm); box-shadow: 0 4px 16px #0008; }
.ladCard > b { color: var(--w-gold, #c8a565); font-weight: 600; }
.ladLine { display: grid; grid-template-columns: 3.6rem auto 4.5rem; align-items: center; gap: 8px; color: var(--w-dim); }
.ladSample { border: 1.5px solid transparent; padding: 0 6px; font-weight: 600; white-space: nowrap; max-width: 16rem; overflow: hidden; text-overflow: ellipsis; }
.ladNone { opacity: 0.45; font-weight: 400; font-style: italic; }
.catHead:hover { background: var(--w-panel-2); }
.catName { font-size: var(--w-fs-sm); color: #e2d3ad; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; min-width: 0; flex: 0 1 auto; }
/* One row of dots, cut off when the header is crowded (a squeezed wrap made
   one dot a line and the header as tall as the category). */
.ladStrip { display: inline-flex; gap: 2px; flex: none; }
.ladStrip i { width: 16px; height: 13px; border: 1.5px solid transparent; display: flex; align-items: center; justify-content: center; font-size: 0.6em; font-style: normal; font-weight: 700; }
.subHead { display: flex; align-items: center; gap: 8px; padding: 3px 2px; margin-top: 2px; border-bottom: 1px solid var(--w-line); }
.subFold { display: inline-flex; align-items: center; gap: 8px; cursor: pointer; min-width: 0; }
.subName { font-size: var(--w-fs-sm); color: #d8c89c; min-width: 5.5rem; }
.rowBody { margin: 2px 0 6px 26px; padding: 6px 8px; border-left: 2px solid var(--w-gold); background: var(--w-panel-2); }
.secLookBox { flex-basis: 100%; }
.whole { display: inline-flex; align-items: center; gap: 6px; color: var(--w-dim); font-size: var(--w-fs-xs); }
.sel2 { max-width: 7.5rem; background: var(--w-panel); border: 1px solid var(--w-line); border-radius: var(--w-r-sm); color: inherit; padding: 0 4px; }
.minLab { color: #e2d3ad; font-size: var(--w-fs-sm); }
.palBtn { position: relative; display: inline-flex; align-items: center; justify-content: center; width: 22px; height: 20px; color: var(--w-dim); border-radius: var(--w-r-sm); cursor: pointer; }
.palBtn:hover, .palBtn:focus-within { color: var(--w-accent); background: var(--w-panel); }
.palBtn:focus-within { outline: 1px solid var(--w-accent); }
.palBtn select { position: absolute; inset: 0; opacity: 0; cursor: pointer; width: 100%; }
.customDot { display: inline-block; width: 6px; height: 6px; margin-left: 4px; border-radius: 50%; background: var(--w-accent); vertical-align: middle; }
.catSample { display: inline-flex; pointer-events: none; }
.lookLab { white-space: nowrap; font-size: var(--w-fs-xs); color: var(--w-muted, #a89a7a); }
.offTog { display: flex; align-items: center; gap: 4px; font-size: var(--w-fs-xs); color: var(--w-muted, #a89a7a); cursor: pointer; }
.ownHead { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 6px; }
.mainLab { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; font-size: var(--w-fs-sm); }
.goldRuler { display: flex; flex-direction: column; gap: 2px; padding: 4px 0 2px; border-bottom: 1px solid var(--w-line); }
.catLook { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 6px; padding: 2px 2px 4px; border-bottom: 1px solid var(--w-line); }
.swatch { flex-shrink: 0; width: 20px; height: 18px; padding: 0; border: 1px solid var(--w-line); background: none; cursor: pointer; }
.catBody { border-top: 1px solid var(--w-line); padding: 4px 6px; display: flex; flex-direction: column; }
.row {
  display: grid;
  grid-template-columns: 20px minmax(8rem, 15rem) 4rem 2.6rem minmax(0, 1fr) 14px;
  align-items: center;
  column-gap: 8px;
  font-size: var(--w-fs-sm);
  padding: 1px 2px;
  border-radius: var(--w-r-sm);
}
.sel { background: var(--w-panel-2); }
/* Solid (the panel colour is see-through): rows scrolling under it don't show (Guy's pick, WOKEPOET-1093). */
.rowHead { position: sticky; top: -6px; z-index: 2; background: var(--w-panel-solid-base, #0e0b08); box-shadow: 0 3px 4px -2px #000; color: var(--w-faint); font-size: var(--w-fs-xs); padding-block: 3px; border-bottom: 1px solid var(--w-line); white-space: nowrap; }
.rowHead :global(img) { width: 14px; height: 14px; vertical-align: middle; }
.cut { display: flex; align-items: center; gap: 6px; padding: 3px 2px 1px 28px; font-size: var(--w-fs-xs); color: var(--w-faint); }
.cut::after { content: ''; flex: 1; height: 1px; background: var(--w-line-strong, #5a5140); }
.cutChip { border: 1.5px solid transparent; padding: 0 6px; font-weight: 600; line-height: 1.3; }
.cutPrice { font-variant-numeric: tabular-nums; }
.name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: #c9b98c; }
.price { text-align: right; font-variant-numeric: tabular-nums; }
.est { color: var(--w-faint); font-size: var(--w-fs-xs); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.ownAll { font-size: var(--w-fs-xs); padding: 1px 8px; border-radius: 10px; border: 1px solid var(--w-line); color: var(--w-dim); background: none; cursor: pointer; white-space: nowrap; }
.ownAll:hover { color: var(--w-fg); border-color: var(--w-accent); }
.pills { display: flex; gap: 3px; flex-wrap: wrap; min-width: 0; }
.stack { display: inline-flex; align-items: center; gap: 6px; min-width: 0; }
.stackBar { display: flex; width: 9rem; height: 13px; border-radius: 2px; overflow: hidden; background: #2a261e; flex: none; }
.stackBar i { display: flex; align-items: center; justify-content: center; overflow: hidden; height: 100%; min-width: 2px; font-size: 0.65em; font-style: normal; font-weight: 700; line-height: 1; }
.stackBar i + i { border-left: 1px solid #191714; }
.segOff { background: repeating-linear-gradient(135deg, #3a352b 0 3px, #2a261e 3px 6px); }
.stackNote { font-size: var(--w-fs-xs); color: var(--w-faint); white-space: nowrap; font-variant-numeric: tabular-nums; }
.never .name, .never .price { opacity: .5; }
.pill { text-shadow: none; font-size: var(--w-fs-xs); padding: 0 5px; border-radius: 2px; line-height: 1.5; white-space: nowrap; font-variant-numeric: tabular-nums; }
.edited { color: var(--w-accent, #c8a565); font-size: var(--w-fs-xs); }
.uniqTop { color: #af6025; font-size: var(--w-fs-xs); }
.corr { display: inline-flex; align-items: center; gap: 3px; margin-left: 6px; color: #d26b6b; font-size: var(--w-fs-xs); vertical-align: middle; }
.corr :global(img) { width: 14px; height: 14px; }
.pen { font-size: var(--w-fs-xs); }
.star { background: none; border: 0; padding: 0 5px 0 0; color: var(--w-faint); cursor: pointer; font-size: var(--w-fs-xs); }
.star:hover { color: #e8c96a; }
.starOn { color: #f0c040; }
/* The state spot: nothing while the price decides (an eye on hover), an
   eye-slash when hidden, a lit pin when always. Its room is always kept. */
.state { display: inline-grid; place-items: center; width: 18px; height: 18px; margin-right: 4px; padding: 0; vertical-align: middle; background: none; border: 1px solid transparent; border-radius: var(--w-r-sm); color: var(--w-faint); cursor: pointer; font-size: var(--w-fs-xs); }
.st_price i { opacity: 0; }
.row:hover .st_price i, .st_price:focus-visible i, .state[data-goto-flashed] i { opacity: 1; }
.state:hover:not(:disabled) { color: #e8c96a; border-color: var(--w-line); }
.st_hidden { color: var(--w-dim); }
.st_always { color: #ffe196; background: #4a3f22; border-color: #a08d5e; }
.state:disabled { cursor: default; opacity: .4; }
.segPin { cursor: pointer; }
.segPin:hover { outline: 1px solid #cdb27a; outline-offset: -1px; }
</style>
