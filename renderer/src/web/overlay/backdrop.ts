// The shade behind the overlay's windows, fading in and out with them.
import { computed, shallowRef, watch, type Ref } from 'vue'
import { AppConfig } from '@/web/Config'
import { instantCardShown } from '@/web/woke/price-insight/view'
import { backdropPaint, backdropPercent } from '@/web/woke/ui/see-through'

export function useBackdrop (active: Ref<boolean>) {
  // None behind the small poe.ninja card.
  const colour = computed(() => active.value && !instantCardShown.value ? AppConfig().overlayBackground : undefined)
  const wanted = computed(() => colour.value != null && backdropPercent(colour.value) > 0)

  // In two frames late, so the fade starts after the frame that draws the
  // opening window (a heavy one without the GPU would swallow the whole fade).
  // Out at once: the game already has its clicks back.
  const on = shallowRef(false)
  let frame = 0
  watch(wanted, (isWanted) => {
    cancelAnimationFrame(frame)
    if (!isWanted) { on.value = false; return }
    frame = requestAnimationFrame(() => {
      frame = requestAnimationFrame(() => { on.value = wanted.value })
    })
  }, { immediate: true })

  // Keeps its last look while it fades out, when the colour is already gone.
  const look = shallowRef('none')
  watch(colour, (c) => { if (c != null) look.value = backdropPaint(c) }, { immediate: true })

  return { wanted, on, look }
}
