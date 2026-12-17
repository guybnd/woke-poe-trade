<template>
  <!-- The whole strip takes a click, not only the 10 px bar: the numbers and the
       space around the bar too, so a right-click for the max never misses into the
       row's menu (Guy, 2026-12-17). -->
  <div :class="[$style.root, $style[state.mode]]" data-roll-slider
    :data-min="shown[0] ?? ''" :data-max="shown[1] ?? ''"
    @mousedown="handleMousedown" @contextmenu.prevent>
    <span :class="[$style.bound, { [$style.inclusive]: state.minInclusive }]">{{ bounds.min }}</span>
    <div :class="$style.track" ref="rootEl">
      <div v-for="(band, i) of bands" :key="i" :class="$style.catBand" data-catalyst-band
        :style="{ left: `${band.left}%`, right: `${band.right}%` }" />
      <div v-if="state.mode !== 'none'"
        :class="[$style.fill, { [$style.catOnly]: catOnly }]"
        :style="{ '--left': `${state.percentLeft}%`, '--right': `${state.percentRight}%` }"
      />
      <div :class="$style.tick" :style="{ left: `${percentRoll}%` }" />
      <!-- Grab handles on both ends (Guy's pick B, 2026-12-17): drag either with the
           left button. An end not set waits, dimmed, at its end of the bar. -->
      <div v-for="end in (['min', 'max'] as const)" :key="end" :data-end="end"
        :class="[$style.handle, { [$style.unset]: typeof shown[end === 'min' ? 0 : 1] !== 'number' }]"
        :style="{ left: `${handles[end] * 100}%` }" />
      <div v-if="popupValue != null && popupValue !== ''"
        :class="$style.popup"
        :style="(editing === 'min') ? { '--left': `${state.percentLeft}%` } : { '--right': `${state.percentRight}%` }"
      >{{ popupValue }}</div>
    </div>
    <span :class="[$style.bound, { [$style.inclusive]: state.maxInclusive }]">{{ bounds.max }}</span>
  </div>
</template>

<script lang="ts">
import { defineComponent, computed, onBeforeUnmount, PropType, shallowRef } from 'vue'
import { SliderEnd, editRange, handleAt, leftClickEnd, sliderEnd, sliderValueAt } from './stat-roll-slider'
import { catalystBands, onlyCatalysed } from './catalyst-zone'

export default defineComponent({
  props: {
    modelValue: {
      type: Array as PropType<Array<number | '' | undefined>>,
      required: true
    },
    roll: { type: Number, required: true },
    dp: { type: Boolean, required: true },
    bounds: {
      type: Object as PropType<{ min: number, max: number }>,
      required: true
    },
    // woke: on a catalysed row, what an item without catalyst quality reaches.
    plain: {
      type: Object as PropType<{ min: number, max: number }>,
      default: undefined
    }
  },
  setup (props, ctx) {
    const rootEl = shallowRef<HTMLDivElement>(null!)

    const dirty = shallowRef<typeof props['modelValue'] | null>(null)
    const editing = shallowRef<SliderEnd>('min')

    const state = computed(() => {
      const min = (dirty.value) ? dirty.value[0] : props.modelValue[0]
      const max = (dirty.value) ? dirty.value[1] : props.modelValue[1]
      const { bounds } = props
      if (typeof min === 'number' && typeof max !== 'number') {
        return {
          mode: 'min',
          percentLeft: (min - bounds.min) / (bounds.max - bounds.min) * 100,
          maxInclusive: true
        }
      } else if (typeof min !== 'number' && typeof max === 'number') {
        return {
          mode: 'max',
          percentRight: (bounds.max - max) / (bounds.max - bounds.min) * 100,
          minInclusive: true
        }
      } else if (typeof min === 'number' && typeof max === 'number') {
        if (min > max) return { mode: 'none' }
        return {
          mode: 'range',
          percentLeft: (min - bounds.min) / (bounds.max - bounds.min) * 100,
          percentRight: (bounds.max - max) / (bounds.max - bounds.min) * 100,
          minInclusive: (min <= bounds.min),
          maxInclusive: (max >= bounds.max)
        }
      } else {
        return { mode: 'none' }
      }
    })

    function handleMousemove (e: MouseEvent) {
      e.preventDefault()
      const { bounds, dp } = props
      const rect = rootEl.value.getBoundingClientRect()
      const k = Math.max(0, Math.min((e.clientX - rect.x) / rect.width, 1))
      const value = sliderValueAt(k, bounds, editing.value, dp)
      dirty.value = editRange(props.modelValue, editing.value, value)
    }
    // A right-drag that ends off the bar would open the panel's (or the
    // browser's) menu where it lands; on Windows that menu comes after mouseup.
    function swallowMenu (e: MouseEvent) {
      e.preventDefault()
      e.stopPropagation()
    }
    let dragging = false
    function removeMousemove () {
      dragging = false
      document.documentElement.classList.remove('w-drag-ew')
      setTimeout(() => document.removeEventListener('contextmenu', swallowMenu, true), 0)
      document.removeEventListener('mousemove', handleMousemove)
      document.removeEventListener('mouseup', removeMousemove)
      window.removeEventListener('blur', removeMousemove)
      ctx.emit('update:modelValue', dirty.value)
      dirty.value = null
    }

    // A row gone mid-drag (a new price check) leaves no listener, class or edit behind.
    onBeforeUnmount(() => {
      if (!dragging) return
      dragging = false
      document.documentElement.classList.remove('w-drag-ew')
      setTimeout(() => document.removeEventListener('contextmenu', swallowMenu, true), 0)
      document.removeEventListener('mousemove', handleMousemove)
      document.removeEventListener('mouseup', removeMousemove)
      window.removeEventListener('blur', removeMousemove)
    })
    const shown = computed(() => dirty.value ?? props.modelValue)
    return {
      rootEl,
      shown,
      handles: computed(() => handleAt(shown.value, props.bounds)),
      bands: computed(() => catalystBands(props.bounds, props.plain)),
      catOnly: computed(() => {
        const [min, max] = dirty.value ?? props.modelValue
        return onlyCatalysed(min, max, props.plain, props.bounds) != null
      }),
      percentRoll: computed(() => {
        const { bounds } = props
        // Corrupted and catalysed rolls can sit outside the range.
        return Math.min(Math.max((props.roll - bounds.min) / (bounds.max - bounds.min) * 100, 0), 100)
      }),
      editing,
      popupValue: computed(() => editing.value === 'min' ? dirty.value?.[0] : dirty.value?.[1]),
      handleMousedown (e: MouseEvent) {
        let end = sliderEnd(e.button)
        // A second button during a drag would switch ends and drop the first edit.
        if (!end || dragging) return
        if (end === 'min') {
          // The left button: a grabbed handle's end, else the nearer handle's.
          const grabbed = (e.target as HTMLElement).closest<HTMLElement>('[data-end]')?.dataset.end
          const rect = rootEl.value.getBoundingClientRect()
          const k = Math.max(0, Math.min((e.clientX - rect.x) / rect.width, 1))
          const h = handleAt(props.modelValue, props.bounds)
          // Two handles on one spot: the side of the stack you grab picks the end.
          if ((grabbed === 'min' || grabbed === 'max') && h.min !== h.max) end = grabbed
          else end = leftClickEnd(k, props.modelValue, props.bounds)
        }
        dragging = true
        if (end === 'max') document.addEventListener('contextmenu', swallowMenu, true)
        editing.value = end
        // The game's ↔ arrow for the whole drag, wherever the mouse goes (Guy, 2026-12-17).
        document.documentElement.classList.add('w-drag-ew')
        handleMousemove(e)
        document.addEventListener('mousemove', handleMousemove)
        document.addEventListener('mouseup', removeMousemove)
        window.addEventListener('blur', removeMousemove)
      },
      state
    }
  }
})
</script>

<style lang="postcss" module>
.root {
  display: flex;
  align-items: center;
  gap: 6px;
  /* A taller target than it looks, given back by the margin so nothing moves:
     2 px above (the mod's text sits just over it), 6 px below. */
  padding: 2px 0 6px;
  margin-top: -2px;
  margin-bottom: -6px;
  cursor: pointer;
  min-width: 6rem;
  font-family: var(--w-body);
  font-size: var(--w-fs-xs);
  line-height: calc(14px * var(--w-text-scale, 1));
  font-variant-numeric: tabular-nums;
}
.track {
  position: relative;
  flex: 1 1 0;
  min-width: 0;
  height: 10px;
  border-radius: 2px;
  background: var(--w-panel-3);
  border: 1px solid var(--w-line);
  cursor: pointer;
}
/* Your roll. */
.tick {
  position: absolute;
  top: -3px;
  bottom: -3px;
  width: 2px;
  margin-left: -1px;
  border-radius: 1px;
  background: var(--w-fg);
  pointer-events: none;
  z-index: 1;
}
/* The ends' grab handles: a small bronze tab over the bar's edge. */
.handle {
  position: absolute;
  top: -4px;
  bottom: -4px;
  width: 7px;
  margin-left: -4px;
  border-radius: 2px;
  background: var(--w-panel-3);
  border: 1px solid var(--w-gold, var(--w-accent));
  z-index: 2;
  cursor: ew-resize;
}
.handle:hover { border-color: var(--w-gold-hi, var(--w-accent)); background: var(--w-accent-soft); }
.handle.unset { opacity: 0.45; }
/* While an end drags, the ↔ arrow everywhere, not the hand over whatever it crosses. */
:global(html.w-drag-ew), :global(html.w-drag-ew *) { cursor: ew-resize !important; }
/* What gets searched. */
.fill {
  position: absolute;
  top: 0;
  bottom: 0;
  min-width: 2px;
  background: color-mix(in srgb, var(--w-accent) 32%, transparent);
  pointer-events: none;

  .min & {
    left: clamp(0%, var(--left), 100%);
    right: 0;
    border-left: 2px solid var(--w-accent);
  }

  .max & {
    left: 0;
    right: clamp(0%, var(--right), 100%);
    border-right: 2px solid var(--w-accent);
  }

  .range & {
    left: clamp(0%, var(--left), 100%);
    right: clamp(0%, var(--right), 100%);
    border-left: 2px solid var(--w-accent);
    border-right: 2px solid var(--w-accent);
  }
}
/* woke: only catalysed items reach this part, striped in quality blue. */
.catBand {
  position: absolute;
  top: 0;
  bottom: 0;
  pointer-events: none;
  background: repeating-linear-gradient(135deg,
    color-mix(in srgb, var(--w-r-magic) 30%, transparent) 0 3px,
    color-mix(in srgb, var(--w-r-magic) 10%, transparent) 3px 6px);
}
.fill.catOnly {
  background: color-mix(in srgb, var(--w-r-magic) 34%, transparent);
  border-color: var(--w-r-magic);
}
.bound {
  flex: none;
  min-width: 18px;
  font-weight: 600;
  color: var(--w-dim);
  user-select: none;

  &:last-child { text-align: right; }
  &.inclusive { color: var(--w-fg); }
}
.popup {
  position: absolute;
  bottom: calc(100% + 4px);
  padding: 0 4px;
  border-radius: var(--w-r-sm);
  background: var(--w-accent);
  color: var(--w-accent-fg);
  font-weight: 600;
  min-width: 1.8rem;
  text-align: center;
  z-index: 2;

  left: calc(var(--left) - 0.8rem);
  right: calc(var(--right) - 0.8rem);
}
</style>
