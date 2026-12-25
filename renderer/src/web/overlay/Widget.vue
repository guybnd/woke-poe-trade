<template>
  <div @mousedown="handleMouseDown" @contextmenu="handleContextMenu">
    <div ref="widgetEl" :class="[$style.widget, { [$style.draggable]: moveHandles !== 'none' }]" :style="widgetPosition" :data-w-lifted="isMoving ? '' : undefined"
      @animationend="handleAnimationEnd">
      <slot :isEditing="isEditing" :isMoving="isMoving" />
      <div v-if="isMoving">
        <div v-for="pos of otherPoints" :key="pos" :class="$style.mover" :style="handleOnWidget(pos)" @mousedown="startMove(pos, $event)"></div>
      </div>
    </div>
    <div v-if="isMoving" :class="[$style.mover, $style.active]" :style="moverPosition" @mousedown="startMove(config.anchor.pos, $event)"></div>
  </div>
</template>

<script lang="ts">
import { defineComponent, PropType, computed, inject, nextTick, onBeforeUnmount, onMounted, provide, ref, shallowRef, watch } from 'vue'
import type { Widget, Anchor, WidgetManager } from './interfaces'
import { allowedPoints, anchoredStyle, handleOnScreen, handleOnWidget } from './anchor'
import { useI18n } from '@/web/i18n'
import { clampDrag, releaseWebviewsForDrag, swallowNextClick } from '@/web/woke/ui/drag'
import { openMenu, toast } from '@/web/woke/ui/layer'
import type { MenuEntry } from '@/web/woke/ui/layer'
import { fitOffset } from '@/web/woke/ui/panel-fit'
import { minimizeAnchor, onRestoreRequest, restoreAnchor } from '@/web/woke/ui/window-anchor'
import type { MinimizedState } from '@/web/woke/ui/window-anchor'
import { whenIdle } from '@/web/woke/shared/when-idle'

// After the price check's own warm-up, which goes first.
const BUILD_IDLE_MS = 8_000
const DRAG_START_PX = 4
const MIN_ROOM_W_PX = 240
const MIN_ROOM_H_PX = 240

const capitalize = (s: string) => s.charAt(0).toUpperCase() + s.slice(1)

export default defineComponent({
  props: {
    config: {
      type: Object as PropType<Widget & { anchor: Anchor }>,
      required: true
    },
    moveHandles: {
      type: [String, Array] as PropType<string | string[]>,
      default: undefined
    },
    readonly: {
      type: Boolean,
      default: false
    },
    removable: {
      type: Boolean,
      default: true
    },
    hideable: {
      type: Boolean,
      default: true
    },
    inlineEdit: {
      type: Boolean,
      default: true
    },
    // woke: a big window is built once the overlay has been idle a while after
    // launch, instead of on its first open, so that open isn't the slow one.
    buildIdle: {
      type: Boolean,
      default: false
    }
  },
  // 'moved': the user dragged the widget to a new spot. Resizing can shift the
  // anchor too, but that isn't a move.
  // open: a click or key opened it, also when it was open.
  emits: ['moved', 'open'],
  setup (props, { emit }) {
    const wm = inject<WidgetManager>('wm')!
    const { t } = useI18n()
    const isEditing = ref(false)
    const isMoving = ref(false)
    const widgetEl = ref<HTMLElement | null>(null)

    type WokeConfig = { wokeSizes?: Record<string, unknown>, wokeMinimized?: MinimizedState }
    const woke = () => props.config as unknown as WokeConfig

    // woke: true from the first time this window is shown, for good. Until then
    // its panels hold back their contents (WPanel), so a tool nobody opens
    // costs no page elements or click handlers. Sync: a tool that asks to show
    // and reaches into its panel on the next tick finds it filled.
    const opened = shallowRef(props.config.wmWants === 'show')
    if (!opened.value) {
      const stop = watch(() => props.config.wmWants, (wants) => {
        if (wants !== 'show') return
        opened.value = true
        stop()
      }, { flush: 'sync' })
      if (props.buildIdle) {
        const timer = setTimeout(() => { whenIdle(() => { opened.value = true }) }, BUILD_IDLE_MS)
        onBeforeUnmount(() => { clearTimeout(timer) })
      }
    }

    // woke: panels that have a title bar, first one shows the window buttons.
    const panels = shallowRef<symbol[]>([])

    // Fixed-in-place widgets are given a copy of their config, so nothing
    // written here would stick.
    const canMinimize = computed(() => props.moveHandles !== 'none' && (panels.value.length > 0 || !!woke().wokeMinimized))
    const minimized = computed(() => canMinimize.value && !!woke().wokeMinimized)

    // ---- Staying on screen ----
    // A widget that overflows is drawn shifted back on screen when it opens,
    // changes size, or the window changes. The shift isn't saved: the overlay
    // window can be briefly small, and a panel's content can grow for a moment,
    // and neither should lose where the user put it. Moving or resizing the
    // widget by hand makes the shifted spot the real one.
    const fitShift = shallowRef({ x: 0, y: 0 })
    let fitHeld = false

    // Fixed-height panels can stick out of the widget's own box.
    function widgetBounds () {
      const el = widgetEl.value
      if (!el) return null
      const r = el.getBoundingClientRect()
      if (!r.width && !r.height) return null
      const box = { left: r.left, top: r.top, right: r.right, bottom: r.bottom }
      for (const panel of el.querySelectorAll('[data-w-panel]')) {
        const p = panel.getBoundingClientRect()
        if (!p.width || !p.height) continue
        box.left = Math.min(box.left, p.left)
        box.top = Math.min(box.top, p.top)
        box.right = Math.max(box.right, p.right)
        box.bottom = Math.max(box.bottom, p.bottom)
      }
      return box
    }

    function fitToScreen () {
      if (fitHeld || isMoving.value) return
      const zero = { x: 0, y: 0 }
      if (props.moveHandles === 'none') { fitShift.value = zero; return }
      const box = widgetBounds()
      const W = window.innerWidth
      const H = window.innerHeight
      if (!box || !W || !H) return
      const { x, y } = fitShift.value
      const next = fitOffset({ left: box.left - x, right: box.right - x, top: box.top - y, bottom: box.bottom - y }, W, H)
      if (next.x !== x || next.y !== y) fitShift.value = next
    }

    function bakeFitShift () {
      const { x, y } = fitShift.value
      if (!x && !y) return
      props.config.anchor.x += x / window.innerWidth * 100
      props.config.anchor.y += y / window.innerHeight * 100
      fitShift.value = { x: 0, y: 0 }
    }

    function beginResize () {
      bakeFitShift()
      fitHeld = true
      return () => { fitHeld = false; fitToScreen() }
    }

    // Fires on opening too: a hidden widget has no size. Made on first use, as
    // the panels inside mount before this component does.
    let sizeObserver: ResizeObserver | null = null
    const observer = () => (sizeObserver ??= new ResizeObserver(() => { tryPendingRestore(); fitToScreen() }))
    onMounted(() => {
      if (widgetEl.value) observer().observe(widgetEl.value)
      window.addEventListener('resize', fitToScreen)
    })
    onBeforeUnmount(() => {
      sizeObserver?.disconnect()
      window.removeEventListener('resize', fitToScreen)
    })
    watch(() => [props.config.anchor.pos, props.config.anchor.x, props.config.anchor.y], fitToScreen, { flush: 'post' })

    function toggleMinimize () {
      if (!widgetEl.value || !canMinimize.value) return
      restorePending = false
      const rect = widgetEl.value.getBoundingClientRect()
      const state = woke().wokeMinimized
      fitShift.value = { x: 0, y: 0 }
      if (state) {
        props.config.anchor = restoreAnchor(state, props.config.anchor, rect, window.innerWidth, window.innerHeight)
        woke().wokeMinimized = undefined
      } else {
        const next = minimizeAnchor(props.config.anchor, rect, window.innerWidth, window.innerHeight)
        props.config.anchor = { ...next.pinned }
        woke().wokeMinimized = next
      }
    }

    // Asked to open while minimized: restore. restoreAnchor may need the bar's
    // spot on screen, and a widget that isn't drawn yet (hidden, or the overlay
    // still coming up) has no box, so it waits until the widget has a size.
    let restorePending = false
    function tryPendingRestore () {
      if (!restorePending) return
      if (!minimized.value) { restorePending = false; return }
      if (!widgetBounds()) return
      toggleMinimize()
    }
    function onShow () {
      emit('open')
      if (!minimized.value) return
      restorePending = true
      nextTick(tryPendingRestore)
    }
    let stopRestore = onRestoreRequest(props.config.wmId, onShow)
    watch(() => props.config.wmId, (id) => { stopRestore(); stopRestore = onRestoreRequest(id, onShow) })
    onBeforeUnmount(() => stopRestore())

    function hide () {
      wm.hide(props.config.wmId)
    }
    function hideWithUndo () {
      const wmId = props.config.wmId
      hide()
      toast('Window hidden. Open it again from its icon or All tools.', {
        ms: 10000,
        undo: () => {
          const all = wm.widgets.value
          // Gone (tab removed) or already back: nothing to undo. Showing it
          // would also close an exclusive window opened since (settings).
          if (all.find(w => w.wmId === wmId)?.wmWants !== 'hide') return
          if (all.some(w => w.wmId !== wmId && w.wmZorder === 'exclusive' && w.wmWants === 'show')) return
          wm.show(wmId)
        }
      })
    }
    function toggleEdit () {
      isMoving.value = false
      if (props.inlineEdit) {
        isEditing.value = !isEditing.value
      } else {
        const settings = wm.widgets.value.find(w => w.wmType === 'settings')!
        wm.setFlag(settings.wmId, `settings::widget=${props.config.wmId}`, true)
        wm.show(settings.wmId)
      }
    }
    function toggleMove () {
      bakeFitShift()
      isMoving.value = !isMoving.value
      isEditing.value = false
      fitToScreen()
    }
    // No "are you sure": delete now, offer Undo (P9).
    function removeWidget () {
      const config = props.config
      wm.remove(config.wmId)
      toast(`${config.wmTitle || capitalize(config.wmType)} deleted`, { ms: 10000, undo: () => { wm.widgets.value.push(config) } })
    }

    // In title-bar order. Panels draw these as buttons; the right-click menu
    // lists the same ones, plus the options too rare to earn a button.
    const windowActions = computed(() => [
      ...(!props.readonly ? [{ id: 'edit', label: capitalize(t('widget.edit')), icon: 'fas fa-cog', active: isEditing.value, action: toggleEdit }] : []),
      ...(props.removable ? [{ id: 'delete', label: capitalize(t('widget.delete')), icon: 'fas fa-trash', danger: true, action: removeWidget }] : []),
      ...(canMinimize.value
        ? [{ id: 'minimize', label: minimized.value ? 'Restore' : 'Minimize', icon: minimized.value ? 'fas fa-window-maximize' : 'fas fa-minus', action: toggleMinimize }]
        : []),
      ...(props.hideable ? [{ id: 'hide', label: capitalize(t('widget.hide')), icon: 'fas fa-times', action: hide }] : [])
    ])

    function handleContextMenu (e: MouseEvent) {
      // A row inside already opened its own menu; text fields keep their own.
      if (e.defaultPrevented || !widgetEl.value?.contains(e.target as Node)) return
      if ((e.target as Element).closest('input, textarea, select, webview')) return

      const get = (id: string) => windowActions.value.find(a => a.id === id)
      const entry = (id: string) => {
        const a = get(id)
        return a ? [{ label: a.label, icon: a.icon, danger: a.danger, action: a.action }] : []
      }
      const sizes = woke().wokeSizes
      // The menu can open over a panel's own controls (a loot filter rule's
      // Show/Hide), so its entries say they act on the whole window, and
      // hiding offers Undo: the window would otherwise just vanish.
      const hideEntry = get('hide')
        ? [{ label: 'Hide window', icon: 'fas fa-times', action: hideWithUndo }]
        : []
      const items: MenuEntry[] = [
        ...entry('minimize').map(e => ({ ...e, label: `${e.label} window` })),
        ...hideEntry,
        ...entry('edit'),
        // Dragging moves a widget; these handles only change the corner it
        // stays anchored to, which sets the way it grows.
        ...(props.moveHandles !== 'none'
          ? [{ label: isMoving.value ? 'Done choosing anchor' : 'Choose anchor corner', icon: 'fas fa-anchor', action: toggleMove }]
          : []),
        ...(sizes && Object.keys(sizes).length
          ? [{ label: 'Reset size', icon: 'fas fa-undo', action: () => { woke().wokeSizes = {} } }]
          : []),
        ...(get('delete') ? [{ separator: true as const }, ...entry('delete')] : [])
      ]
      if (items.length) openMenu(e, items)
    }

    // woke: panels inside read the widget config to remember their size.
    // Through getters: the config object is replaced whenever the whole
    // config is (settings changes), while this component stays mounted.
    provide('wokeWidgetConfig', {
      get wmId () { return props.config.wmId },
      get opened () { return opened.value },
      get anchor () { return props.config.anchor },
      get wokeSizes () { return woke().wokeSizes },
      set wokeSizes (v: Record<string, unknown> | undefined) { woke().wokeSizes = v },
      get canMove () { return props.moveHandles !== 'none' },
      get element () { return widgetEl.value },
      bounds: widgetBounds,
      beginResize,
      watchSize (el: Element) {
        observer().observe(el)
        return () => observer().unobserve(el)
      },
      get minimized () { return minimized.value },
      get canMinimize () { return canMinimize.value },
      get windowActions () { return windowActions.value },
      toggleMinimize,
      addPanel (id: symbol) { panels.value = [...panels.value, id] },
      removePanel (id: symbol) { panels.value = panels.value.filter(p => p !== id) },
      isPrimaryPanel (id: symbol) { return panels.value[0] === id }
    })

    const layer = computed(() => {
      const { wmZorder } = props.config
      return typeof wmZorder === 'number' ? wmZorder : undefined
    })
    const moverPosition = computed(() => ({ ...handleOnScreen(props.config.anchor), zIndex: layer.value }))
    // Near a screen edge the widget keeps a usable size and fitToScreen moves
    // it, instead of being crushed to nothing.
    const widgetPosition = computed(() => ({
      ...anchoredStyle(props.config.anchor, fitShift.value, { w: MIN_ROOM_W_PX, h: MIN_ROOM_H_PX }),
      zIndex: layer.value
    }))
    const otherPoints = computed(() => allowedPoints(props.moveHandles).filter(pos => pos !== props.config.anchor.pos))

    // One of the anchor handles: hold the widget by that point, at the pointer.
    function startMove (pos: string, down: MouseEvent) {
      const restoreWebviews = releaseWebviewsForDrag()
      const stop = new AbortController()
      const end = () => {
        stop.abort()
        restoreWebviews()
      }
      const follow = (e: MouseEvent) => {
        const percent = (at: number, size: number) => 100 * Math.min(1, Math.max(0, at / size))
        props.config.anchor.x = percent(e.clientX, window.innerWidth)
        props.config.anchor.y = percent(e.clientY, window.innerHeight)
      }
      fitShift.value = { x: 0, y: 0 }
      emit('moved')
      props.config.anchor.pos = pos
      follow(down)
      document.addEventListener('mousemove', follow, { signal: stop.signal })
      document.addEventListener('mouseup', end, { signal: stop.signal })
      window.addEventListener('blur', end, { signal: stop.signal })
    }

    // woke: drag a widget directly instead of going through its Move handles.
    // Woke panels drag by their title bar; other widgets by any part that isn't a control.
    function startDrag (e: MouseEvent) {
      if (e.button !== 0 || props.moveHandles === 'none' || isMoving.value || !widgetEl.value) return
      const target = e.target as Element
      if (target.closest('button, a, input, select, textarea, label, [role="button"]')) return
      if (target.closest('.w-surface') && !target.closest('[data-widget-drag]')) return
      e.preventDefault()

      const el = widgetEl.value
      const rect = el.getBoundingClientRect()
      // From where it's drawn, which can differ from the saved spot (see fitToScreen).
      const startX = props.config.anchor.x + fitShift.value.x / window.innerWidth * 100
      const startY = props.config.anchor.y + fitShift.value.y / window.innerHeight * 100
      const restoreWebviews = releaseWebviewsForDrag()
      let dragged = false
      let last: MouseEvent | null = null
      let frame = 0
      let offset = { dx: 0, dy: 0 }
      let anchorAtStart: Anchor | null = null

      // While dragging, the widget is only shifted on screen (CSS translate, at
      // most once a frame): the panel isn't rebuilt or laid out again for every
      // mouse move, which made big panels lag. The new spot is saved on release.
      // No will-change: the overlay draws without the GPU, and a panel on its
      // own layer splits into dozens of overlapping layers that are all drawn
      // again every frame (the loot filter editor dropped frames down to 12 fps).
      // Redrawing the moved strip of the page costs far less.
      function place () {
        frame = 0
        const ev = last
        if (!ev) return
        const dx = ev.clientX - e.clientX
        const dy = ev.clientY - e.clientY
        // Kept on screen (see clampDrag).
        offset = clampDrag(rect, dx, dy, window.innerWidth, window.innerHeight)
        el.style.translate = `${offset.dx}px ${offset.dy}px`
      }
      function onMove (ev: MouseEvent) {
        const dx = ev.clientX - e.clientX
        const dy = ev.clientY - e.clientY
        if (!dragged && Math.hypot(dx, dy) < DRAG_START_PX) return
        if (!dragged) {
          dragged = true
          fitHeld = true
          // fitToScreen's shift becomes part of the drag, so nothing jumps.
          const { x, y } = fitShift.value
          if (x || y) {
            props.config.anchor.x += x / window.innerWidth * 100
            props.config.anchor.y += y / window.innerHeight * 100
            fitShift.value = { x: 0, y: 0 }
          }
          anchorAtStart = props.config.anchor
          // Stays solid and lifts on a deeper shadow while it moves.
          el.dataset.wLifted = ''
          emit('moved')
        }
        last = ev
        if (!frame) frame = requestAnimationFrame(place)
      }
      // The window losing focus mid-drag (Esc, Alt+Tab) can swallow the
      // mouseup: the drag ends there too, so the shift isn't left unsaved.
      function onUp () {
        restoreWebviews()
        document.removeEventListener('mousemove', onMove)
        document.removeEventListener('mouseup', onUp)
        window.removeEventListener('blur', onUp)
        if (dragged) {
          if (frame) cancelAnimationFrame(frame)
          place()
          // A widget's own mouseup can run first and place it itself (the rail
          // dropped on an edge lies flat under the buffs): that spot wins.
          if (props.config.anchor === anchorAtStart) {
            props.config.anchor.x = startX + offset.dx / window.innerWidth * 100
            props.config.anchor.y = startY + offset.dy / window.innerHeight * 100
          }
          el.style.removeProperty('translate')
          if (!isMoving.value) delete el.dataset.wLifted
          swallowNextClick()
        }
        // Stays where it was dropped, even partly off screen: a big panel can be
        // pushed aside (see clampDrag), and it comes back the next time it opens.
        fitHeld = false
      }
      document.addEventListener('mousemove', onMove)
      document.addEventListener('mouseup', onUp)
      window.addEventListener('blur', onUp)
    }

    return {
      moverPosition,
      widgetPosition,
      widgetEl,
      handleContextMenu,
      // Panels rise into place when they open, which throws off a measurement
      // taken during that.
      handleAnimationEnd (e: AnimationEvent) {
        if (e.animationName === 'w-enter') fitToScreen()
      },
      handleMouseDown (e: MouseEvent) {
        // A widget drawn fixed in place can be a copy without an id.
        if (props.config.wmId != null) wm.bringToTop(props.config.wmId)
        startDrag(e)
      },
      startMove,
      isMoving,
      isEditing,
      otherPoints,
      handleOnWidget
    }
  }
})
</script>

<style lang="postcss" module>
.widget {
  position: absolute;
  display: flex;
}

/* A window being moved: solid, on a deeper shadow (it used to turn
   see-through). The shadow is its own layer under the window so the window's
   frame keeps its own. No transition: the overlay draws without the GPU, and
   a growing shadow would redraw the whole window every frame. */
.widget[data-w-lifted] { isolation: isolate; }
.widget[data-w-lifted]::before {
  content: ''; position: absolute; inset: 0; z-index: -1; pointer-events: none;
  border-radius: 4px; box-shadow: 0 14px 32px rgba(0, 0, 0, 0.65), 0 3px 8px rgba(0, 0, 0, 0.5);
}

.draggable :global([data-widget-drag]) {
  cursor: move;
}

.mover {
  position: absolute;
  width: 1rem;
  height: 1rem;
  background: rgba(0, 0, 0, 0.2);
  border: 0.25rem solid rgba(0, 0, 0, 0.6);
  cursor: move;
  user-select: none;
}

/* The one at the anchor itself. */
.active {
  position: fixed;
  border-color: #fff;
  box-shadow: 0 1px 3px #000, 0 1px 2px #000;
}
</style>

<style lang="postcss">
.widget-default-style {
  @apply bg-gray-900 rounded;
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.75), 0 1px 2px rgba(0, 0, 0, 0.75);
}
</style>
