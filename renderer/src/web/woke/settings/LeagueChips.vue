<template>
  <div :class="$style.row" role="radiogroup" aria-label="League" data-league-chips>
    <w-chip v-for="id in options" :key="id" clickable :active="id === modelValue" role="radio" :aria-checked="id === modelValue"
      @click="emit('update:modelValue', id)">
      <i v-if="!listed(id)" class="fas fa-lock" :class="$style.lock" aria-hidden="true" />{{ id }}
    </w-chip>
    <input v-if="typing" ref="fieldEl" v-model="draft" class="w-input" :class="$style.field" aria-label="Private league name"
      placeholder="My League (PL12345)" spellcheck="false" data-league-private-field
      @keydown.enter.prevent="commit" @keydown.esc.stop.prevent="typing = false" @blur="commit">
    <w-chip v-else clickable title="A private league: type its full name, like My League (PL12345)" data-league-private data-setting="Private league" @click="startTyping">
      <i class="fas fa-plus" :class="$style.lock" aria-hidden="true" />Private
    </w-chip>
    <slot />
  </div>
</template>

<script setup lang="ts">
// The league picker, one row of chips, the same in Settings › Game & league and
// the setup window (settings polish pick A). "+ Private" turns into a name
// field in place; a private league then shows as its own chip.
import { computed, nextTick, shallowRef } from 'vue'
import { WChip } from '../ui'

const props = defineProps<{ modelValue: string | null | undefined, leagues: string[] }>()
const emit = defineEmits<{ (e: 'update:modelValue', id: string): void }>()

const listed = (id: string) => props.leagues.includes(id)
const options = computed(() => {
  const cur = props.modelValue
  return cur && !listed(cur) ? [...props.leagues, cur] : props.leagues
})

const typing = shallowRef(false)
const draft = shallowRef('')
const fieldEl = shallowRef<HTMLInputElement | null>(null)
function startTyping () {
  const cur = props.modelValue
  draft.value = cur && !listed(cur) ? cur : ''
  typing.value = true
  nextTick(() => fieldEl.value?.focus())
}
function commit () {
  if (!typing.value) return
  typing.value = false
  const id = draft.value.trim()
  if (id) emit('update:modelValue', id)
}
</script>

<style module>
.row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--w-s1) var(--w-s2); justify-content: flex-end; }
.lock { font-size: var(--w-fs-xs); margin-right: 4px; opacity: 0.8; }
.field { width: 14rem; }
</style>
