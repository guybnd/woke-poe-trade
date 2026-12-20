<template>
  <!-- Essences under the card (Guy, 17 Dec, pick A): one row per type, its
       ranks left to right, real icons. Ranks this item can't take now are dim.
       Guy, 19 Dec (pick A): numbered rank heads, Prefixes then Suffixes under
       their own headings, one-rank essences in one row of their own. -->
  <div :class="[$style.box, lit && $style.lit]" data-craft-essence-grid>
    <div :class="$style.head" data-craft-fold @click="emit('fold')">
      <WFoldCaret :open="open" />
      <WIcon :item="icon" size="sm" fallback="fas fa-flask" title="" />
      <b>Essences</b>
      <span :class="$style.count">{{ new Set(grid.rows.map(r => r.type)).size + grid.single.length + grid.alloys.length }}</span>
      <span class="grow" />
      <span v-if="open" class="w-dim" :class="$style.note">click one to hold it</span>
    </div>
    <template v-if="open">
      <div v-if="!grid.rows.length && !grid.single.length && !grid.alloys.length" class="w-dim" :class="$style.note" data-craft-essence-none>No essence or alloy matches the search.</div>
      <div :class="$style.grid" :style="{ '--cols': Math.max(1, grid.ranks.length) }">
        <div v-if="grid.rows.length" :class="[$style.row, $style.heads]" data-craft-essence-heads>
          <span />
          <span v-for="h in grid.heads" :key="h.numeral" :class="$style.rankHead" :title="h.name" :data-craft-essence-rank="h.name">{{ h.numeral }}</span>
        </div>
        <template v-for="(r, i) in grid.rows" :key="`${r.type}|${r.side}`">
          <div v-if="!i || grid.rows[i - 1].side !== r.side" :class="$style.sideHead" :data-craft-essence-side="r.side">{{ r.side === 'prefix' ? 'Prefixes' : 'Suffixes' }}</div>
          <div :class="$style.row" :data-craft-essence-group="r.type" :data-craft-essence-for="r.side">
            <span :class="$style.name"><span class="w-trunc">{{ shortType(r.type) }}</span></span>
            <template v-for="(e, k) in r.cells" :key="k">
              <button
                v-if="e"
                v-item-tip="{ name: e.essence, delay: 300 }"
                data-tip-while-quiet
                :class="[$style.cell, { [$style.on]: held === e.essence, [$style.dimCell]: !takes(e) }]"
                :data-craft-essence="e.essence"
                :data-craft-essence-dim="takes(e) ? undefined : ''"
                @click="emit('pick', e)">
                <WIcon :item="e.essence" size="md" fallback="fas fa-flask" title="" />
              </button>
              <span v-else :class="$style.none" />
            </template>
          </div>
        </template>
        <!-- One rank only (PoE 1's corrupted essences, PoE 2's one-of-a-kind ones): one row, each its own icon. -->
        <div v-if="grid.single.length" :class="$style.row" data-craft-essence-single>
          <span :class="$style.name"><span class="w-trunc">{{ grid.singleName }}</span></span>
          <div :class="$style.alloys">
            <button
              v-for="e in grid.single" :key="e.essence"
              v-item-tip="{ name: e.essence, delay: 300 }"
              data-tip-while-quiet
              :class="[$style.cell, { [$style.on]: held === e.essence, [$style.dimCell]: !takes(e) }]"
              :data-craft-essence="e.essence"
              :data-craft-essence-dim="takes(e) ? undefined : ''"
              @click="emit('pick', e)">
              <WIcon :item="e.essence" size="md" fallback="fas fa-flask" title="" />
            </button>
          </div>
        </div>
        <!-- PoE 2's alloys: no ranks, so one row of them, each its own icon. -->
        <div v-if="grid.alloys.length" :class="$style.row" data-craft-alloys>
          <span :class="$style.name"><span class="w-trunc">Alloys</span></span>
          <div :class="$style.alloys">
            <button
              v-for="e in grid.alloys" :key="e.essence"
              v-item-tip="{ name: e.essence, delay: 300 }"
              data-tip-while-quiet
              :class="[$style.cell, { [$style.on]: held === e.essence, [$style.dimCell]: !takes(e) }]"
              :data-craft-essence="e.essence"
              :data-craft-alloy-for="e.gen"
              :data-craft-essence-dim="takes(e) ? undefined : ''"
              @click="emit('pick', e)">
              <WIcon :item="e.essence" size="md" fallback="fas fa-cube" title="" />
            </button>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { WIcon, vItemTip } from '../ui'
import WFoldCaret from '../ui/WFoldCaret.vue'
import { essenceGrid } from './rows'
import type { EssenceMod } from './pool'

const props = defineProps<{
  essences: EssenceMod[]
  /** Every essence for this item, before the search: tells one-rank types apart. */
  all?: EssenceMod[]
  takes: (e: EssenceMod) => boolean
  held: string | null
  open: boolean
  lit: boolean
  icon: string
}>()
const emit = defineEmits<{ pick: [EssenceMod], fold: [] }>()

const grid = computed(() => essenceGrid(props.essences, props.all ?? props.essences))
const shortType = (t: string) => t.replace(/^Essence of (the )?/, '')
</script>

<style module>
.box { border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: rgba(0, 0, 0, 0.28); display: flex; flex-direction: column; }
.lit { border-color: #c98bff; box-shadow: 0 0 0 1px rgba(201, 139, 255, 0.25) inset; }
.head { display: flex; align-items: center; gap: var(--w-s2); padding: var(--w-s1) var(--w-s2); cursor: pointer; font-family: var(--w-head); font-size: var(--w-fs-md); color: var(--w-gold, #d9b25a); background: linear-gradient(180deg, rgba(226, 187, 94, 0.1), rgba(226, 187, 94, 0.02)); border-radius: var(--w-r-md) var(--w-r-md) 0 0; }
.count { font-family: var(--w-num-face, inherit); font-size: var(--w-fs-xs); color: var(--w-text-faint, #6a6256); }
.note { font-size: var(--w-fs-xs); padding: 0 var(--w-s2); }
.grid { display: flex; flex-direction: column; gap: 2px; padding: var(--w-s1) var(--w-s2) var(--w-s2); }
.row { display: grid; grid-template-columns: minmax(4.5rem, 1fr) repeat(var(--cols), minmax(26px, 36px)); gap: 3px; align-items: center; }
.rankHead { text-align: center; font-family: var(--w-head); font-size: var(--w-fs-xs); color: var(--w-gold, #d9b25a); cursor: help; }
.sideHead { font-size: var(--w-fs-xs); color: var(--w-text-faint, #6a6256); padding-top: 3px; border-bottom: 1px solid rgba(255, 255, 255, 0.06); }
.name { display: flex; align-items: center; gap: var(--w-s1); min-width: 0; font-size: var(--w-fs-sm); color: var(--w-text, #c8c0b0); }
.cell { height: 32px; display: flex; align-items: center; justify-content: center; border: 1px solid var(--w-chip-line, var(--w-border)); border-radius: var(--w-r-sm); background: var(--w-chip-ground, rgba(0, 0, 0, 0.3)); padding: 0; }
.cell img { width: 26px; height: 26px; object-fit: contain; }
.cell:hover { border-color: var(--w-accent); }
.on { border-color: var(--w-gold-hi, #ffe2a0); box-shadow: 0 0 6px rgba(255, 210, 120, 0.45); }
.dimCell { opacity: 0.38; }
.alloys { grid-column: 2 / -1; display: flex; flex-wrap: wrap; gap: 3px; }
.alloys .cell { width: 36px; }
.none { height: 32px; border: 1px dashed rgba(255, 255, 255, 0.06); border-radius: var(--w-r-sm); }
</style>
