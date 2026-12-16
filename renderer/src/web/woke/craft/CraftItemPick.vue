<template>
  <!-- Type, then Base (Guy, 16 Dec, pick C): two dropdowns, the same on an item
       and when starting from scratch. Picking a type opens its bases. -->
  <span :class="$style.pick" @click.stop>
    <span :class="$style.pop">
      <button class="w-btn" :class="$style.btn" title="Type of item" data-craft-type data-no-item-tip="a type of item, not one item" @click="menu = menu === 'types' ? null : 'types'">
        <WIcon v-if="typeInfo" :item="typeInfo.icon" size="sm" fallback="fas fa-cube" title="" />
        <span class="w-trunc">{{ typeInfo?.label ?? 'Type' }}</span><i class="fas fa-caret-down" />
      </button>
      <div v-if="menu === 'types'" :class="[$style.menu, $style.types]" data-craft-type-menu>
        <CraftTypePick :groups="groups" :model-value="type" @pick="pickType" />
      </div>
    </span>
    <span :class="$style.pop">
      <button class="w-btn" :class="[$style.btn, $style.baseBtn]" :title="base ? `Base: ${base}` : 'Pick a base'" data-craft-base-open @click="menu = menu === 'bases' ? null : 'bases'">
        <WIcon v-if="base" :item="base" size="sm" fallback="fas fa-cube" title="" />
        <span class="w-trunc" :class="{ 'w-dim': !base }" data-no-item-tip="the base on its button: the list and the card show it with its tooltip">{{ base ?? 'Pick a base' }}</span><i class="fas fa-caret-down" />
      </button>
      <div v-if="menu === 'bases'" :class="[$style.menu, $style.bases]" data-craft-base-menu>
        <CraftBasePick :bases="typeBases" :model-value="base" focus @pick="b => { menu = null; chosen = null; emit('pick', b) }" />
      </div>
    </span>
  </span>
</template>

<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { WIcon } from '../ui'
import CraftBasePick from './CraftBasePick.vue'
import CraftTypePick from './CraftTypePick.vue'
import { craftTypes, type CraftBase } from './setup'
import type { CraftGame } from './pool'

const props = defineProps<{ game: CraftGame, bases: CraftBase[], base: string | null, startType?: string | null }>()
const emit = defineEmits<{ pick: [CraftBase] }>()

const menu = ref<'types' | 'bases' | null>(null)
const groups = computed(() => craftTypes(props.game, props.bases))
// The type picked here, else the current base's, else the one asked for.
const chosen = ref<string | null>(null)
const type = computed(() => chosen.value ?? props.bases.find(b => b.name === props.base)?.category ?? props.startType ?? groups.value[0]?.types[0]?.category ?? '')
const typeInfo = computed(() => groups.value.flatMap(g => g.types).find(t => t.category === type.value))
const typeBases = computed(() => props.bases.filter(b => b.category === type.value))
function pickType (t: string) {
  chosen.value = t
  menu.value = 'bases'
}
// Closed without a base, or another item: the Type button goes back to the base's.
const close = () => { menu.value = null; chosen.value = null }
watch(() => props.base, () => { chosen.value = null })
onMounted(() => window.addEventListener('click', close))
onBeforeUnmount(() => window.removeEventListener('click', close))
</script>

<style module>
.pick { display: inline-flex; gap: var(--w-s1); min-width: 0; }
.pop { min-width: 0; }
.btn { display: inline-flex; align-items: center; gap: var(--w-s1); max-width: 12rem; }
.baseBtn { max-width: 17rem; min-width: 11rem; justify-content: space-between; }
/* Anchored to the row it sits in (that row is position: relative), as wide as it: never past the window's edge. */
.menu { position: absolute; z-index: 20; top: calc(100% + 4px); left: 0; right: 0; box-sizing: border-box; overflow: hidden; padding: var(--w-s2); border: 1px solid var(--w-frame, var(--w-border)); border-radius: var(--w-r-md); background: var(--w-surface, #15120d); box-shadow: 0 8px 24px rgba(0, 0, 0, 0.6); }
</style>
