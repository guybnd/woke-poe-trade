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
          @click="isRunning ? stop() : start()" @contextmenu.prevent="reset"><i :class="buttons.toggle.icon" /></button>
        <button type="button" :class="$style.btn" :title="buttons.reset.title" :aria-label="buttons.reset.title"
          :data-tip-keys="buttons.reset.keys" :data-tip-acts="buttons.reset.acts"
          @click="reset"><i :class="buttons.reset.icon" /></button>
      </span>
    </div>
  </widget>
</template>

<script lang="ts">
import { defineComponent, PropType, inject, ref, onUnmounted, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import Widget from '../overlay/Widget.vue'
import { MainProcess } from '@/web/background/IPC'
import { Duration } from 'luxon'
import { WidgetManager, StopwatchWidget, WidgetSpec } from '../overlay/interfaces'
import { stopwatchButtons } from './stopwatch-tips'

export default defineComponent({
  widget: {
    type: 'timer',
    instances: 'multi',
    trNameKey: 'stopwatch.name'
  } satisfies WidgetSpec,
  components: { Widget },
  props: {
    config: {
      type: Object as PropType<StopwatchWidget>,
      required: true
    }
  },
  setup (props) {
    const wm = inject<WidgetManager>('wm')!

    if (props.config.wmFlags[0] === 'uninitialized') {
      props.config.anchor = {
        pos: 'cc',
        x: (Math.random() * (60 - 40) + 40),
        y: (Math.random() * (60 - 40) + 40)
      }
      props.config.toggleKey = null
      props.config.resetKey = null
      wm.show(props.config.wmId)
    }
    props.config.wmFlags = ['invisible-on-blur']

    const hotkeyController = MainProcess.onEvent('MAIN->CLIENT::widget-action', (e) => {
      if (e.target === `stopwatch-start-stop:${props.config.wmId}`) {
        if (isRunning.value) {
          stop()
        } else {
          start()
        }
      } else if (e.target === `stopwatch-reset:${props.config.wmId}`) {
        reset()
      }
    })
    onUnmounted(() => {
      hotkeyController.abort()
    })

    const isRunning = ref(false)
    const millis = ref(0)
    const prevTick = ref(0)

    const timerId = setInterval(updateTime, 1000)
    onUnmounted(() => {
      clearInterval(timerId)
    })

    const formatted = computed(() => {
      const dur = Duration.fromMillis(millis.value).shiftTo('hours', 'minutes', 'seconds')

      return {
        h: String(dur.hours).padStart(2, '0'),
        m: String(dur.minutes).padStart(2, '0'),
        s: String(Math.floor(dur.seconds)).padStart(2, '0')
      }
    })

    // The buttons' themed tips carry the player's own hotkeys.
    const buttons = computed(() => stopwatchButtons(isRunning.value, props.config.toggleKey, props.config.resetKey))

    function start () {
      isRunning.value = true
      prevTick.value = Date.now()
      wm.setFlag(props.config.wmId, 'invisible-on-blur', false)
    }
    function stop () {
      updateTime()
      isRunning.value = false
      if (millis.value < 1000) {
        wm.setFlag(props.config.wmId, 'invisible-on-blur', true)
      }
    }
    function reset () {
      prevTick.value = Date.now()
      millis.value = (isRunning.value) ? 1000 : 0
      if (!isRunning.value) {
        wm.setFlag(props.config.wmId, 'invisible-on-blur', true)
      }
    }
    function updateTime () {
      if (isRunning.value) {
        const now = Date.now()
        millis.value += now - prevTick.value
        prevTick.value = now
      }
    }

    const { t } = useI18n()

    return {
      t,
      formatted,
      buttons,
      isRunning,
      start,
      stop,
      reset
    }
  }
})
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
