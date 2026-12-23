<template>
  <div>
    <div class="flex items-center gap-2 pt-1">
      <span v-if="char" class="w-trunc">
        {{ char.name || entryName }} · {{ char.details.ascendClassName || char.details.className }}<template v-if="char.details.level != null"> {{ char.details.level }}</template>
        <span class="w-faint text-xs" :title="`${char.entry.relPath} in your PoB builds folder`"> · PoB import {{ ago }}</span>
      </span>
      <span v-else-if="state.pending || !state.looked" class="w-dim">Looking for your character's PoB import…</span>
      <span v-else-if="name" class="w-dim">No PoB import of {{ name }} yet.</span>
      <span v-else class="w-dim">No PoB import of a character yet.</span>
      <WButton size="sm" class="ml-auto" icon="fas fa-sync-alt" :disabled="state.pending" title="Look in the builds folder again, after importing or re-importing in Path of Building" @click="look">Look again</WButton>
      <WButton v-if="char" size="sm" icon="fas fa-external-link-alt" :title="`Open ${entryName} in Path of Building, to re-import it there (Import/Export Build)`" @click="openImport">Open in PoB</WButton>
    </div>
    <div v-if="candidates.length > 1" class="flex items-center gap-2 pt-1 text-xs">
      <span class="w-faint">Several builds came from this import:</span>
      <WSelect :model-value="char?.entry.relPath ?? ''" :options="candidateOptions" aria-label="Which build is your character" @update:model-value="pickBuild" />
    </div>
    <div v-if="state.error" class="w-down text-xs pt-1">{{ state.error }}</div>
    <div v-if="openError" class="w-down text-xs pt-1">{{ openError }}</div>
    <div v-if="!char && state.looked && !state.pending" class="w-faint text-xs pt-1">
      In Path of Building (PoE 2): Import/Export Build › Import from website, pick {{ name || 'your character' }} and save. PoE 2's characters can only be read signed in, as PoB is, so the import stands in for your character. Re-import it there to bring it up to date.
    </div>
    <div v-else class="w-faint text-xs pt-1">Your character as PoB last imported it, kept apart from the build: this never changes either.</div>

    <div v-if="char && isImport" class="w-dim pt-2">This build is your character's import: pick the build you follow to compare with it.</div>
    <template v-else-if="diff">
      <!-- Tree -->
      <div :class="$style.heading">Passive tree<template v-if="diff.treeTitle"> · {{ diff.treeTitle }}</template></div>
      <template v-if="diff.tree">
        <div class="flex items-center gap-2 flex-wrap">
          <button v-if="diff.tree.addedNames.length || diff.tree.removedNames.length" type="button" class="w-focusable flex items-center gap-2"
            :aria-expanded="namesOpen" :title="namesOpen ? 'Hide the notables' : 'Show which notables'" @click="namesOpen = !namesOpen">
            <i class="fas text-xs w-faint" :class="namesOpen ? 'fa-chevron-down' : 'fa-chevron-right'" />
            <span :class="$style.take">{{ diff.tree.added }} to take</span>
            <span class="w-down">{{ diff.tree.removed }} to refund</span>
          </button>
          <template v-else>
            <span :class="$style.take">{{ diff.tree.added }} to take</span>
            <span class="w-down">{{ diff.tree.removed }} to refund</span>
          </template>
          <WButton v-if="diff.treeTitle" size="sm" class="ml-auto" icon="fas fa-project-diagram" @click="emit('tree', diff.treeTitle)">Show on tree</WButton>
        </div>
        <div v-if="namesOpen && diff.tree.addedNames.length" class="text-xs pt-1"><span class="w-faint">Take: </span><span :class="$style.take">{{ names(diff.tree.addedNames) }}</span></div>
        <div v-if="namesOpen && diff.tree.removedNames.length" class="text-xs pt-1"><span class="w-faint">Refund: </span><span class="w-down">{{ names(diff.tree.removedNames) }}</span></div>
      </template>
      <div v-else class="w-dim text-xs">The build has no passive tree to compare.</div>

      <!-- Resists and attributes (Guy's pick B), from PoB's own numbers. -->
      <template v-if="defences">
        <div :class="$style.heading">Resists and attributes</div>
        <div :class="$style.defGrid" data-testid="poe2-char-defences">
          <span />
          <span class="w-faint text-xs">You</span>
          <span v-if="defences.withBuild" class="w-faint text-xs">With the build's gear</span>
          <template v-for="r in POE2_RESISTS" :key="r">
            <span :class="$style[`res${r}`]">{{ r }}</span>
            <span class="w-num" :class="resTone(r, defences.now)" :title="resTitle(r, defences.now)">{{ resText(r, defences.now) }}</span>
            <span v-if="defences.withBuild" class="w-num" :class="resTone(r, defences.withBuild)" :title="resTitle(r, defences.withBuild)">{{ resText(r, defences.withBuild) }}</span>
          </template>
          <template v-for="[k, name] in POE2_ATTRIBUTES" :key="k">
            <span class="w-dim">{{ name }}</span>
            <span class="w-num">{{ defences.now.attr[k] }}</span>
            <span v-if="defences.withBuild" class="w-num">{{ defences.withBuild.attr[k] }}</span>
          </template>
        </div>
        <div class="w-faint text-xs pt-1">As Path of Building worked them out when each file was saved.</div>
        <template v-if="defences.needs.length">
          <div :class="$style.heading">Can't use yet</div>
          <div v-for="n in defences.needs" :key="n.attr" :class="$style.need">
            <span>The build's gear and skills, with your gear now</span>
            <span class="w-down text-xs">need {{ n.need }} {{ n.attr }}, you have {{ n.have }}</span>
          </div>
        </template>
      </template>

      <!-- Next to buy (Guy's pick B): what differs, cheapest unique first. -->
      <template v-if="upgrades.rows.length">
        <div :class="$style.heading" class="flex">
          <span>Next to buy</span>
          <span v-if="upgrades.chaos" class="ml-auto normal-case tracking-normal">{{ upgrades.atLeast ? 'from ' : '' }}<WPrice :chaos="upgrades.chaos" :divine="divine" /> to finish</span>
        </div>
        <button v-for="(u, i) in upgrades.rows" :key="u.slot" type="button" :class="$style.buy" class="w-focusable" data-testid="poe2-char-buy"
          :title="`Price check ${u.item.name}${u.unique ? '' : ' with its stats'}`" @click="openPriceCheck(u.item, $event)"
          data-item-tip @mouseenter="showTip($event, { kind: 'item', item: u.item })" @mouseleave="hideTip">
          <span class="w-faint w-num">{{ i + 1 }}.</span>
          <span class="w-trunc" :class="rarityClass(u.item)">{{ upgradeName(u.item) }}</span>
          <span class="w-faint text-xs">{{ slotLabel(u.slot) }}</span>
          <span class="ml-auto whitespace-nowrap">
            <template v-if="u.price"><WPrice :chaos="u.price.chaos" :divine="divine" /><template v-if="u.price.high != null"><span class="w-dim text-xs"> to </span><WPrice :chaos="u.price.high" :divine="divine" /></template></template>
            <WPrice v-else-if="u.unique && divine != null" :chaos="null" class="text-xs" />
            <span v-else class="w-dim text-xs">{{ u.unique ? 'pricing…' : 'price check' }}</span>
          </span>
        </button>
      </template>

      <!-- Gear -->
      <div :class="$style.heading">Gear</div>
      <div v-if="!diff.gear.length" class="w-dim text-xs">No gear in the build's item set.</div>
      <div v-for="r in diff.gear" :key="r.slot" :class="$style.gear">
        <span class="w-faint">{{ slotLabel(r.slot) }}</span>
        <span class="w-trunc" :class="rarityClass(r.build)" :data-item-tip="r.build ? '' : undefined" @mouseenter="r.build && showTip($event, { kind: 'item', item: r.build })" @mouseleave="hideTip">{{ r.build ? r.build.name : '—' }}</span>
        <span class="w-trunc" :class="rarityClass(r.worn)" :data-item-tip="r.worn ? '' : undefined" @mouseenter="r.worn && showTip($event, { kind: 'item', item: r.worn })" @mouseleave="hideTip">{{ r.worn ? r.worn.name : 'empty' }}</span>
        <span :class="[$style.state, stateTone(r.state)]">{{ STATE[r.state] }}</span>
      </div>

      <!-- Jewels -->
      <template v-if="diff.jewels.length">
        <div :class="$style.heading">Jewels</div>
        <div v-for="r in diff.jewels" :key="r.node" :class="$style.gear">
          <span class="w-faint w-trunc" :title="r.socket || 'A jewel socket'">{{ shortSocket(r.socket) }}</span>
          <span class="w-trunc" :class="rarityClass(r.build)" :data-item-tip="r.build ? '' : undefined" @mouseenter="r.build && showTip($event, { kind: 'item', item: r.build })" @mouseleave="hideTip">{{ r.build ? r.build.name : '—' }}</span>
          <span class="w-trunc" :class="rarityClass(r.worn)" :data-item-tip="r.worn ? '' : undefined" @mouseenter="r.worn && showTip($event, { kind: 'item', item: r.worn })" @mouseleave="hideTip">{{ r.worn ? r.worn.name : 'empty' }}</span>
          <span :class="[$style.state, stateTone(r.state)]">{{ STATE[r.state] }}</span>
        </div>
      </template>

      <!-- Skills -->
      <div :class="$style.heading">Skills</div>
      <div v-if="!diff.gems.length" class="w-dim text-xs">No skills in the build's skill set.</div>
      <div v-for="(g, i) in diff.gems" :key="i" :class="$style.gems">
        <GemName v-for="x in g.gems" :key="x.name" :name="x.name.replace(/ Support$/, '')" size="sm" :class="[$style.gem, { [$style.missing]: !x.have }]" :title="x.have ? 'On your character' : 'Missing on your character'" />
        <GemName v-for="x in g.extra" :key="'x' + x" :name="x.replace(/ Support$/, '')" size="sm" struck :class="[$style.gem, $style.extra]" title="On your character with these, not in the build" />
      </div>
    </template>
    <div v-else-if="char && !details" class="w-dim pt-2">Loading the build…</div>
  </div>
</template>

<script setup lang="ts">
// PoE 2's Character tab (poe2/character.ts): the build against your character
// as Path of Building (PoE 2) imported it.
import { computed, onBeforeUnmount, onMounted, shallowRef, toRef, watch } from 'vue'
import { useFold } from '../../ui/fold'
import { WButton, WPrice, WSelect } from '../../ui'
import { openPriceCheck } from '../open-price-check'
import { useUniquePrice } from '../unique-price'
import { hideTip, showTip } from '../../ui/tooltip/tooltip'
import { pobApi } from '../widget'
import { slotLabel } from '../build-model'
import { upgradeList } from '../character'
import { agoLong } from '../../ui/format'
import type { GearState } from '../character'
import type { TreeNode } from '../passive-tree'
import type { LoadoutPick, PobBuildsWidget, PobDetails, PobItem } from '../widget'
import GemName from '../GemName.vue'
import { POE2_ATTRIBUTES, POE2_RESISTS, lookForCharacter, poe2CharName, poe2Character, poe2CharacterCandidates, poe2CharacterState, poe2Defences, usePoe2CharacterDiff } from './character'
import type { Poe2Resist, Poe2Side } from './character'

const props = defineProps<{ config: PobBuildsWidget, details: PobDetails | null, pick: LoadoutPick | undefined, relPath: string }>()
const emit = defineEmits<{ (e: 'tree', title: string): void }>()

const state = poe2CharacterState
const char = poe2Character
const name = computed(() => poe2CharName())
const entryName = computed(() => char.value?.entry.name ?? '')
const isImport = computed(() => char.value?.entry.relPath === props.relPath)
const diff = usePoe2CharacterDiff(toRef(props, 'details'), toRef(props, 'pick'), toRef(props, 'relPath'))

function look () { lookForCharacter(props.config).catch(() => {}) }
onMounted(look)

// Resists and attributes: PoB's numbers for you and for the build.
const defences = computed(() => char.value && props.details && !isImport.value ? poe2Defences(char.value, props.details) : null)
const resText = (r: Poe2Resist, d: Poe2Side) => d.over[r] > 0 ? `${d.res[r]}% (+${d.over[r]})` : `${d.res[r]}%`
const resTitle = (r: Poe2Resist, d: Poe2Side) => d.over[r] > 0 ? `${d.over[r]}% over the cap` : `${r} resistance`
function resTone (r: Poe2Resist, d: Poe2Side) {
  if (d.res[r] >= 75) return 'w-up'
  return r === 'Chaos' && d.res[r] >= 0 ? 'w-dim' : 'w-down'
}

// Next to buy: gear that differs or is missing, priced uniques first.
const prices = useUniquePrice()
const divine = prices.divine
onMounted(prices.fetch)
const upgrades = computed(() => diff.value
  ? upgradeList(diff.value.gear, item => divine.value != null ? prices.priceOf(item) : null)
  : { rows: [], chaos: 0, atLeast: false })
function upgradeName (item: PobItem) {
  if (item.rarity === 'UNIQUE' || item.rarity === 'RELIC') return item.name
  const base = item.base || item.name
  return item.rarity === 'RARE' ? `Rare ${base}` : item.rarity === 'MAGIC' ? `Magic ${base}` : base
}
// Playing another character: its own import.
watch(name, look)

// PoB keeps the import's tag on builds saved from it: pick which is you.
const candidates = poe2CharacterCandidates
const candidateOptions = computed(() => candidates.value.map(b => ({ value: b.relPath, label: b.name })))
function pickBuild (relPath: string) {
  props.config.poe2CharacterBuild = relPath
  look()
}

const namesOpen = useFold('pob.tree-notables')

const now = shallowRef(Date.now())
const tick = setInterval(() => { now.value = Date.now() }, 30_000)
onBeforeUnmount(() => { clearInterval(tick); hideTip() })
const ago = computed(() => char.value ? agoLong(char.value.entry.mtime, now.value) : '')

const STATE: Record<GearState, string> = { match: 'match', base: 'same base', differs: 'differs', missing: 'missing', extra: 'not in build' }
function stateTone (s: GearState) {
  return s === 'match' || s === 'base' ? 'w-up' : s === 'extra' ? 'w-faint' : 'w-down'
}
function rarityClass (item: PobItem | null) {
  if (!item) return 'w-faint'
  return `w-rarity-${item.rarity === 'RELIC' ? 'unique' : item.rarity.toLowerCase()}`
}
function shortSocket (s: string) {
  return s ? s.replace(/\s*Jewel Socket$/i, '') || 'Socket' : 'Socket'
}
function names (nodes: TreeNode[]) {
  const shown = nodes.slice(0, 8).map(n => n.name)
  return shown.join(', ') + (nodes.length > shown.length ? ` and ${nodes.length - shown.length} more` : '')
}

const openError = shallowRef('')
function openImport () {
  const c = char.value
  if (!c) return
  openError.value = ''
  pobApi.open(props.config, c.entry.relPath).catch((e: Error) => { openError.value = e.message })
}
</script>

<style module>
.heading {
  padding: 8px 0 2px;
  font-size: var(--w-fs-caps);
  text-transform: var(--w-caps-case);
  letter-spacing: 0.08em;
  color: var(--w-faint);
  font-family: var(--w-caps-face);
}
.take {
  color: var(--w-accent);
}
.gear {
  display: grid;
  grid-template-columns: 5.5rem minmax(0, 1fr) minmax(0, 1fr) auto;
  gap: 6px;
  align-items: baseline;
  padding: 1px 0;
}
.state {
  font-size: var(--w-fs-xs);
  white-space: nowrap;
}
.defGrid {
  display: grid;
  grid-template-columns: 6rem auto auto;
  justify-content: start;
  column-gap: 16px;
  row-gap: 1px;
  align-items: baseline;
}
.resFire { color: #d9543f; }
.resCold { color: #6a9fd8; }
.resLightning { color: #ffd700; }
.resChaos { color: #d02090; }
.need {
  display: flex;
  gap: 8px;
  align-items: baseline;
  justify-content: space-between;
  min-width: 0;
}
.buy {
  display: flex;
  align-items: baseline;
  gap: 6px;
  width: 100%;
  padding: 1px 0;
  text-align: left;
  min-width: 0;
}
.buy:hover {
  background: var(--w-hover, rgba(255, 255, 255, 0.04));
}
.gems {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  align-items: baseline;
  padding: 2px 0;
}
.gem {
  padding: 0 4px;
  border: 1px solid var(--w-border, #333);
  border-radius: 2px;
}
.missing {
  border-style: dashed;
  border-color: var(--w-accent);
}
.extra {
  color: var(--w-down);
}
</style>
