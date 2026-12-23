// The settings window's code (every page's list, search words, credits) loads
// the first time Settings opens: kept out of the startup JS (perf budget).
// From then on it stays mounted, as before.
import { defineAsyncComponent, defineComponent, h, shallowRef, watch } from 'vue'
import type { PropType } from 'vue'
import type { Widget } from '@/web/overlay/interfaces'

const SettingsShell = defineAsyncComponent(() => import('./SettingsShell.vue'))

export const WokeSettings = defineComponent({
  props: {
    widget: { type: Object as PropType<Widget>, required: true }
  },
  setup (props) {
    // A page asked for by flag before the code is in waits on the widget:
    // SettingsShell reads the flags as it mounts.
    const opened = shallowRef(false)
    watch(() => props.widget.wmWants, (wants) => {
      if (wants === 'show') opened.value = true
    }, { immediate: true })
    return () => opened.value ? h(SettingsShell, { widget: props.widget }) : null
  }
})
