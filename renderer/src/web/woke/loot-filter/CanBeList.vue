<template>
  <!-- What a unique base can be (can-be.ts): the Alt+F card and the Loot
       tab's row panel show the same list (Guy's layout A, 2026-11-30). -->
  <div :class="$style.uq" data-currency-card-uniques>
    <div :class="$style.uqRow" class="w-faint" aria-hidden="true" data-no-item-tip="column heads">
      <span /><span /><span :class="$style.head">Can be<WInfo :text="HELP" /></span><span :class="[$style.uqNum, $style.head]">Chance</span><span :class="[$style.uqNum, $style.head]">Price</span><span :class="$style.head">Step</span>
    </div>
    <template v-for="u in rows" :key="u.key">
      <div v-if="u.avg" :class="[$style.uqRow, $style.avg]" data-currency-card-avg>
        <span /><span />
        <span :class="$style.uqName" title="The average drop: what the filter prices the base by">Average</span>
        <span :class="$style.uqNum" />
        <span :class="$style.uqNum">{{ chaosText(u.chaos) }}</span>
        <span :class="$style.uqStep">{{ CSTEP_NAMES[u.step] }}</span>
      </div>
      <label v-else-if="u.noDrop && u.boss" :class="[$style.uqRow, $style.noDrop]" data-currency-card-no-drop data-currency-card-boss
        title="Only a boss drops it, so it's left out of the average. Tick it while you farm that boss to count it in this base's price.">
        <input type="checkbox" :checked="Boolean(u.bossIn)" :aria-label="`Count ${u.name} in the average while you farm its boss`" data-loot-boss-in @change="emit('bossIn', u.name)">
        <WIcon :item="u.name" ns="UNIQUE" size="md" />
        <span v-item-tip="{ name: u.name }" :class="$style.uqName">{{ u.name }}</span>
        <span :class="[$style.uqNum, $style.boss]"><i class="fas fa-skull" aria-hidden="true" /> boss only</span>
        <span :class="$style.uqNum">{{ u.chaos > 0 ? chaosText(u.chaos) : '–' }}</span>
        <span :class="$style.uqStep">{{ u.chaos > 0 ? CSTEP_NAMES[u.step] : '' }}</span>
      </label>
      <div v-else-if="u.noDrop" :class="[$style.uqRow, $style.noDrop]" data-currency-card-no-drop>
        <span />
        <WIcon :item="u.name" ns="UNIQUE" size="md" />
        <span v-item-tip="{ name: u.name }" :class="$style.uqName">{{ u.name }}</span>
        <span :class="$style.uqNum"><span :class="$style.chip" title="Drops only from a special source, never at random, so it's not in the average">can't drop</span></span>
        <span :class="$style.uqNum">{{ u.chaos > 0 ? chaosText(u.chaos) : '–' }}</span>
        <span :class="$style.uqStep" />
      </div>
      <label v-else :class="[$style.uqRow, { [$style.uqOut]: !u.counted }]" :title="u.bossIn ? 'A boss drop you count in while you farm that boss' : u.chase ? 'Chase (T0): never in the average, the base shows in Chase uniques' : u.out ? 'Left out of the average' : 'Counted in the average'">
        <input v-if="u.bossIn" type="checkbox" :checked="true" :aria-label="`Stop counting ${u.name}, a boss drop, in the average`" data-loot-boss-in @change="emit('bossIn', u.name)">
        <input v-else type="checkbox" :checked="!u.out" :disabled="u.chase && !u.out" :aria-label="`Count ${u.name} in the average`" data-loot-not-avg @change="emit('notAvg', u.name)">
        <WIcon :item="u.name" ns="UNIQUE" size="md" />
        <span v-item-tip="{ name: u.name }" :class="$style.uqName">{{ u.name }}</span>
        <span :class="[$style.uqNum, { [$style.boss]: u.bossIn }]"><template v-if="u.bossIn"><i class="fas fa-skull" aria-hidden="true" /> </template>{{ u.chase ? 'chase' : u.out ? 'left out' : u.chance }}</span>
        <span :class="$style.uqNum">{{ chaosText(u.chaos) }}</span>
        <span :class="$style.uqStep">{{ CSTEP_NAMES[u.step] }}</span>
      </label>
    </template>
  </div>
</template>

<script setup lang="ts">
import { lootToShown, lootUnit } from './loot-game'
import { WIcon, WInfo, vItemTip } from '../ui'
import { CSTEP_NAMES } from './currency-settings'
import type { CanBe } from './can-be'

defineProps<{ rows: readonly CanBe[] }>()
const emit = defineEmits<{ notAvg: [name: string], bossIn: [name: string] }>()
const chaosText = (v: number) => { const u = lootUnit(v); v = lootToShown(v); return `${v >= 10 ? Math.round(v) : Number(v.toPrecision(2))}${u}` }
const HELP = `Every unique this base can drop as, with its chance, price and the step that price gets.
- The base is priced by the average drop, shown between the rows at its price.
- Untick a unique to leave it out of the average (a special drop you never see).
- A chase unique is never in the average: the base shows in Chase uniques.
- A boss-only unique is left out. Tick it while you farm that boss to count it in.`
</script>

<style module>
/* Unique art is tall: a bigger box so it reads (Guy 2026-12-16). */
.uq { --w-icon-md: 28px; display: flex; flex-direction: column; gap: 1px; font-size: var(--w-fs-sm); }
.uqRow { display: grid; grid-template-columns: 16px var(--w-icon-md) minmax(0, 1fr) auto 3.6em 3.6em; align-items: center; gap: 6px; padding: 1px 0; cursor: pointer; }
.uqRow input { accent-color: #c8a565; margin: 0; }
.head { display: inline-flex; align-items: center; gap: 4px; font-size: var(--w-fs-xs); cursor: default; }
.uqName { color: #af6025; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.uqNum { text-align: right; color: var(--w-dim); font-variant-numeric: tabular-nums; font-size: var(--w-fs-xs); white-space: nowrap; }
.uqStep { color: var(--w-fg); font-size: var(--w-fs-xs); }
.uqOut .uqName { color: var(--w-faint); text-decoration: line-through; }
.noDrop .uqName { color: var(--w-dim); }
.boss { color: #c4524a; }
.chip { padding: 0 5px; border: 1px solid var(--w-line); border-radius: var(--w-r-sm); color: var(--w-faint); white-space: nowrap; }
.avg { cursor: default; border-top: 1px dashed var(--w-line); border-bottom: 1px dashed var(--w-line); }
.avg .uqName { color: var(--w-fg); }
</style>
