// Settings › Look, "Animations": marks the page while they're off. theme.css
// and motion.ts read the mark.
import { watch } from 'vue'
import { AppConfig } from '@/web/Config'

export function followMotionSetting () {
  watch(() => AppConfig().animations !== false, (on) => {
    if (on) delete document.documentElement.dataset.wokeMotion
    else document.documentElement.dataset.wokeMotion = 'off'
  }, { immediate: true })
}
