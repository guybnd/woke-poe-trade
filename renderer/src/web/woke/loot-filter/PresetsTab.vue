<template>
  <div :class="[$style.wrap, only ? $style.bare : 'w-scroll']">
    <div v-if="!only" class="w-dim text-sm flex items-center gap-2">
      <span>{{ store.presetChanges.value ? `Adjusting ${store.presetChanges.value} of NeverSink's rules` : 'Common changes in one click' }}</span>
      <WInfo text="They're kept across NeverSink updates and never touch your own rules or the safety net." />
    </div>
    <div v-if="!only && covered.length" :class="$style.card" data-presets-loot-covers>
      <div class="text-sm">The Loot tab is on: in maps it now decides what these did. While levelling they still work.</div>
      <ul class="text-xs w-dim" :class="$style.covers">
        <li v-for="x in covered" :key="x.key"><b>{{ x.label }}</b> → {{ x.now }}</li>
      </ul>
    </div>

    <div v-if="shown('cheapCurrency')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.cheapCurrency.on">Hide currency worth under</WToggle>
        <WField v-model.number="cheapChaos" type="number" suffix="c" style="width: 5rem;" aria-label="Cheap currency line in chaos" />
        <span class="w-dim text-sm">once you're in maps</span>
      </div>
      <div class="w-faint text-xs">
        <template v-if="!store.prices.lookup.value">Waiting for poe.ninja prices.</template>
        <template v-else-if="cheap.length">{{ cheap.length }} base{{ cheap.length === 1 ? '' : 's' }}: {{ cheap.slice(0, 8).join(', ') }}<template v-if="cheap.length > 8"> and {{ cheap.length - 8 }} more</template>. A stack hides too.</template>
        <template v-else>Nothing in your filter's currency is that cheap today.</template>
      </div>
    </div>

    <div v-if="shown('chaosRecipe')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.chaosRecipe.on">Chaos recipe: unidentified item level 60-74 rares</WToggle>
        <WInfo text="One colour per slot. Click a slot to drop it once you have enough." />
      </div>
      <div class="flex flex-wrap gap-1">
        <WChip v-for="s in RECIPE_SLOTS" :key="s.key" clickable :active="p.chaosRecipe.slots.includes(s.key)"
          :title="p.chaosRecipe.slots.includes(s.key) ? `Stop showing ${s.label.toLowerCase()} (that slot is full)` : `Show ${s.label.toLowerCase()} again`"
          @click="toggleSlot(s.key)">
          <span :class="$style.swatch" :style="{ background: `rgb(${s.colour.join(',')})` }" /> {{ s.label }}
        </WChip>
      </div>
    </div>

    <div v-if="shown('quiet')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.quiet.on">Quiet mode: sounds only for tiers 1 to</WToggle>
        <WSelect :model-value="String(p.quiet.keepTiers)" :options="[2, 3, 4, 5].map(n => ({ value: String(n), label: String(n) }))" style="width: 4rem;"
          aria-label="Loudest tiers kept" @update:model-value="v => p.quiet.keepTiers = Number(v)" />
        <WInfo text="Lower tiers keep their look and beam, just no alert sound." />
      </div>
    </div>

    <div v-if="shown('bigger')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.bigger.on">Bigger labels: never smaller than</WToggle>
        <WField v-model.number="biggerSize" type="number" style="width: 4.5rem;" aria-label="Smallest label font size" />
        <LabelPreview text="Orb of Alteration" :style-override="{ fontSize: p.bigger.size }" :extras="false" />
      </div>
    </div>

    <div v-if="shown('colourBlind')" :class="$style.card">
      <WToggle v-model="p.colourBlind.on">Colour-blind safe beams and map icons</WToggle>
      <div class="flex items-center gap-2 text-xs w-dim">
        <span v-for="(to, from) in SWAPS" :key="from" class="flex items-center gap-1">
          <span :class="$style.dot" :style="{ background: poeColour(from) }" /> {{ from }} <i class="fas fa-arrow-right w-faint" />
          <span :class="$style.dot" :style="{ background: poeColour(to) }" /> {{ to }}
        </span>
      </div>
    </div>

    <div v-if="shown('dust')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.dust.on">Show uniques worth disenchanting for dust</WToggle>
        <WInfo text="Switches on NeverSink's three dust tiers, which ship switched off. They list bases with a high dust value, whatever the price." />
      </div>
      <div v-if="p.dust.on" class="w-faint text-xs">{{ neverSinkDust ? `NeverSink's ${neverSinkDust} dust tier${neverSinkDust === 1 ? '' : 's'} switched on.` : 'This NeverSink file has no dust tiers.' }}</div>
      <div v-if="p.dust.on" class="flex items-center gap-2">
        <WToggle v-model="p.dust.fromPrices">Also from today's prices, at</WToggle>
        <WField v-model.number="dustLine" type="number" suffix="dust/c" style="width: 7.5rem;" aria-label="Dust per chaos line" />
        <WInfo :text="`Adds bases where every unique gives that much dust per chaos or more, at item level ${DUST_ILVL}+.\n- A base with any valuable or unpriced unique is left out.`" />
      </div>
      <div v-if="p.dust.on && p.dust.fromPrices" class="w-faint text-xs">
        <template v-if="!store.prices.lookup.value">Waiting for poe.ninja prices.</template>
        <template v-else-if="dustList.length">{{ dustList.length }} base{{ dustList.length === 1 ? '' : 's' }}: {{ dustList.slice(0, 6).join(', ') }}<template v-if="dustList.length > 6"> and {{ dustList.length - 6 }} more</template>.</template>
        <template v-else>No base passes that line today.</template>
      </div>
    </div>

    <div v-if="shown('sixSockets')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.sixSockets.on">Show 6-socket items for the vendor</WToggle>
        <WInfo text="Seven Jeweller's Orbs each, in grey, above NeverSink's rules." />
      </div>
    </div>

    <div v-if="shown('hideGear')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.hideGear.on">Hide white and blue gear once you're in maps</WToggle>
        <WInfo text="Keeps what NeverSink ranks higher: item level 86 bases, 6-sockets, influenced and exotic bases, flasks and the jewellery it highlights." />
      </div>
    </div>

    <div v-if="shown('lowTiers')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.lowTiers.on">Hide magic and rare gear below tier</WToggle>
        <WSelect :model-value="String(p.lowTiers.tier)" :options="itemTiers" style="width: 4.5rem;"
          aria-label="Lowest item tier shown" @update:model-value="v => p.lowTiers.tier = Number(v)" />
        <span class="w-dim text-sm">once you're in maps</span>
        <WInfo text="Uses 3.30's item tiers (2 to 5), white gear included.

These still show:
- Item level 86 and crafting bases, exotic bases
- Influenced and synthesised rares, fractured and veiled gear
- 5-links and 6-sockets
- The chaos recipe and your build's rules" />
      </div>
    </div>

    <div v-if="shown('cheapCards')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.cheapCards.on">Hide divination cards worth under</WToggle>
        <WField v-model.number="cardsChaos" type="number" suffix="c" style="width: 5rem;" aria-label="Cheap card line in chaos" />
        <WInfo text="A stack worth the line still shows. Cards with a thin price are kept." />
      </div>
      <div v-if="p.cheapCards.on" class="w-faint text-xs">{{ priceNote(cards) }}</div>
    </div>

    <div v-if="shown('lowMaps')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.lowMaps.on">Hide maps below tier</WToggle>
        <WSelect :model-value="String(p.lowMaps.tier)" :options="mapTiers" style="width: 4.5rem;"
          aria-label="Lowest map tier shown" @update:model-value="v => p.lowMaps.tier = Number(v)" />
        <WInfo text="Unique, blighted, influenced, Zana, enchanted and special maps still show, and so do maps above your current level." />
      </div>
    </div>

    <div v-if="shown('hideFlasks')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.hideFlasks.on">Hide flasks once you're in maps</WToggle>
        <WInfo text="20% quality and unique flasks still show." />
      </div>
    </div>

    <div v-if="shown('cheapUniques')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.cheapUniques.on">Hide uniques worth under</WToggle>
        <WField v-model.number="uniquesChaos" type="number" suffix="c" style="width: 5rem;" aria-label="Cheap unique line in chaos" />
        <span class="w-dim text-sm">once you're in maps</span>
        <WInfo text="Only bases where every unique is that cheap.

These still show:
- 5-links and 6-sockets
- Corrupted, replica and Foulborn copies
- Dust bases and your build's uniques" />
      </div>
      <div v-if="p.cheapUniques.on" class="w-faint text-xs">{{ uniqueNote }}</div>
    </div>

    <div v-if="shown('chancing')" :class="$style.card" data-presets-chancing data-goto-spot="loot-chancing">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.chancing.on">Show bases worth chancing: uniques on them average</WToggle>
        <WField v-model.number="chancingDiv" type="number" suffix="div" style="width: 5.5rem;" label="Chancing line in divines" />
        <WInfo text="White bases where a Chance Orb's unique is worth the line or more on average, each unique counted by how often it drops.
- Chase uniques count: they're why you chance.
- Boss, league and recipe uniques are left out: a Chance Orb can't make them.
- Replaces NeverSink's fixed chancing list. Without prices, NeverSink's list stays." />
      </div>
      <div v-if="p.chancing.on" class="w-faint text-xs" data-chancing-note>{{ chancingNote }}</div>
      <ul v-if="p.chancing.on && chancingList.length" :class="$style.chanceList" data-chancing-list>
        <li v-for="c in chancingList" :key="c.base" :class="$style.chanceRow" data-chancing-base>
          <span v-item-tip="{ name: c.base }" :class="$style.chanceBase">{{ c.base }}</span>
          <span :class="$style.chanceAvg" :title="`Average unique from a Chance Orb on ${c.base}`">{{ priceDiv(c.avg) }}</span>
          <span :class="$style.chanceUniques">
            <span v-for="u in c.uniques" :key="u.name" v-item-tip="{ name: u.name }" :class="$style.chanceUnique" :title="`${pct(u.share)} of chanced ${c.base}s`">{{ u.name }} <span class="w-faint">{{ priceDiv(u.chaos) }} · {{ pct(u.share) }}</span></span>
          </span>
        </li>
      </ul>
    </div>

    <div v-if="shown('cheapSplinters')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.cheapSplinters.on">Hide splinter and shard stacks worth under</WToggle>
        <WField v-model.number="splintersChaos" type="number" suffix="c" style="width: 5rem;" aria-label="Cheap splinter line in chaos" />
        <span class="w-dim text-sm">in maps</span>
      </div>
      <div v-if="p.cheapSplinters.on" class="w-faint text-xs">{{ priceNote(splinters) }}</div>
    </div>

    <div v-if="shown('msBoots')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.msBoots.on">Highlight boots with movement speed while levelling</WToggle>
        <WInfo text="Magic and rare boots with Runner's or better, with a border and a sound." />
      </div>
    </div>

    <div v-if="shown('hideRgb')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.hideRgb.on">Hide R-G-B linked items once you're in maps</WToggle>
        <WInfo text="Stops NeverSink's chromatic orb recipe rules in maps. They still show while levelling." />
      </div>
    </div>

    <div v-if="shown('vendorQuality')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.vendorQuality.on">Show 20% quality gems and flasks for the vendor</WToggle>
        <WInfo text="For the Gemcutter's Prism and Glassblower's Bauble recipes, while levelling and in early maps (area level 77 and below)." />
      </div>
    </div>

    <div v-if="shown('volume')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.volume.on">Drop sound volume</WToggle>
        <WField v-model.number="volumePercent" type="number" suffix="%" style="width: 5rem;" aria-label="Drop sound volume" />
        <WInfo text="Every alert sound at this share of its volume. Works with quiet mode." />
      </div>
    </div>

    <div v-if="shown('beams')" :class="$style.card">
      <div class="flex items-center gap-2">
        <WToggle v-model="p.beams.on">Beams and map icons only for tiers 1 to</WToggle>
        <WSelect :model-value="String(p.beams.keepTiers)" :options="[2, 3, 4, 5].map(n => ({ value: String(n), label: String(n) }))" style="width: 4rem;"
          aria-label="Tiers that keep beams" @update:model-value="v => p.beams.keepTiers = Number(v)" />
        <WInfo text="Lower tiers keep their label colours and sound." />
      </div>
    </div>

    <div v-if="shown('weapons')" :class="$style.card">
      <div class="flex flex-wrap items-center gap-2">
        <WToggle v-model="p.weapons.on">While levelling, only weapons for</WToggle>
        <WSegmented :model-value="p.weapons.archetype" :options="archetypeOptions" aria-label="Build type"
          @update:model-value="setArchetype" />
        <WInfo text="Other white and blue weapons are hidden and their rares dimmed.
- **Auto** uses the weapons of your PoB build.
- Click a weapon type to keep or hide it." />
      </div>
      <div v-if="p.weapons.on" :class="$style.weaponGroups">
        <template v-for="g in WEAPON_GROUPS" :key="g.label">
          <span class="w-dim text-xs">{{ g.label }}</span>
          <div class="flex flex-wrap gap-1">
            <WChip v-for="c in g.classes" :key="c" clickable :active="keptWeapons.includes(c)" :aria-pressed="keptWeapons.includes(c)"
              :title="keptWeapons.includes(c) ? `Hide ${c.toLowerCase()} while levelling` : `Keep ${c.toLowerCase()}`"
              @click="toggleWeapon(c)">{{ c }}</WChip>
          </div>
        </template>
      </div>
      <div v-if="p.weapons.on" class="w-faint text-xs">{{ weaponNote }}</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WChip, WField, WInfo, WSegmented, WSelect, WToggle, vItemTip } from '../ui'
import LabelPreview from './LabelPreview.vue'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'
import type { Presets } from './presets'
import { ARCHETYPES, DUST_ILVL, ITEM_TIER_MAX, ITEM_TIER_MIN, RECIPE_SLOTS, archetypeClasses, toggleWeaponClass, cheapCards, cheapCurrencyBases, cheapSplinters, cheapUniqueBases, isNeverSinkDustTier, neverSinkDustBases } from './presets'
import { gameWeaponClasses } from './build-rules'
import { oneHandedClasses } from './levelling-gear'
import { dustBases } from '../disenchant/calc'
import { basesWithoutDust, dustUniques } from '../disenchant/data'
import { poeColour } from './colours'
import { LOOT_COVERS } from './loot-presets'
import { chancingPicks } from './chancing'
import { lootPriceDiv } from './loot-game'

const props = defineProps<{
  store: LootFilterStore
  config: LootFilterWidget
  // Just these presets, as a section of a Loot page (Look & sound, Recipes,
  // Levelling): the window has no Presets tab since NeverSink went.
  only?: ReadonlyArray<keyof Presets>
}>()
const shown = (k: keyof Presets) => !props.only || props.only.includes(k)

const p = computed(() => props.config.presets)
// Presets the Loot tab and Equipment cover (Guy's pick, 2026-11-28).
const COVER_LABEL: Record<string, string> = { cheapCurrency: 'Hide cheap currency', cheapSplinters: 'Cheap splinters', cheapCards: 'Cheap cards', cheapUniques: 'Cheap uniques', lowMaps: 'Low maps', hideRgb: 'Hide R-G-B', sixSockets: '6 sockets', vendorQuality: 'Vendor quality', hideFlasks: 'Hide flasks' }
const covered = computed(() => LOOT_COVERS.filter(x => (x.equipment ? p.value.weights.on : p.value.currency.on) && (p.value[x.key] as { on?: boolean }).on).map(x => ({ ...x, label: COVER_LABEL[x.key] })))
const SWAPS: Record<string, string> = { Green: 'Blue', Brown: 'Yellow', Red: 'Orange', Pink: 'Purple' }

// What the price presets keep, read from NeverSink's file as it came.
const guard = () => props.store.sourceGuard.value ?? undefined

const cheap = computed(() => {
  const doc = props.store.doc.value
  const lookup = props.store.prices.lookup.value
  return doc && lookup ? cheapCurrencyBases(doc, lookup, p.value.cheapCurrency.chaos, guard()) : []
})

const cheapChaos = computed({
  get: () => p.value.cheapCurrency.chaos,
  set: (v: number) => { if (Number.isFinite(v) && v > 0 && v <= 50) p.value.cheapCurrency.chaos = v }
})

// Counted on the file as built: switched on, they are no longer commented out.
const neverSinkDust = computed(() => (props.store.doc.value?.blocks ?? []).filter(isNeverSinkDustTier).length)
const dustList = computed(() => {
  const items = props.store.prices.items.value
  return items.length ? dustBases(dustUniques(), items, p.value.dust.line, DUST_ILVL, basesWithoutDust()) : []
})
const dustLine = computed({
  get: () => p.value.dust.line,
  set: (v: number) => { if (Number.isFinite(v) && v >= 100 && v <= 1_000_000) p.value.dust.line = Math.round(v) }
})

const itemTiers = Array.from({ length: ITEM_TIER_MAX - ITEM_TIER_MIN + 1 }, (_, i) => ({ value: String(i + ITEM_TIER_MIN), label: String(i + ITEM_TIER_MIN) }))
const mapTiers = Array.from({ length: 16 }, (_, i) => ({ value: String(i + 2), label: String(i + 2) }))
// Custom has no button: it lights none, and clicking a chip is how it starts.
const SHORT: Record<string, string> = { auto: 'Auto', melee: 'Melee' }
const archetypeOptions = ARCHETYPES
  .filter(a => a.key !== 'custom')
  .map(a => ({ value: a.key, label: SHORT[a.key] ?? a.label }))
const ONE_HANDED = oneHandedClasses()
const WEAPON_GROUPS = [
  { label: 'One-handed', classes: gameWeaponClasses().filter(c => ONE_HANDED.includes(c)) },
  { label: 'Two-handed', classes: gameWeaponClasses().filter(c => !ONE_HANDED.includes(c)) }
]
function setArchetype (v: string) {
  const a = ARCHETYPES.find(x => x.key === v)
  // Off-hands picked by hand stay picked.
  if (a && a.key !== 'custom') p.value.weapons = { on: p.value.weapons.on, archetype: a.key, classes: [], ...(p.value.weapons.offHands ? { offHands: p.value.weapons.offHands } : {}) }
}

// A number field that only takes values in range.
function inRange (get: () => number, set: (v: number) => void, lo: number, hi: number, round = false) {
  return computed({
    get,
    set: (v: number) => { if (Number.isFinite(v) && v >= lo && v <= hi) set(round ? Math.round(v) : v) }
  })
}
const cardsChaos = inRange(() => p.value.cheapCards.chaos, v => { p.value.cheapCards.chaos = v }, 0.1, 50)
const uniquesChaos = inRange(() => p.value.cheapUniques.chaos, v => { p.value.cheapUniques.chaos = v }, 0.1, 50)
const splintersChaos = inRange(() => p.value.cheapSplinters.chaos, v => { p.value.cheapSplinters.chaos = v }, 0.1, 50)
const volumePercent = inRange(() => p.value.volume.percent, v => { p.value.volume.percent = v }, 5, 100, true)

const cards = computed(() => {
  const doc = props.store.doc.value
  const lookup = props.store.prices.lookup.value
  return doc && lookup && p.value.cheapCards.on ? [...cheapCards(doc, lookup, p.value.cheapCards.chaos, guard()).values()].flat() : null
})
const splinters = computed(() => {
  const doc = props.store.doc.value
  const lookup = props.store.prices.lookup.value
  return doc && lookup && p.value.cheapSplinters.on ? [...cheapSplinters(doc, lookup, p.value.cheapSplinters.chaos, guard()).values()].flat() : null
})
function priceNote (list: string[] | null): string {
  if (!props.store.prices.lookup.value) return 'Waiting for poe.ninja prices.'
  if (!list?.length) return 'Nothing in your filter is that cheap today.'
  return `${list.length} base${list.length === 1 ? '' : 's'}: ${list.slice(0, 6).join(', ')}${list.length > 6 ? ` and ${list.length - 6} more` : ''}.`
}

const build = props.store.buildInput
const uniqueNote = computed(() => {
  const doc = props.store.doc.value
  if (!props.store.prices.items.value.length || !doc || !p.value.cheapUniques.on) return 'Waiting for poe.ninja prices.'
  const d = p.value.dust
  const keep = [...(d.on ? neverSinkDustBases(doc) : []), ...(d.on && d.fromPrices ? dustList.value : []), ...(build.value?.uniqueBases ?? [])]
  return priceNote(cheapUniqueBases(doc, props.store.prices.breakdown.value, p.value.cheapUniques.chaos, keep, guard()))
})
// Chancing bases (chancing.ts): the ones at the line today, dearest first.
const chancingDiv = inRange(() => p.value.chancing.div, v => { p.value.chancing.div = v }, 0.1, 1000)
const chanceDivine = computed(() => props.store.prices.chanceDivine?.value ?? null)
const chancingList = computed(() => {
  const list = props.store.prices.chance?.value
  const div = chanceDivine.value
  return list && div ? chancingPicks(list, p.value.chancing.div * div) : []
})
const chancingNote = computed(() => {
  if (!props.store.prices.chance?.value || !chanceDivine.value) return "Waiting for poe.ninja prices. Until then NeverSink's chancing list decides."
  const n = chancingList.value.length
  return n ? `${n} base${n === 1 ? '' : 's'} at the line today, in place of NeverSink's chancing list.` : "No base reaches the line today, so none shows as a chancing base."
})
const priceDiv = (v: number) => lootPriceDiv(v, chanceDivine.value)
const pct = (share: number) => {
  const v = share * 100
  return v >= 10 ? `${Math.round(v)}%` : `${Number(v.toPrecision(1))}%`
}

// Auto with no build hides nothing, so every chip shows as kept.
const keptWeapons = computed(() => archetypeClasses(p.value, build.value?.weaponClasses ?? null) ?? gameWeaponClasses())
function toggleWeapon (c: string) {
  p.value.weapons = toggleWeaponClass(p.value, build.value?.weaponClasses ?? null, c)
}
const weaponNote = computed(() => {
  const keep = archetypeClasses(p.value, build.value?.weaponClasses ?? null)
  if (!keep) return 'No weapons in your PoB build yet, so nothing is hidden. Pick a build type or click a weapon type to hide it.'
  if (!keep.length) return 'Nothing kept: every white and blue weapon is hidden.'
  const custom = p.value.weapons.archetype === 'custom' ? 'Custom. ' : ''
  const hidden = gameWeaponClasses().length - keep.length
  return custom + (hidden ? `Keeps ${keep.length} of ${gameWeaponClasses().length} weapon types.` : 'Keeps every weapon type, so nothing is hidden.')
})

const biggerSize = computed({
  get: () => p.value.bigger.size,
  set: (v: number) => { if (Number.isInteger(v) && v >= 25 && v <= 45) p.value.bigger.size = v }
})

function toggleSlot (key: string) {
  const slots = p.value.chaosRecipe.slots
  p.value.chaosRecipe.slots = slots.includes(key) ? slots.filter(s => s !== key) : [...slots, key]
}
</script>

<style module>
.covers { margin: 0; padding-left: 1.2em; }
.weaponGroups {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 4px 8px;
  align-items: baseline;
}
.wrap {
  max-height: min(36rem, calc(70vh / var(--w-ui-scale, 1)));
  /* Fills the window once it's resized (WPanel's data-w-sized). */
  flex: 1 1 auto;
  min-height: 0;
  padding: 8px var(--w-pad) 12px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.bare { max-height: none; flex: none; padding: 8px 0 0; }
:global([data-w-sized]) .wrap { max-height: none; }
.card {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding: 8px 10px;
  background: var(--w-panel-2);
  border-radius: var(--w-r-sm);
}
.swatch {
  display: inline-block;
  width: 8px;
  height: 8px;
  border-radius: var(--w-r-sm);
}
.chanceList {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
  font-size: var(--w-fs-sm);
}
.chanceRow {
  display: grid;
  grid-template-columns: 10rem 4.5rem 1fr;
  gap: 8px;
  align-items: baseline;
}
.chanceBase { color: var(--w-text); }
.chanceAvg { font-variant-numeric: tabular-nums; text-align: right; }
.chanceUniques { display: flex; flex-wrap: wrap; gap: 2px 10px; }
.chanceUnique { color: var(--w-r-unique, #af6025); }
.dot {
  display: inline-block;
  width: 8px;
  height: 8px;
  border-radius: 50%;
}
</style>
