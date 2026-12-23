<template>
  <div id="overlay-window" class="overflow-hidden relative w-full h-full"
    :style="{ '--game-panel': poePanelWidth.toFixed(4) + 'px' }">
    <!-- <div style="border: 4px solid red; top: 0; left: 0; height: 100%; width: 100%; position: absolute;"></div> -->
    <!-- The click layer keeps a 1/255 tint while there's a backdrop: without the GPU, Windows sends
         clicks on fully clear pixels to the game, and the vignette's middle (or its first faded-in
         frames) is clear. With the backdrop off it stays clear, as before, so clicks go to the game. -->
    <div style="top: 0; left: 0; height: 100%; width: 100%; position: absolute;"
      :style="{ background: backdropWanted ? CLICK_FLOOR : undefined }"
      @click="handleBackgroundClick"></div>
    <!-- woke: the backdrop fades in and out with the window instead of snapping (Guy, 22 Dec);
         its own layer, so clicks on the dark area work as before. -->
    <div class="w-backdrop" :data-on="backdropOn ? '' : undefined" :style="{ background: backdropLook }"></div>
    <!-- woke: a window fades shut in --w-dur-out instead of popping (pick B, 22 Dec). Opening
         keeps each panel's own rise (.w-enter), which replays when it shows again. -->
    <template v-for="widget of widgets" :key="widget.wmId">
      <Transition name="w-close">
        <component
          v-show="isVisible(widget.wmId)"
          :config="widget"
          :id="`widget-${widget.wmId}`"
          :data-wm-type="widget.wmType"
          :is="registry.getWidgetComponent(widget.wmType)" />
      </Transition>
    </template>
    <pre v-if="showLogs"
      class="widget-default-style p-4 mx-auto mt-6 overflow-hidden"
      style="max-width: 38rem; z-index: 999; position: absolute; left: 0; right: 0;"
    >{{ logs }}</pre>
    <loading-animation />
    <woke-overlay />
    <div v-if="showEditingNotification"
      class="widget-default-style p-6 bg-blue-600 mx-auto text-center text-base mt-6"
      style="min-width: 30rem; z-index: 998; width: fit-content; position: absolute; left: 0; right: 0;">
      <I18nT keypath="reopen_settings">
        <span class="bg-blue-800 rounded px-1">{{ overlayKey }}</span>
      </I18nT>
    </div>
    <!-- <div v-show="!gameFocused && !active">
      <div style="right: 24px; bottom: 24px; position: absolute;" class="bg-red-500 p-2 rounded">Game window is not active</div>
    </div> -->
  </div>
</template>

<script lang="ts">
import { defineComponent, provide, shallowRef, watch, readonly, computed, onMounted, nextTick } from 'vue'
import { I18nT, useI18n } from '@/web/i18n'
import { Host } from '@/web/background/IPC'
import { Widget, WidgetManager } from './interfaces'
import type { PriceCheckWidget } from './widgets'
import { registry } from './widget-registry.js'
import { AppConfig, configReplaced, saveConfig, pushHostConfig } from '@/web/Config'
import LoadingAnimation from './LoadingAnimation.vue'
import { WokeOverlay } from '@/web/woke'
import { isModuleOn, isWidgetTypeOn } from '@/web/woke/modules'
import { addEssenceScanWidget } from '@/web/woke/essence-scan/widget'
import { addRuneshapeScanWidget } from '@/web/woke/runeshape/widget'
import { requestRestore } from '@/web/woke/ui/window-anchor'
import { backdropPaint, backdropPercent, CLICK_FLOOR } from '@/web/woke/ui/see-through'
import { keepZorderUnderCap } from './zorder'
import { installMouseBack } from '@/web/woke/ui/mouse-back-close'
import { installCtrlHeld } from '@/web/woke/ui/ctrl-held'
// ---
import { usePoeninja } from '@/web/background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import { handleLine } from '@/web/client-log/client-log'
import { instantCardShown } from '@/web/woke/price-insight/view'
import { bindHintsConfig, setOverlayOpen } from '@/web/woke/shared/hints'

type WMID = Widget['wmId']

export default defineComponent({
  components: {
    I18nT,
    LoadingAnimation,
    WokeOverlay
  },
  setup () {
    usePoeninja()
    useLeagues().load()

    // woke: Essence scan switched on from anywhere gets its panel, so its
    // on/off hotkey exists (the scan only starts from that key or the panel).
    watch(() => isModuleOn(AppConfig(), 'essence-scan'), (on, was) => {
      if (!on || was !== false) return
      const pc = AppConfig<PriceCheckWidget>('price-check')
      if (addEssenceScanWidget(AppConfig(), pc ? `${pc.hotkeyHold} + ${pc.hotkey}` : null)) { pushHostConfig(); saveConfig() }
    })
    watch(() => isModuleOn(AppConfig(), 'runeshape-scan'), (on, was) => {
      if (!on || was !== false) return
      const pc = AppConfig<PriceCheckWidget>('price-check')
      if (addRuneshapeScanWidget(AppConfig(), pc ? `${pc.hotkeyHold} + ${pc.hotkey}` : null)) { pushHostConfig(); saveConfig() }
    })

    const active = shallowRef(!Host.isElectron)
    const gameFocused = shallowRef(false)
    const hideUI = shallowRef(false)
    const showEditingNotification = shallowRef(false)

    // woke: tips (shared/hints.ts) live in the config and count one showing per overlay open.
    bindHintsConfig(() => AppConfig().woke)
    setOverlayOpen(active.value)
    watch(active, (active) => {
      setOverlayOpen(active)
      if (active) {
        showEditingNotification.value = false
      }
    })

    const widgets = computed<Widget[]>({
      get () {
        return AppConfig().widgets
      },
      set (value) {
        AppConfig().widgets = value
      }
    })

    window.addEventListener('blur', () => {
      nextTick(() => { saveConfig() })
    })
    window.addEventListener('focus', () => {
      Host.sendEvent({
        name: 'CLIENT->MAIN::used-recently',
        payload: { isOverlay: Host.isElectron }
      })
    })

    // woke: only when the config was swapped under it. The echo of our own save
    // closed a Settings window opened just after that save went out.
    configReplaced.add(() => {
      const widget = topmostOrExclusiveWidget.value
      if (widget.wmType === 'settings') {
        hide(widget.wmId)
      }
      // Setup for the other game doesn't send this one's hotkeys itself.
      pushHostConfig()
    })

    Host.onEvent('MAIN->OVERLAY::focus-change', (state) => {
      active.value = state.overlay
      gameFocused.value = state.game

      if (active.value === false) {
        for (const w of widgets.value) {
          if (w.wmFlags.includes('hide-on-blur')) {
            hide(w.wmId)
          }
        }
      } else {
        for (const w of widgets.value) {
          if (w.wmFlags.includes('hide-on-focus')) {
            hide(w.wmId)
          }
        }
      }
    })
    Host.onEvent('MAIN->OVERLAY::visibility', (e) => {
      hideUI.value = !e.isVisible
    })

    Host.onEvent('MAIN->CLIENT::game-log', (e) => {
      for (const line of e.lines) {
        handleLine(line)
      }
    })

    onMounted(() => {
      nextTick(() => {
        Host.sendEvent({
          name: 'CLIENT->MAIN::used-recently',
          payload: { isOverlay: Host.isElectron }
        })
        pushHostConfig()
      })
    })

    const size = (() => {
      const size = shallowRef({
        width: window.innerWidth,
        height: window.innerHeight
      })
      window.addEventListener('resize', () => {
        size.value = {
          width: window.innerWidth,
          height: window.innerHeight
        }
      })
      return readonly(size)
    })()

    function show (wmId: WMID) {
      bringToTop(wmId)
      const topmostWidget = topmostOrExclusiveWidget.value
      if (topmostWidget.wmZorder === 'exclusive') {
        hide(topmostWidget.wmId)
      }
      widgets.value.find(_ => _.wmId === wmId)!.wmWants = 'show'
      requestRestore(wmId)
    }

    function hide (wmId: WMID) {
      widgets.value.find(_ => _.wmId === wmId)!.wmWants = 'hide'
    }

    function remove (wmId: WMID) {
      widgets.value = widgets.value.filter(_ => _.wmId !== wmId)
    }

    function setFlag (wmId: WMID, flag: Widget['wmFlags'][number], state: boolean) {
      const widget = AppConfig().widgets.find(_ => _.wmId === wmId)!
      const hasFlag = widget.wmFlags.includes(flag)
      if (state === false && hasFlag === true) {
        widget.wmFlags = widget.wmFlags.filter(_ => _ !== flag)
        return true
      }
      if (state === true && hasFlag === false) {
        widget.wmFlags.push(flag)
        return true
      }
      return false
    }

    function bringToTop (wmId: WMID) {
      if (wmId === topmostWidget.value.wmId) return

      const widget = AppConfig().widgets.find(_ => _.wmId === wmId)!
      if (widget.wmZorder !== 'exclusive') {
        widget.wmZorder = (topmostWidget.value.wmZorder as number) + 1
        // woke: past the cap a panel covers the item tooltip and pop-ups.
        keepZorderUnderCap(AppConfig().widgets)
      }
    }

    function create (wmType: Widget['wmType']) {
      AppConfig().widgets.push({
        wmId: Math.max(0, ...AppConfig().widgets.map(_ => _.wmId)) + 1,
        wmType,
        wmTitle: '',
        wmWants: 'hide',
        wmZorder: null,
        wmFlags: ['uninitialized']
      })
    }

    const visibilityState = computed(() => {
      let showExclusive = AppConfig().widgets
        .find(w => w.wmZorder === 'exclusive' && w.wmWants === 'show')
      if (!active.value && showExclusive && showExclusive.wmFlags.includes('invisible-on-blur')) {
        showExclusive = undefined
      }

      return AppConfig().widgets.map(w => ({
        wmId: w.wmId,
        isVisible:
          hideUI.value ? (active.value && w.wmWants === 'show' && w.wmFlags.includes('ignore-ui-visibility'))
            : !active.value && w.wmFlags.includes('invisible-on-blur') ? false
                : showExclusive ? w === showExclusive
                  : w.wmWants === 'show'
      }))
    })

    const topmostWidget = computed<Widget>(() => {
      // guaranteed to always exist because of the 'widget-menu'
      return AppConfig().widgets
        .filter(w => w.wmZorder !== 'exclusive' && w.wmZorder != null)
        .sort((a, b) => (b.wmZorder as number) - (a.wmZorder as number))[0]
    })

    const topmostOrExclusiveWidget = computed<Widget>(() => {
      const showExclusive = AppConfig().widgets
        .find(w => w.wmZorder === 'exclusive' && w.wmWants === 'show')

      return showExclusive || topmostWidget.value
    })

    watch(topmostOrExclusiveWidget, (widget, wasWidget) => {
      showEditingNotification.value = (widget.wmType === 'settings')
      // TODO: hack, should find a better way to save config
      if (wasWidget && wasWidget.wmZorder === 'exclusive' && wasWidget.wmType !== 'settings') {
        saveConfig()
      }
    }, { immediate: false })

    const poePanelWidth = computed(() => {
      if (!Host.isElectron) return 0
      // sidebar is 986px at Wx1600H
      const ratio = 986 / 1600
      return size.value.height * ratio
    })

    provide<WidgetManager>('wm', {
      poePanelWidth,
      size,
      active,
      widgets: computed(() => AppConfig().widgets),
      show,
      hide,
      remove,
      bringToTop,
      create,
      setFlag
    })

    installCtrlHeld()
    // woke: the mouse's Back button closes the panel under it, else back to the game (WOKEPOET-1039).
    installMouseBack({
      ignore: (target) => {
        const el = (target as Element | null)?.closest?.('[id^="widget-"]')
        const w = el && AppConfig().widgets.find(w => `widget-${w.wmId}` === el.id)
        return !!w && !isVisible(w.wmId)
      },
      widgetAt: (target) => {
        const el = (target as Element | null)?.closest?.('[id^="widget-"]')
        const id = el?.id.slice('widget-'.length)
        return AppConfig().widgets.find(w => String(w.wmId) === id && isVisible(w.wmId)) ?? null
      },
      close: (wmId) => { hide(wmId as Widget['wmId']) },
      toGame: () => {
        Host.sendEvent({ name: 'OVERLAY->MAIN::focus-game', payload: undefined })
      }
    })

    function handleBackgroundClick () {
      if (!Host.isElectron) {
        const widget = topmostOrExclusiveWidget.value
        if (widget.wmZorder === 'exclusive') {
          hide(widget.wmId)
        }
      } else if (AppConfig().overlayBackgroundClose) {
        Host.sendEvent({ name: 'OVERLAY->MAIN::focus-game', payload: undefined })
      }
    }

    const overlayBackground = computed<string | undefined>(() => {
      if (!active.value) return undefined
      // woke: nothing behind the small poe.ninja card (Guy, 2026-11-22).
      if (instantCardShown.value) return undefined
      return AppConfig().overlayBackground
    })

    const backdropWanted = computed(() => overlayBackground.value != null && backdropPercent(overlayBackground.value) > 0)
    // On: two frames later, so the fade starts after the frame that draws the
    // opening window (a heavy one without the GPU would swallow the whole fade).
    // Off: at once, the game already has its clicks back.
    const backdropOn = shallowRef(false)
    let backdropFrame = 0
    watch(backdropWanted, (on) => {
      cancelAnimationFrame(backdropFrame)
      if (!on) { backdropOn.value = false; return }
      backdropFrame = requestAnimationFrame(() => {
        backdropFrame = requestAnimationFrame(() => { backdropOn.value = backdropWanted.value })
      })
    }, { immediate: true })
    // Keeps the last look while it fades out, after the colour is already gone.
    const backdropLook = shallowRef('none')
    watch(overlayBackground, (c) => { if (c != null) backdropLook.value = backdropPaint(c) }, { immediate: true })

    function isVisible (wmId: Widget['wmId']): boolean {
      return visibilityState.value
        .find(_ => _.wmId === wmId)!
        .isVisible
    }

    document.addEventListener('click', (e) => {
      if (e.target instanceof HTMLInputElement && e.target.type === 'file') {
        showEditingNotification.value = true
      }
    })

    function sliceLastLines (text: string, numLines: number) {
      let lfIndex = text.length - 1
      for (let i = 0; i < numLines; i++) {
        lfIndex = text.lastIndexOf('\n', lfIndex - 1)
        if (lfIndex === -1) return text
      }
      return text.slice(lfIndex + 1)
    }

    const { t } = useI18n()

    return {
      t,
      poePanelWidth,
      backdropOn,
      backdropWanted,
      backdropLook,
      CLICK_FLOOR,
      // woke: widgets of switched-off modules stay in config but aren't mounted
      widgets: computed(() => AppConfig().widgets.filter(w => isWidgetTypeOn(AppConfig(), w.wmType))),
      handleBackgroundClick,
      isVisible,
      overlayKey: computed(() => AppConfig().overlayKey),
      get showLogs () { return !active.value && AppConfig().logKeys },
      logs: computed(() => sliceLastLines(Host.logs.value, 11)),
      showEditingNotification: computed(() => !active.value && showEditingNotification.value),
      registry
    }
  }
})
</script>
