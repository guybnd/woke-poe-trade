<template>
  <button ref="btn" type="button" class="w-btn-soft" :class="$style.btn" :aria-expanded="open" :data-qa="`${qa}-saved`"
    :title="names.length ? 'Your saved setups for this build' : 'Save this setup with the build'" @click="toggle">
    <i class="far fa-bookmark" aria-hidden="true" /> Saved
    <span v-if="names.length" :class="$style.badge" :data-qa="`${qa}-saved-count`">{{ names.length }}</span>
  </button>
  <Teleport to="body">
    <template v-if="open">
      <div :class="$style.backdrop" @mousedown="close" />
      <div ref="box" :class="[$style.box, 'w-surface', 'w-corners', 'w-enter']" :style="pos" role="menu" :data-qa="`${qa}-saved-menu`"
        @keydown.esc.stop.prevent="close">
        <div v-for="n in names" :key="n" :class="[$style.item, { [$style.on]: n === current }]" role="menuitem" tabindex="0"
          :data-qa="`${qa}-saved-item`" @click="pick(n)" @keydown.enter.prevent="pick(n)">
          <i class="far fa-bookmark" :class="$style.ico" aria-hidden="true" />
          <span :class="$style.name">{{ n }}</span>
          <button type="button" :class="$style.bin" :title="`Remove ${n}`" :aria-label="`Remove ${n}`" :data-qa="`${qa}-saved-remove`" @click.stop="emit('remove', n)">
            <i class="fas fa-trash" aria-hidden="true" />
          </button>
        </div>
        <div v-if="names.length" :class="$style.rule" />
        <form :class="$style.saveRow" @submit.prevent="save">
          <input ref="nameInput" v-model="name" class="w-field" :class="$style.input" maxlength="80" spellcheck="false"
            :placeholder="canSave ? 'Name' : 'Tick something to save it'" :disabled="!canSave" aria-label="Name to save it as" :data-qa="`${qa}-save-name`" @keydown.stop.esc="close" @keydown.stop>
          <WButton size="sm" variant="ghost" icon="fas fa-check" :disabled="!canSave || !name.trim()" :data-qa="`${qa}-save`" @click="save">Save</WButton>
        </form>
      </div>
    </template>
  </Teleport>
</template>

<script setup lang="ts">
// One Saved button for a jewel tool's named setups (Guy's pick, jewel polish
// 7): the round gold count badge, and a menu that lists them (click loads,
// bin removes) and ends with a name box to save the current one.
import { inject, nextTick, onUnmounted, shallowRef, watch } from 'vue'
import type { WidgetManager } from '@/web/overlay/interfaces'
import { WButton } from '../ui'

const props = defineProps<{ qa: string, names: readonly string[], current?: string, canSave: boolean, suggestName: () => string }>()
const emit = defineEmits<{ (e: 'load' | 'remove' | 'save', name: string): void }>()

const open = shallowRef(false)
const name = shallowRef('')
const btn = shallowRef<HTMLElement | null>(null)
const box = shallowRef<HTMLElement | null>(null)
const nameInput = shallowRef<HTMLInputElement | null>(null)
const pos = shallowRef<Record<string, string>>({ visibility: 'hidden' })

async function toggle () {
  if (open.value) { close(); return }
  name.value = props.canSave ? (props.current || props.suggestName()) : ''
  open.value = true
  await nextTick()
  place()
  await nextTick()
  if (props.canSave) { nameInput.value?.focus(); nameInput.value?.select() }
}
// Under the button, right edges lined up, kept on screen (zoomed units).
function place () {
  const b = btn.value?.getBoundingClientRect()
  const el = box.value
  if (!b || !el) return
  const scale = parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--w-ui-scale')) || 1
  const r = el.getBoundingClientRect()
  const left = Math.max(4, Math.min(b.right - r.width, window.innerWidth - r.width - 4))
  const below = b.bottom + 4
  const top = below + r.height > window.innerHeight - 4 ? Math.max(4, b.top - r.height - 4) : below
  pos.value = { left: `${left / scale}px`, top: `${top / scale}px` }
}
function close () { open.value = false; pos.value = { visibility: 'hidden' } }
function pick (n: string) { emit('load', n); close() }
function save () {
  const n = name.value.trim()
  if (!n || !props.canSave) return
  emit('save', n)
  close()
}
// A removed entry shrinks the menu: keep it under the button.
watch(() => props.names.length, async () => { if (open.value) { await nextTick(); place() } })

// Never leave the box over the game.
const wm = inject<WidgetManager | undefined>('wm', undefined)
watch(() => wm?.active.value, (active) => { if (!active) close() })
const onBlur = () => { close() }
window.addEventListener('blur', onBlur)
onUnmounted(() => { window.removeEventListener('blur', onBlur) })
</script>

<style module>
.btn { position: relative; display: inline-flex; align-items: center; gap: 5px; padding: 0 8px; height: var(--w-ctl-h); border-radius: 2px; color: var(--w-fg); white-space: nowrap; }
/* The shell's one count badge (shell polish pick 6): round, gold, dark ring, lit rim. */
.badge {
  min-width: calc(16px * var(--w-text-scale, 1)); height: calc(16px * var(--w-text-scale, 1)); padding: 0 4px; border-radius: 8px;
  font: 700 var(--w-fs-xs)/calc(14px * var(--w-text-scale, 1)) var(--w-num); text-align: center;
  color: var(--w-accent-fg); background: var(--w-gold, var(--w-accent)); border: 1px solid #000;
  box-shadow: 0 0 0 1px var(--w-frame-hi, var(--w-accent));
}
.backdrop { position: fixed; inset: 0; z-index: 1000; }
.box {
  position: fixed; z-index: 1001; width: 19rem; padding: var(--w-s1);
  background: var(--w-panel); backdrop-filter: var(--w-blur);
  border: 1px solid var(--w-line-strong); border-radius: var(--w-r-md); box-shadow: var(--w-shadow);
  font-family: var(--w-body); font-size: var(--w-fs-sm); color: var(--w-fg); zoom: var(--w-ui-scale, 1);
  display: grid; gap: 1px;
}
.item { display: flex; align-items: center; gap: 6px; padding: 3px 6px; cursor: pointer; border-radius: 2px; }
.item:hover, .item:focus-visible { background: var(--w-well); outline: none; }
.on { color: var(--w-gold-hi); }
.ico { color: var(--w-dim); }
.name { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.bin { background: none; border: 0; padding: 0 2px; color: var(--w-dim); cursor: pointer; }
.bin:hover { color: var(--w-down); }
.rule { border-top: 1px solid var(--w-line); margin: 3px 0; }
.saveRow { display: flex; align-items: center; gap: 6px; padding: 2px; }
.input { flex: 1; min-width: 0; height: calc(24px * var(--w-text-scale, 1)); padding: 0 6px; }
</style>
