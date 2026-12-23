<template>
  <widget :config="config" move-handles="center" v-slot="{ isMoving }" :inline-edit="false" :hideable="false">
    <!-- A small bronze slab: the digits, then a slot for the two buttons that
         is always there (faint until hovered), so the time is never covered
         and nothing moves on hover. Paused dims the digits and lights an amber
         pause mark inside the frame. -->
    <div :class="[$style.slab, !isRunning && $style.paused]" data-stopwatch>
      <span :class="[$style.pause, isRunning && $style.hidden]" role="img" :aria-label="t('stopwatch.paused')" :aria-hidden="isRunning"><i /><i /></span>
      <span :class="$style.digits" class="w-num">{{ formatted.h }}:{{ formatted.m }}:<span :class="$style.sec">{{ formatted.s }}</span></span>
      <span :class="[$style.slot, isMoving && $style.hidden]">
        <button type="button" :class="$style.btn" :title="buttons.toggle.title" :aria-label="buttons.toggle.title"
          :data-tip-keys="buttons.toggle.keys" :data-tip-acts="buttons.toggle.acts"
          @click="isRunning ? stop() : start()"><i :class="buttons.toggle.icon" /></button>
        <button type="button" :class="$style.btn" :title="buttons.reset.title" :aria-label="buttons.reset.title"
          :data-tip-keys="buttons.reset.keys" :data-tip-acts="buttons.reset.acts"
          @click="reset"><i :class="buttons.reset.icon" /></button>
      </span>
    </div>
  </widget>
</template>

<script lang="ts">
import type { StopwatchWidget, WidgetSpec } from '../overlay/interfaces'

export default {
  widget: {
    type: 'timer',
    instances: 'multi',
    trNameKey: 'stopwatch.name'
  } satisfies WidgetSpec
}
</script>

<script setup lang="ts">
import { computed, inject, onUnmounted, shallowRef } from 'vue'
import { useI18n } from 'vue-i18n'
import Widget from '../overlay/Widget.vue'
import { Host } from '@/web/background/IPC'
import type { WidgetManager } from '../overlay/interfaces'
import { stopwatchButtons } from './stopwatch-tips'

const props = defineProps<{ config: StopwatchWidget }>()
const wm = inject<WidgetManager>('wm')!
const { t } = useI18n()

// A new one lands near the middle, not exactly on the last one.
if (props.config.wmFlags[0] === 'uninitialized') {
  const nearMiddle = () => 40 + Math.random() * 20
  Object.assign(props.config, { anchor: { pos: 'cc', x: nearMiddle(), y: nearMiddle() }, toggleKey: null, resetKey: null })
  wm.show(props.config.wmId)
}

// Over the game it shows only while it has a time to show.
const HIDDEN_IN_GAME = 'invisible-on-blur'
props.config.wmFlags = [HIDDEN_IN_GAME]
const hideInGame = (hidden: boolean) => { wm.setFlag(props.config.wmId, HIDDEN_IN_GAME, hidden) }

const SECOND = 1000
const elapsed = shallowRef(0)
const isRunning = shallowRef(false)
let countedTo = 0

function count () {
  if (!isRunning.value) return
  const now = Date.now()
  elapsed.value += now - countedTo
  countedTo = now
}
function start () {
  countedTo = Date.now()
  isRunning.value = true
  hideInGame(false)
}
function stop () {
  count()
  isRunning.value = false
  if (elapsed.value < SECOND) hideInGame(true)
}
function reset () {
  countedTo = Date.now()
  // Running on, it reads 1 at once, so the press is seen.
  elapsed.value = isRunning.value ? SECOND : 0
  if (!isRunning.value) hideInGame(true)
}

const ticking = setInterval(count, SECOND)
const hotkeys = Host.onEvent('MAIN->CLIENT::widget-action', ({ target }) => {
  const { wmId } = props.config
  if (target === `stopwatch-reset:${wmId}`) reset()
  else if (target === `stopwatch-start-stop:${wmId}`) (isRunning.value ? stop : start)()
})
onUnmounted(() => {
  clearInterval(ticking)
  hotkeys.abort()
})

const formatted = computed(() => {
  // A clock set back can count below nothing.
  const s = Math.floor(Math.max(0, elapsed.value) / SECOND)
  const two = (n: number) => String(n).padStart(2, '0')
  return { h: two(Math.floor(s / 3600)), m: two(Math.floor(s / 60) % 60), s: two(s % 60) }
})
// The buttons' tips carry the player's own hotkeys.
const buttons = computed(() => stopwatchButtons(isRunning.value, props.config.toggleKey, props.config.resetKey))
</script>

<style lang="postcss" module>
.slab {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 4px 6px 4px 10px;
  background: var(--w-panel-solid-base, var(--w-panel));
  border: 1px solid var(--w-frame, var(--w-line-strong));
  border-radius: var(--w-r-sm);
  box-shadow: var(--w-frame-shadow, var(--w-shadow));
  color: var(--w-fg);
  white-space: nowrap;
}

.digits {
  font-size: calc(1.75rem * var(--w-text-user, 1));
  font-weight: 500;
  line-height: 1;
  letter-spacing: 0.02em;
}
.sec { color: var(--w-dim); }
.paused .digits, .paused .sec { color: var(--w-faint); }

/* Two amber bars; their room is kept while running so pausing moves nothing. */
.pause { display: inline-flex; gap: 2px; }
.pause i { width: 3px; height: 12px; background: var(--w-warn); box-shadow: 0 0 4px color-mix(in srgb, var(--w-warn) 60%, transparent); }

.slot { display: inline-flex; gap: 4px; }
.btn {
  width: 24px;
  height: 24px;
  display: inline-grid;
  place-items: center;
  font-size: var(--w-fs-xs);
  border: 1px solid var(--w-line-strong);
  border-radius: var(--w-r-sm);
  background: var(--w-panel-3);
  color: var(--w-gold, var(--w-accent));
  opacity: 0.22;
  cursor: pointer;
}
.slab:hover .btn, .slab:focus-within .btn { opacity: 1; }
.btn:hover, .btn:focus-visible {
  outline: none;
  border-color: var(--w-frame-hi, var(--w-accent));
  color: var(--w-fg);
  box-shadow: 0 0 6px color-mix(in srgb, var(--w-frame-hi, var(--w-accent)) 35%, transparent);
}

.hidden { visibility: hidden; }
</style>
