// Small Vue helpers.
import { defineComponent, effectScope, onScopeDispose, readonly, ref, shallowRef, watch } from 'vue'
import type { DefineComponent, Ref, ShallowRef, Slot } from 'vue'

/** State made on first use and shared by everything after, whatever component asked first. */
export function createGlobalState<Args extends unknown[], T> (make: (...args: Args) => T): (...args: Args) => T {
  const scope = effectScope(true)
  let made = false
  let state: T
  return (...args) => {
    if (!made) {
      state = scope.run(() => make(...args))!
      made = true
    }
    return state
  }
}

/** Runs `tick` on every animation frame while active; it starts active, and ends with the component. */
export function useFrames (tick: (timestamp: number) => void) {
  const isActive = ref(false)
  let frame = 0
  function step (timestamp: number) {
    frame = 0
    tick(timestamp)
    // The tick may have paused, or paused and resumed.
    if (isActive.value && !frame) frame = requestAnimationFrame(step)
  }
  function resume () {
    if (isActive.value) return
    isActive.value = true
    frame = requestAnimationFrame(step)
  }
  function pause () {
    isActive.value = false
    cancelAnimationFrame(frame)
    frame = 0
  }
  resume()
  onScopeDispose(pause)
  return { isActive: readonly(isActive), pause, resume }
}

/** An element's width, kept current; 0 while it isn't drawn. */
export function useWidth (el: Ref<HTMLElement | null | undefined>): Ref<number> {
  const width = ref(0)
  let observer: ResizeObserver | null = null
  watch(el, (target) => {
    observer?.disconnect()
    observer = null
    width.value = target?.offsetWidth ?? 0
    if (!target) return
    observer = new ResizeObserver((entries) => { width.value = entries[entries.length - 1].contentRect.width })
    observer.observe(target)
  }, { immediate: true, flush: 'post' })
  onScopeDispose(() => { observer?.disconnect() })
  return width
}

/** A piece of template written once and drawn in several places of the same component. */
export function createReusableTemplate<Props extends object> () {
  const slot: ShallowRef<Slot | undefined> = shallowRef()
  const Define = defineComponent({
    setup (_, { slots }) {
      return () => { slot.value = slots.default }
    }
  }) as unknown as DefineComponent & { new (): { $slots: { default: (props: Props) => unknown } } }
  const Reuse = defineComponent({
    inheritAttrs: false,
    setup (_, { attrs }) {
      return () => slot.value?.(attrs)
    }
  }) as unknown as DefineComponent<Props>
  return [Define, Reuse] as const
}
