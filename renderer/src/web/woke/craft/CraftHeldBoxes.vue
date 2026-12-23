<template>
  <!-- The two boxes on the right while the held currency has results of its own
       (Guy, 24 Dec, layout A): same places and sizes as Prefixes and Suffixes. -->
  <template v-if="corrupting">
    <div :class="[css.side, css.box]" data-craft-box data-craft-outcomes>
      <div :class="css.sideHead"><span>What {{ corrupting.what }} can do</span><span class="w-dim" :class="css.small" data-craft-each>{{ corrupting.each === 1 ? 'always' : `each ${pct(corrupting.each)}` }} <i :class="css.help" :title="corrupting.why">?</i></span></div>
      <section :class="css.group" style="--row-cols: 5rem minmax(0, 1fr)">
        <CraftOutcomes :outcomes="corrupting.outcomes" :badge="corrupting.badge" :lit="lit" @hover="id => emit('hover', id)" />
      </section>
    </div>
    <div :class="[css.side, css.box]" data-craft-box data-craft-vaal-list>
      <div :class="css.sideHead"><span>{{ listTitle }}</span><span v-if="lists.length === 1" class="w-dim" :class="css.small" data-craft-list-count>{{ lists[0].list!.length }}<template v-if="lists[0].list!.length > 1 && !lists[0].chances"> · each {{ pct(1 / lists[0].list!.length) }}</template></span></div>
      <section v-for="o in shown" :key="o.id" :class="css.group" :style="{ '--row-cols': o.chances ? 'minmax(0, 1fr) auto' : 'minmax(0, 1fr)' }">
        <div v-for="e in o.list" :key="e" :class="css.row" data-craft-enchant><span :class="css.rowText"><span v-for="(l, j) in e.split('\n')" :key="j" class="block"><CraftText :text="l" /></span></span><span v-if="o.chances" class="w-num" :class="css.chance" data-craft-enchant-chance>{{ pct(o.chances[lineAt(o.id, e)]) }}</span></div>
      </section>
      <div v-if="!lists.length" class="w-dim" :class="css.small" data-craft-list-none>{{ has('implicit') ? "Which implicits it can give this item isn't in our data." : has('sac') ? 'It has no corruption enchantment to upgrade.' : 'None for this item in our data.' }}</div>
      <div v-else-if="!shown.length" class="w-dim" :class="css.small">Nothing here with this search.</div>
    </div>
  </template>
  <template v-else>
    <div :class="[css.side, css.box]" data-craft-box>
      <div :class="css.sideHead"><span>Totals after a Divine</span></div>
      <CraftTotals v-if="stats.length" :stats="stats" />
      <div v-else class="w-dim" :class="css.small">No totals a Divine Orb can change.</div>
    </div>
    <div :class="[css.side, css.box]" data-craft-box>
      <div :class="css.sideHead"><span>Each number in its range</span><span class="w-dim" :class="css.small">{{ rolls.length || '' }}</span></div>
      <CraftRollRows :rolls="rolls" />
    </div>
  </template>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import CraftOutcomes from './CraftOutcomes.vue'
import CraftRollRows from './CraftRollRows.vue'
import CraftText from './CraftText.vue'
import CraftTotals from './CraftTotals.vue'
import type { HeldCorrupting } from './corrupting'
import type { RollRow, StatOutcome } from './divine'
import { pct } from './sim'
import css from './craft-lists.module.css'

const props = defineProps<{
  /** What a corrupting currency can do; null: the rolls. */
  corrupting: HeldCorrupting | null
  /** The outcome hovered. */
  lit: string | null
  /** Whether the search box's words are all in a line. */
  matches: (text: string) => boolean
  stats: StatOutcome[]
  rolls: RollRow[]
}>()
const emit = defineEmits<{ hover: [string | null] }>()

const has = (id: string) => !!props.corrupting?.outcomes.some(o => o.id === id)
const lists = computed(() => props.corrupting?.outcomes.filter(o => o.list?.length) ?? [])
// The search hides rows, not their chances.
const lineAt = (id: string, e: string) => lists.value.find(o => o.id === id)!.list!.indexOf(e)
const shown = computed(() => lists.value.map(o => ({ ...o, list: o.list!.filter(props.matches) })).filter(o => o.list.length))
const listTitle = computed(() => {
  return has('sac') ? 'Its enchantment, upgraded' : has('cult') ? 'Its own pool' : has('implicit') ? 'Corrupted implicits' : 'Corrupted enchantments'
})
</script>
