<template>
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

  <slot />

  <!-- Next to buy -->
  <template v-if="upgrades.rows.length">
    <div :class="$style.heading" class="flex">
      <span>Next to buy</span>
      <span v-if="upgrades.chaos" class="ml-auto normal-case tracking-normal">{{ upgrades.atLeast ? 'from ' : '' }}<WPrice :chaos="upgrades.chaos" :divine="divine" /> to finish</span>
    </div>
    <button v-for="(u, i) in upgrades.rows" :key="u.slot" type="button" :class="$style.buy" class="w-focusable" :data-testid="buyTestid"
      :title="`Price check ${u.item.name}${u.unique ? '' : ' with its stats'}`" @click="openPriceCheck(u.item, $event)"
      data-item-tip @mouseenter="showTip($event, { kind: 'item', item: u.item })" @mouseleave="hideTip">
      <span class="w-faint w-num">{{ i + 1 }}.</span>
      <span class="w-trunc" :class="pobRarityClass(u.item)">{{ upgradeName(u.item) }}</span>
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
    <span class="w-trunc" :class="pobRarityClass(r.build, 'w-faint')" :data-item-tip="r.build ? '' : undefined" @mouseenter="r.build && showTip($event, { kind: 'item', item: r.build, compare: compare?.(r.slot, r.build) ?? undefined })" @mouseleave="hideTip">{{ r.build ? r.build.name : '—' }}</span>
    <span class="w-trunc" :class="pobRarityClass(r.worn, 'w-faint')" :data-item-tip="r.worn ? '' : undefined" @mouseenter="r.worn && showTip($event, { kind: 'item', item: r.worn })" @mouseleave="hideTip">{{ r.worn ? r.worn.name : 'empty' }}</span>
    <span :class="[$style.state, stateTone(r.state)]">{{ STATE[r.state] }}</span>
  </div>

  <!-- Jewels -->
  <template v-if="diff.jewels.length">
    <div :class="$style.heading">Jewels</div>
    <div v-for="r in diff.jewels" :key="r.node" :class="$style.gear">
      <span class="w-faint w-trunc" :title="r.socket || noSocket.title">{{ shortSocket(r.socket) }}</span>
      <span class="w-trunc" :class="pobRarityClass(r.build, 'w-faint')" :data-item-tip="r.build ? '' : undefined" @mouseenter="r.build && showTip($event, { kind: 'item', item: r.build })" @mouseleave="hideTip">{{ r.build ? r.build.name : '—' }}</span>
      <span class="w-trunc" :class="pobRarityClass(r.worn, 'w-faint')" :data-item-tip="r.worn ? '' : undefined" @mouseenter="r.worn && showTip($event, { kind: 'item', item: r.worn })" @mouseleave="hideTip">{{ r.worn ? r.worn.name : 'empty' }}</span>
      <span :class="[$style.state, stateTone(r.state)]">{{ STATE[r.state] }}</span>
    </div>
  </template>
</template>

<script setup lang="ts">
// The Character tab's rows both games share: the tree to take and refund, what
// to buy next, gear and jewels, the build against your character. The slot
// sits under the tree: each game's own resists and attributes.
import { computed, onBeforeUnmount, onMounted } from 'vue'
import { useFold } from '../ui/fold'
import { WButton, WPrice } from '../ui'
import { hideTip, showTip } from '../ui/tooltip/tooltip'
import type { WornCompare } from './worn-compare'
import { slotLabel } from './build-model'
import { upgradeList } from './character'
import type { CharacterDiff, GearState } from './character'
import { isPobUnique, pobItemLabel, pobRarityClass } from './item-look'
import { openPriceCheck } from './open-price-check'
import type { TreeNode } from './passive-tree'
import { useUniquePrice } from './unique-price'
import type { PobItem } from './widget'

const props = defineProps<{
  diff: CharacterDiff
  // A jewel socket the tree data has no name for.
  noSocket: { short: string, title: string }
  // What you wear, beside the build's item in its tooltip.
  compare?: (slot: string, item: PobItem) => WornCompare | null
  buyTestid?: string
}>()
const emit = defineEmits<{ (e: 'tree', title: string): void }>()

// Next to buy: what differs, cheapest unique first.
const prices = useUniquePrice()
const divine = prices.divine
onMounted(prices.fetch)
// Rows show at once; prices and the total once poe.ninja's rates are in.
const upgrades = computed(() => upgradeList(props.diff.gear, item => divine.value != null ? prices.priceOf(item) : null))
function upgradeName (item: PobItem) {
  const label = pobItemLabel(item)
  return isPobUnique(item) ? label : item.rarity === 'RARE' ? `Rare ${label}` : item.rarity === 'MAGIC' ? `Magic ${label}` : label
}

// The notables to take and refund fold under their counts.
const namesOpen = useFold('pob.tree-notables')
function names (nodes: TreeNode[]) {
  const shown = nodes.slice(0, 8).map(n => n.name)
  return shown.join(', ') + (nodes.length > shown.length ? ` and ${nodes.length - shown.length} more` : '')
}

const STATE: Record<GearState, string> = { match: 'match', base: 'same base', differs: 'differs', missing: 'missing', extra: 'not in build' }
function stateTone (s: GearState) {
  return s === 'match' || s === 'base' ? 'w-up' : s === 'extra' ? 'w-faint' : 'w-down'
}
// "Large Jewel Socket" -> "Large".
function shortSocket (name: string) {
  return name ? name.replace(/\s*Jewel Socket$/i, '') || 'Socket' : props.noSocket.short
}

onBeforeUnmount(hideTip)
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
</style>
