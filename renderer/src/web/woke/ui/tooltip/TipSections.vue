<template>
  <section v-for="(lines, s) in model.sections" :key="s" :class="[blockClass, { [$style.left]: model.left?.includes(s), [$style.slots]: lines.some(slotted) }]" :data-tip-tabs="model.tabs?.at === s || undefined">
    <!-- A skill's stat sets as the game's tabs ("Slam", "Explosion"). -->
    <div v-if="model.tabs?.at === s" :class="$style.tabs" role="tablist">
      <button
        v-for="(t, n) in model.tabs.list" :key="n" type="button" role="tab"
        :aria-selected="n === tabAt" :class="[$style.tab, { [$style.tabOn]: n === tabAt }]"
        data-no-item-tip="a skill's tab, not an item"
        @click="tabAt = n"
      >{{ t.name }}</button>
    </div>
    <div v-for="(line, l) in (model.tabs?.at === s ? model.tabs.list[tabAt]?.lines ?? lines : lines.map(onTab))" :key="l" :class="{ [$style.slotRow]: slotted(line), [$style.slotOn]: slotted(line) && line[0].focus }" :data-tip-slot-row="slotted(line) || undefined" :data-tip-slot-on="slotted(line) && line[0].focus || undefined">
      <!-- An essence's or rune's gear group: its tags in a centred column, what it does left-aligned beside them. -->
      <template v-if="slotted(line)"><span :class="$style.slotTags" :data-tip-tags="line[0].text"><span v-for="([label, art], k) in line[0].tags" :key="k" :class="$style.tag"><WIcon v-if="art" :item="art" :title="label" size="sm" />{{ label }}</span></span><span :class="$style.slotText"><span v-for="(p, i) in line.slice(1)" :key="i" :class="$style[`t-${p.tone}`]"><KwText v-if="p.tone !== 'value'" :text="p.text" :live="live" /><template v-else>{{ p.text }}</template></span><span v-if="line[0].affix" :class="$style.affix" :data-tip-affix="line[0].affix" :title="AFFIX[line[0].affix]">{{ AFFIX[line[0].affix] }}</span></span></template>
      <template v-for="(p, i) in (slotted(line) ? [] : line)" :key="i"><span v-if="p.tags" :class="$style.tags" :data-tip-tags="p.text"><span v-for="([label, art], k) in p.tags" :key="k" :class="$style.tag"><WIcon v-if="art" :item="art" :title="label" size="sm" />{{ label }}</span></span><span v-else v-item-tip="itemLinks && p.item ? { name: p.item } : null" :class="$style[`t-${p.tone}`]"><KwText v-if="p.tone !== 'value' && !p.item" :text="p.text" :live="live" :plain="p.tone === 'flavour'" /><template v-else>{{ p.text }}</template></span></template>
      <!-- The level's own control, by its line (TipInline.vue's wheel box). -->
      <slot v-if="line[0]?.tone === 'label' && line[0].text === 'Level: '" name="level" />
    </div>
  </section>
</template>

<script setup lang="ts">
// A tooltip model's sections, as the game draws them: tones, the game's
// keywords underlined (KwText.vue), and a skill's stat sets as tabs. Shared by
// the hover tooltip (GameTooltip.vue) and the one drawn in place (TipInline.vue).
import { watch } from 'vue'
import type { TipLine, TipModel } from './tip-content'
import KwText from './KwText.vue'
import WIcon from '../WIcon.vue'
import { vItemTip } from './item-tip'

const props = defineProps<{
  model: TipModel
  // The parent's section class (its separators between sections).
  blockClass?: string
  // Keywords open on hover without Alt: the tooltip is drawn in a panel that takes the mouse.
  live?: boolean
  // Parts naming an item get that item's tooltip.
  itemLinks?: boolean
}>()

// The tab shown: the first, until one is picked; another item starts again.
// The hover tooltip hands it on to the copy it keeps (v-model:tab).
const tabAt = defineModel<number>('tab', { default: 0 })
watch(() => props.model.name, () => { tabAt.value = 0 })

// A line that starts with its gear groups (gear-groups.ts): drawn as a row of the section's table.
const slotted = (line: TipLine) => !!line[0]?.tags
const AFFIX = { P: 'Prefix', S: 'Suffix', PS: 'Prefix or Suffix' } as const

// A line the picked tab reads differently ("Attack Damage: 133%" on Sunder's
// Shockwave): that tab's, by its label.
function onTab (line: TipLine): TipLine {
  const swap = props.model.tabs?.list[tabAt.value]?.swap
  const label = line[0]?.tone === 'label' ? line[0].text : null
  return (label && swap?.find(x => x[0]?.text === label)) || line
}
</script>

<style module>
/* A skill's tabs, as the game draws them: small framed labels, the shown one lit. */
.tabs { display: flex; justify-content: center; gap: 3px; margin: 0 0 6px; }
.tab {
  padding: 0 9px;
  font: inherit;
  font-size: var(--w-fs-sm);
  line-height: 1.45;
  color: var(--tt-tab, var(--w-dim));
  background: var(--tt-tab-bg, rgba(255, 255, 255, 0.04));
  border: 1px solid var(--tt-tab-edge, rgba(var(--tip-rgb, 200, 200, 200), 0.35));
  border-bottom: 0;
  border-radius: 3px 3px 0 0;
  cursor: pointer;
}
.tabOn { color: var(--tt-tab-on, #fff); border-color: var(--tt-tab-edge-on, rgba(var(--tip-rgb, 200, 200, 200), 0.8)); background: var(--tt-tab-bg, rgba(var(--tip-rgb, 200, 200, 200), 0.18)); }
.left { text-align: left; }
/* A gear group an essence or rune names ("Bow", "Gloves"): a small framed tag with its art (Guy's pick 5C, 2026-12-19). */
.tags { display: inline; }
.tag {
  display: inline-flex; align-items: center; gap: 3px; vertical-align: 1px;
  margin: 0 3px 1px 0; padding: 0 5px 0 2px;
  font-family: var(--tt-tag-font, FontinSmallCaps, Fontin, serif); font-size: var(--w-fs-sm); line-height: 1.35; white-space: nowrap;
  color: var(--tt-label, var(--w-faint));
  background: rgba(var(--tip-rgb, 200, 200, 200), 0.08);
  border: 1px solid rgba(var(--tip-rgb, 200, 200, 200), 0.3);
  border-radius: 2px;
}
/* A section of gear-group lines as a table: the tags centred in their own
   column, the text left-aligned beside them, a faint rule between rows. */
.slots { display: grid; grid-template-columns: fit-content(46%) minmax(0, 1fr); column-gap: 8px; }
.slots > div:not(.slotRow), .slots > .tabs { grid-column: 1 / -1; }
.slotRow { grid-column: 1 / -1; display: grid; grid-template-columns: subgrid; align-items: center; padding: 3px 0; }
.slotRow + .slotRow { background: linear-gradient(90deg, transparent, rgba(var(--tip-rgb, 200, 200, 200), 0.22) 15%, rgba(var(--tip-rgb, 200, 200, 200), 0.22) 85%, transparent) top / 100% 1px no-repeat; }
/* The Craft window's item type (gear-focus.ts): its row first and lit gold, the others as ever (Guy's pick C, 2026-12-22). */
.slotOn { background: rgba(227, 183, 95, 0.14) !important; box-shadow: inset 3px 0 0 var(--w-accent, #e3b75f); border-radius: 2px; }
.slotOn .tag { color: var(--tt-tag-on, #ffe2a0); border-color: var(--w-accent, #e3b75f); background: rgba(227, 183, 95, 0.18); }
.slotTags { display: flex; flex-wrap: wrap; justify-content: center; gap: 2px 3px; }
.slotTags .tag { margin: 0; }
.slotText { text-align: left; }
/* The forced mod's prefix or suffix, small after its text. */
.affix { margin-left: 6px; padding: 0 4px; border: 1px solid var(--tt-faint, var(--w-faint)); border-radius: 2px; color: var(--tt-label, var(--w-faint)); font-size: var(--w-fs-sm); line-height: 1.2; white-space: nowrap; }
.t-label { color: var(--tt-label, var(--w-faint)); }
.t-faint { color: var(--tt-faint, var(--w-faint)); }
.t-value { color: var(--tt-value, #fff); }
.t-text { color: var(--tt-text, var(--w-r-normal)); }
.t-mod { color: var(--tt-mod, var(--w-r-magic)); }
.t-dim { color: var(--tt-dim, var(--w-dim)); }
.t-gem { color: var(--w-r-gem); }
.t-desc { color: var(--tt-desc, var(--w-r-gem)); font-style: var(--tt-italic, normal); font-family: var(--tt-italic-font, inherit); }
.t-help { color: var(--tt-help, var(--w-dim)); font-style: var(--tt-italic, normal); font-family: var(--tt-italic-font, inherit); }
.t-flavour { color: var(--tt-flavour, var(--w-r-unique)); font-style: italic; }
.t-corrupted { color: var(--tt-corrupted, var(--w-down)); }
.t-mutated { color: var(--w-corrupt); }
.t-unique { color: var(--w-r-unique); }
.t-rare { color: var(--w-r-rare); }
.t-currency { color: var(--w-r-currency); }
.t-card { color: var(--w-r-divination); }
</style>
