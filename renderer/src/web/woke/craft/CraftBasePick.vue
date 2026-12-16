<template>
  <!-- One type's bases: subtype chips (Armour, Evasion ...), a search, the list with art. -->
  <div :class="$style.pick" data-craft-base-pick>
    <div v-if="subtypes.length" :class="$style.chips">
      <button class="w-chip" :class="{ on: !sub }" data-craft-subtype="" @click="sub = ''">All</button>
      <button v-for="s in subtypes" :key="s" class="w-chip" :class="{ on: sub === s }" :data-craft-subtype="s" @click="sub = sub === s ? '' : s">{{ s }}</button>
    </div>
    <input ref="box" v-model="query" class="w-input" placeholder="Search bases…" data-craft-base-search>
    <div :class="$style.list">
      <button
        v-for="b in shown" :key="b.name"
        v-item-tip="{ name: b.name, delay: 400 }"
        :class="[$style.base, { [$style.on]: b.name === modelValue }]"
        :data-craft-base="b.name"
        @click="emit('pick', b)">
        <WIcon :item="b.name" size="sm" fallback="fas fa-cube" title="" />
        <span class="w-trunc">{{ b.name }}</span>
        <span v-if="b.subtype && subtypes.length" class="w-faint" :class="$style.sub">{{ b.subtype }}</span>
      </button>
      <div v-if="!shown.length" class="w-dim" :class="$style.none">No base matches.</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { WIcon, vItemTip } from '../ui'
import type { CraftBase } from './setup'

const props = defineProps<{ bases: CraftBase[], modelValue?: string | null, focus?: boolean }>()
const emit = defineEmits<{ pick: [CraftBase] }>()

const query = ref('')
const sub = ref('')
const box = ref<HTMLInputElement | null>(null)
const subtypes = computed(() => {
  const all = [...new Set(props.bases.map(b => b.subtype))]
  return all.length > 1 ? all.sort((a, b) => a.split(' / ').length - b.split(' / ').length || a.localeCompare(b)) : []
})
// A new type: its own chips, the search kept.
watch(() => props.bases, () => { sub.value = '' })
const shown = computed(() => {
  const words = query.value.toLowerCase().split(/\s+/).filter(Boolean)
  return props.bases.filter(b => (!sub.value || b.subtype === sub.value) && words.every(w => b.name.toLowerCase().includes(w)))
})
onMounted(() => { if (props.focus) box.value?.focus() })
</script>

<style module>
.pick { display: flex; flex-direction: column; gap: var(--w-s1); min-width: 0; }
.chips { display: flex; flex-wrap: wrap; gap: 3px; }
.list { display: flex; flex-direction: column; max-height: 18rem; overflow-y: auto; border: 1px solid var(--w-border); border-radius: var(--w-r-sm); }
.base { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; gap: var(--w-s2); align-items: center; text-align: left; padding: 2px var(--w-s2); font-size: var(--w-fs-md); }
.base:hover { background: var(--w-row-fade, rgba(255, 255, 255, 0.05)); }
.base.on { background: var(--w-chip-on, rgba(217, 178, 90, 0.15)); color: var(--w-gold, #d9b25a); }
.sub { font-size: var(--w-fs-xs); }
.none { padding: var(--w-s2); font-size: var(--w-fs-sm); }
</style>
