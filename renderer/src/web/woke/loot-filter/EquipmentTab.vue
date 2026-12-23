<template>
  <!-- The Equipment tab (Guy's pick R, 2026-11-27): a rail like Loot's.
       Rare gear is Rare weights' score; flasks score on the same line. -->
  <div :class="$style.wrap" data-equip-tab>
    <nav :class="$style.rail" aria-label="Equipment classes">
      <button v-for="k in CLASSES" :key="k.id" type="button" :class="$style.cls" :aria-pressed="k.id === sel" :data-equip-class="k.id" :data-goto-spot="k.id === 'tinctures' ? 'equip-tinctures' : undefined" @click="sel = k.id">
        <WIcon :item="k.art" size="sm" :fallback="k.fa" :title="k.name" />
        <span :class="$style.name">{{ k.name }}</span>
        <span :class="$style.state">{{ k.id === 'ranks' ? movedText : config.presets.weights.on ? 'On' : 'Off' }}</span>
      </button>
    </nav>
    <WeightsTab v-if="sel === 'rares'" :store="store" :config="config" :class="$style.main" @open-ranks="sel = 'ranks'" />
    <div v-else-if="sel === 'ranks'" :class="[$style.main, $style.ranks]" class="w-scroll" data-w-switches data-equip-ranks>
      <BaseRanks :store="store" :config="config" />
    </div>
    <FlasksTab v-else :key="sel" :store="store" :config="config" :set="sel" :class="$style.main" />
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import WeightsTab from './WeightsTab.vue'
import { movedBases } from './weight-rank'
import { isPoe2Loot } from './loot-game'
import { WIcon } from '../ui'
import BaseRanks from './BaseRanks.vue'
import FlasksTab from './FlasksTab.vue'
import type { LootFilterStore } from './store'
import type { LootFilterWidget } from './widget'

const props = defineProps<{ store: LootFilterStore, config: LootFilterWidget, focus?: string | null }>()
// Base ranks (Guy's pick, 2026-11-28): one place to rank a base, here while
// Equipment shows; the Base ranks top tab otherwise.
type ClassId = 'rares' | 'ranks' | 'flasks' | 'tinctures' | 'charms' | 'lifemana'
interface EquipClass { id: ClassId, name: string, rgb: string, art: string, fa: string }
const CLASSES: EquipClass[] = isPoe2Loot()
  // PoE 2: charms are its utility flasks; life and mana flasks score in maps.
  ? [
      { id: 'rares', name: 'Rare gear', rgb: '#ffff77', art: 'Vaal Cuirass', fa: 'fas fa-shirt' },
      { id: 'ranks', name: 'Base ranks', rgb: '#c8b48c', art: "Armourer's Scrap", fa: 'fas fa-ranking-star' },
      { id: 'charms', name: 'Charms', rgb: '#96dc8c', art: 'Silver Charm', fa: 'fas fa-vial' },
      { id: 'lifemana', name: 'Life and mana flasks', rgb: '#8888ff', art: 'Ultimate Life Flask', fa: 'fas fa-flask' }
    ]
  : [
      // Game art per class (Guy 2026-12-01).
      { id: 'rares', name: 'Rare gear', rgb: '#ffff77', art: 'Vaal Regalia', fa: 'fas fa-shirt' },
      { id: 'ranks', name: 'Base ranks', rgb: '#c8b48c', art: "Armourer's Scrap", fa: 'fas fa-ranking-star' },
      { id: 'flasks', name: 'Flasks', rgb: '#8888ff', art: 'Quicksilver Flask', fa: 'fas fa-flask' },
      { id: 'tinctures', name: 'Tinctures', rgb: '#96dc8c', art: 'Prismatic Tincture', fa: 'fas fa-vial' }
    ]
// A flask rule (Alt+F on a flask) opens on Flasks; "ranks" on Base ranks; a
// special gear row (now Rare gear's special cases, Guy's S5) on Rare gear.
const pick = (f: string | null | undefined): ClassId => f === 'ranks' ? 'ranks' : f?.startsWith('flasktinc') ? 'tinctures'
  : f?.startsWith('flaskcharm') ? 'charms' : f?.startsWith('flasklm') ? 'lifemana' : f?.startsWith('flask') ? 'flasks' : 'rares'
const sel = ref<ClassId>(pick(props.focus))
watch(() => props.focus, f => { if (f) sel.value = pick(f) })
const movedText = computed(() => { const n = movedBases(props.config).length; return n ? `${n} moved` : '' })
</script>

<style module>
.wrap { display: flex; flex: 1 1 auto; min-height: 0; }
.rail { flex: 0 0 11rem; display: flex; flex-direction: column; gap: 2px; padding: 6px; border-right: 1px solid var(--w-line); }
.cls { display: flex; align-items: center; gap: 7px; padding: 4px 7px; border: 1px solid transparent; border-radius: var(--w-r-sm); background: none; color: var(--w-text); font-size: var(--w-fs-sm); text-align: left; cursor: pointer; }
.cls:hover { background: var(--w-panel-2); }
.cls[aria-pressed='true'] { border-color: var(--w-accent); background: var(--w-panel-2); }
.cls:focus-visible { outline: 2px solid var(--w-accent); outline-offset: 1px; }
.name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.state { font-size: var(--w-fs-xs); color: var(--w-dim); }
.main { flex: 1 1 auto; min-width: 0; }
.ranks { max-height: min(40rem, calc(76vh / var(--w-ui-scale, 1))); min-height: 0; padding: 8px var(--w-pad) 12px; display: flex; flex-direction: column; gap: 8px; }
:global([data-w-sized]) .ranks { max-height: none; }
</style>
