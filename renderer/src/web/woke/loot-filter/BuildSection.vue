<template>
  <!-- Your build, on Loot › Levelling
       (Guy's pick X, 2026-11-28): the gear template for
       levelling (build type, weapon types, armour) and the PoB build rules. -->
  <div :class="$style.wrap" data-build-section>
    <div :class="$style.row" data-levelling-build>
      <span :class="$style.lab">Build type</span>
      <WDropChip :model-value="w.archetype" :options="ARCH" title="Build type" data-levelling-build-type @update:model-value="setArchetype" />
      <WInfo text="The gear that shows while levelling.
- Other builds' white and blue gear hides; their rares show Small.
- Auto (PoB) reads your active PoB build.
- Off-hands follow your weapons (a shield with a one-hander, a quiver with a bow) until you click one." />
    </div>
    <!-- Guy's pick B (2026-12-13): stash-style tiles, a base's art over a
         short name, in boxes by slot and hands. -->
    <div :class="$style.boxes">
      <div :class="$style.box">
        <span :class="$style.glab">Armour</span>
        <div :class="$style.tiles" data-levelling-defences>
          <button v-for="d in DEFENCE_CHIPS" :key="d.bit" type="button" :class="[$style.tile, (defs & d.bit) !== 0 && $style.on]" :aria-pressed="(defs & d.bit) !== 0" :aria-label="d.label" :title="d.label" @click="toggleDef(d.bit)">
            <WIcon :item="defenceArt(d.label)" :title="d.label" size="lg" aria-hidden="true" /><span>{{ d.label }}</span>
          </button>
        </div>
      </div>
      <div :class="$style.contents" data-levelling-weapons>
        <div v-for="g in weaponGroups" :key="g.key" :class="$style.box" :data-weapon-group="g.key">
          <span :class="$style.glab">{{ g.label }}</span>
          <div :class="$style.tiles">
            <button v-for="k in g.classes" :key="k" type="button" :class="[$style.tile, !weaponArt(k).flat && $style.tilt, kept.includes(k) && $style.on]" :aria-pressed="kept.includes(k)" :aria-label="k" :title="k" :data-levelling-weapon="k" @click="toggleWeapon(k)">
              <WIcon :item="weaponArt(k).art" :title="k" size="lg" aria-hidden="true" /><span>{{ weaponArt(k).short }}</span>
            </button>
          </div>
        </div>
      </div>
      <div :class="$style.box">
        <span :class="$style.glab">Off-hand</span>
        <div :class="$style.tiles" data-levelling-offhands>
          <button v-for="k in offKinds" :key="k.key" type="button" :class="[$style.tile, tpl.offHands.includes(k.key) && $style.on]" :aria-pressed="tpl.offHands.includes(k.key)" :aria-label="k.label" :title="k.label" :data-offhand="k.key" @click="toggleOff(k.key)">
            <WIcon :item="offHandArt(k.key).art" :title="k.label" size="lg" aria-hidden="true" /><span>{{ k.label }}</span>
          </button>
        </div>
        <button v-if="tpl.offHandsPicked" type="button" :class="$style.follow" data-levelling-offhands-follow @click="p.weapons = followOffHands(w)">Picked by hand · follow my weapons</button>
        <span v-else :class="$style.note">Follows your weapons</span>
      </div>
    </div>

    <template v-if="input">
      <div class="w-dim text-sm flex items-center gap-2" :class="$style.intro">
        <span>Rules for <span class="w-accent">{{ input.buildName }}</span></span>
        <WInfo text="Rules for your active build's gems, link colours and uniques.
- They go at the top of your saved copy, ahead of the filter's own.
- They show louder than the levelling looks above." />
      </div>
      <div v-for="r in buildRows" :key="r.key" :class="$style.ruleRow">
        <WChip clickable :active="config.buildRules[r.key]" :title="config.buildRules[r.key] ? 'Turn off' : 'Turn on'" @click="config.buildRules[r.key] = !config.buildRules[r.key]">
          {{ config.buildRules[r.key] ? 'On' : 'Off' }}
        </WChip>
        <span class="grow min-w-0 flex flex-col">
          <span>{{ r.label }}</span>
          <span class="w-dim text-xs w-trunc" :title="r.detail">{{ r.detail }}</span>
        </span>
        <LabelPreview v-if="r.block" :text="r.sample" :actions="r.block.actions" :visibility="r.block.visibility" />
        <span v-else-if="config.buildRules[r.key]" class="w-faint text-xs">nothing to add</span>
      </div>
    </template>
    <p v-else class="text-xs w-dim" :class="$style.intro">No PoB build in use. Press Use build in PoB builds to add rules for its gems, links and uniques.</p>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WChip, WDropChip, WIcon, WInfo } from '../ui'
import { defenceArt, groupWeapons, offHandArt, weaponArt } from './build-chip-art'
import LabelPreview from './LabelPreview.vue'
import type { LootFilterWidget } from './widget'
import type { LootFilterStore } from './store'
import { ARCHETYPES, archetypeClasses, toggleWeaponClass } from './presets'
import { BUILD_RULE_TYPE, gameBuildRules } from './build-rules'
import { isPoe2Loot } from './loot-game'
import { tagArtUrl } from '../megalo/rare/tags'
import type { BuildRuleSwitches } from './build-rules'
import { COLOUR_NAME } from '../pob-builds/build-model'
import { DEFENCE_CHIPS, clearLvDefences, followOffHands, lvDefences, lvTemplate, offHandKinds, setLvDefences, toggleOffHand } from './levelling-gear'

const props = defineProps<{ config: LootFilterWidget, store: LootFilterStore }>()
const c = computed(() => props.config.presets.currency)
const p = computed(() => props.config.presets)
const w = computed(() => p.value.weapons)
const input = computed(() => props.store.buildInput.value)

// The gear template (pick "weapons" A and Guy's note: templates by build
// type). Shared with the Presets tab's "only weapons for" switch.
// Build types draw the tag icon set (Guy's pick, tag icons 2026-12-20): the
// passive art of Caster, Attack, Bow and Minion from the loaded game's tree.
const ARCH_TAG: Record<string, string> = { caster: 'Caster', melee: 'Attack', bow: 'Bow', minion: 'Minion' }
const ARCH = computed(() => ARCHETYPES.filter(a => a.key !== 'custom').map(a => ({
  value: a.key,
  label: a.key === 'auto' ? 'Auto (PoB)' : a.label === 'Melee attack' ? 'Melee' : a.label,
  ...(ARCH_TAG[a.key] ? { img: tagArtUrl(ARCH_TAG[a.key], isPoe2Loot() ? 'poe2' : 'poe1') ?? undefined } : { icon: 'fas fa-file-code' })
})))
// This game's weapon classes and levelling end (build-rules.ts).
const game = gameBuildRules()
const weaponClasses = game.weaponClasses
const weaponGroups = groupWeapons(weaponClasses)
const kept = computed(() => archetypeClasses(p.value, input.value?.weaponClasses ?? null) ?? weaponClasses)
const defs = computed(() => lvDefences(c.value, w.value, input.value?.rareBases ?? []))
function setArchetype (v: string) {
  const a = ARCHETYPES.find(x => x.key === v)
  if (!a || a.key === 'custom') return
  // Off-hands picked by hand stay picked.
  p.value.weapons = { on: w.value.on, archetype: a.key, classes: [], ...(w.value.offHands ? { offHands: w.value.offHands } : {}) }
  clearLvDefences(c.value)
}
function toggleWeapon (k: string) {
  p.value.weapons = toggleWeaponClass(p.value, input.value?.weaponClasses ?? null, k)
}
const offKinds = offHandKinds()
const tpl = computed(() => lvTemplate(c.value, w.value, input.value))
function toggleOff (key: string) {
  p.value.weapons = toggleOffHand(c.value, w.value, input.value, key)
}
function toggleDef (bit: number) {
  const next = defs.value ^ bit
  if (next) setLvDefences(c.value, next)
}

function buildBlock (tier: string) {
  return props.store.doc.value?.blocks.find(b => b.type === BUILD_RULE_TYPE && b.tier === tier) ?? null
}
const buildRows = computed(() => {
  const b = input.value
  if (!b) return []
  const list = (xs: string[]) => xs.length > 4 ? `${xs.slice(0, 4).join(', ')} +${xs.length - 4}` : xs.join(', ')
  const coloured = b.linkColours.filter(x => x !== 'w')
  const rows: Array<{ key: keyof BuildRuleSwitches, label: string, detail: string, tier: string, sample: string }> = [
    { key: 'gems', label: 'Show my gems', tier: 'gems', sample: b.gems[0] ?? 'Gem', detail: `${b.gems.length} gems, while levelling (area level below ${game.levellingBelow})` },
    { key: 'links', label: 'Linked items in my colours', tier: coloured.length >= 4 ? 'links4' : 'links3', sample: 'Linked item', detail: coloured.length >= 2 ? `${coloured.map(x => COLOUR_NAME[x]).join('-')} main link, 3- and 4-links, while levelling` : 'The main link needs 2+ coloured gems' },
    { key: 'uniques', label: 'My uniques', tier: 'uniques', sample: b.uniqueBases[0] ?? 'Unique', detail: b.uniqueBases.length ? `Bases: ${list(b.uniqueBases)}` : 'No uniques in the build' },
    { key: 'bases', label: 'My rare bases', tier: 'bases', sample: b.rareBases[0] ?? 'Rare', detail: b.rareBases.length ? list(b.rareBases) : 'No rare items in the item set for your level' },
    { key: 'hideWeapons', label: 'Hide other weapon types while levelling', tier: 'otherweapons', sample: 'Other weapon', detail: b.weaponClasses.length ? `White and blue only; keeps ${b.weaponClasses.join(', ')} (${weaponClasses.length - b.weaponClasses.length} types hidden)` : 'No weapon in the build' }
  ]
  // PoE 2: gems drop uncut and sockets have no colours, so no gem or link rules.
  const shown = isPoe2Loot() ? rows.filter(r => r.key !== 'gems' && r.key !== 'links') : rows
  return shown.map(r => ({ ...r, block: props.config.buildRules[r.key] ? buildBlock(r.tier) : null }))
})
</script>

<style module>
.wrap { display: flex; flex-direction: column; gap: 6px; }
.row { display: flex; align-items: center; gap: 10px; flex-wrap: wrap; padding: 0 var(--w-pad); }
.lab { font-size: var(--w-fs-sm); color: var(--w-dim); min-width: 6em; }
.boxes { display: flex; flex-wrap: wrap; gap: 8px; padding: 0 var(--w-pad); }
.contents { display: contents; }
.box { display: flex; flex-direction: column; gap: 6px; padding: 5px 8px 8px; border: 1px solid var(--w-line); background: var(--w-well, transparent); min-width: 0; }
.glab { font-size: var(--w-fs-xs); color: var(--w-dim); }
.note { font-size: var(--w-fs-xs); color: var(--w-faint); }
.follow { align-self: flex-start; font-size: var(--w-fs-xs); color: var(--w-accent); text-decoration: underline; background: none; border: 0; padding: 0; cursor: pointer; }
.follow:hover { color: var(--w-gold-hi, var(--w-fg)); }
.tiles { display: flex; flex-wrap: wrap; gap: 4px; }
/* A tile: the base's art over its short name, the chip look in a square. */
.tile { min-width: 4.4em; max-width: 9em; display: flex; flex-direction: column; align-items: center; gap: 3px; padding: 5px 4px 3px;
  font-family: var(--w-label); font-size: max(var(--w-fs-sm), 13px); line-height: 1.1; letter-spacing: 0.03em; text-align: center;
  color: var(--w-dim); background: var(--w-chip-ground); border: 1px solid var(--w-chip-line); border-radius: var(--w-r-sm); cursor: pointer; }
.tile:hover { color: var(--w-gold-hi, var(--w-fg)); border-color: var(--w-frame-hi, var(--w-line-strong)); }
.tile:focus-visible { outline: 1px solid var(--w-accent); outline-offset: 1px; }
.tile.on { color: var(--w-gold-hi, var(--w-accent)); border-color: var(--w-frame-hi, var(--w-accent)); background: var(--w-chip-on); }
.tile > span { overflow-wrap: normal; hyphens: none; }
.tile :global(.w-game-icon) { width: calc(var(--w-icon-lg) * 1.4) !important; height: calc(var(--w-icon-lg) * 1.4) !important; object-fit: contain; }
/* Unpicked tiles grey their art so the picked ones stand out. */
.tile:not(.on) :global(.w-game-icon) { opacity: 0.5; filter: grayscale(0.7); }
/* Long weapons: the game draws them nearly upright in a 1x3 or 2x4 box,
   a thin line at this size; tilted and scaled they fill the tile. */
.tilt :global(.w-game-icon) { transform: rotate(30deg) scale(1.3); }
.intro { padding: 8px var(--w-pad) 2px; max-width: 60rem; }
.ruleRow { display: flex; align-items: center; gap: 10px; padding: 6px var(--w-pad); border-bottom: 1px solid var(--w-line-soft); }
</style>
