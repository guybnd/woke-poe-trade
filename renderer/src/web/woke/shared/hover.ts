// Hover that also works while the game has focus. The overlay window is
// click-through then, so the DOM sees no mouse; main/src/woke/hover.ts watches
// the global mouse against the rects we register here.
import { nextTick, shallowRef, watch, onMounted, onUnmounted } from 'vue'
import type { Ref } from 'vue'
import { Host } from '@/web/background/IPC'

let nextOwner = 1

// Bumped when zones may have moved with no size change (dock icons shifting as
// one comes or goes): otherwise main has the old place until the next check.
const zonesMoved = shallowRef(0)
export function hoverZonesMoved () { zonesMoved.value++ }

// One slow check for every zone, not a timer each: a dock icon that stays up
// through a map has three zones, and timers wake the overlay while you play.
const CHECK_MS = 6000
const NONE = '[]'
const checks = new Set<() => void>()
let checkTimer: ReturnType<typeof setInterval> | null = null
function addCheck (fn: () => void) {
  checks.add(fn)
  checkTimer ??= setInterval(() => { for (const check of checks) check() }, CHECK_MS)
}
function removeCheck (fn: () => void) {
  checks.delete(fn)
  if (!checks.size && checkTimer) { clearInterval(checkTimer); checkTimer = null }
}

// Main dropped every zone (the rescue hotkey): each live one sends again.
const resends = new Set<() => void>()
let resendListening = false
function addResend (fn: () => void) {
  resends.add(fn)
  if (resendListening) return
  resendListening = true
  Host.onEvent('MAIN->OVERLAY::woke-hover-resend', () => { for (const resend of resends) resend() })
}

export function useHoverZone (
  el: Ref<HTMLElement | null | undefined>,
  opts: {
    // Make the overlay clickable after the mouse rests on the zone.
    activate?: () => boolean
    // ...but only while Alt is held (main watches it): a tooltip kept over the game.
    altOnly?: boolean
    // Register only while this returns true.
    enabled: () => boolean
    // The left button went down on the zone, even while the game has focus
    // (the game gets that click too). `taken`: the mouse was already taken, so
    // the game did not get it.
    onClick?: (taken: boolean) => void
    // The right button went down on the zone, with the mouse already taken (so
    // the game didn't get it).
    onRightClick?: () => void
  }
): Ref<boolean> {
  const owner = `woke-hover-${nextOwner++}`
  const zoneId = `${owner}:0`
  const hostInside = shallowRef(false)
  const domInside = shallowRef(false)
  const inside = shallowRef(false)

  // In the app the main process always knows. The DOM doesn't: the window stops
  // seeing the mouse as it goes click-through, so a mouseleave can go missing.
  const sync = () => { inside.value = Host.isElectron ? hostInside.value : domInside.value }

  function send () {
    const node = el.value
    const enabled = opts.enabled() && node && Host.isElectron
    const zones = []
    if (enabled) {
      const r = node.getBoundingClientRect()
      if (r.width > 0 && r.height > 0) {
        zones.push({
          id: zoneId,
          x: window.screenX + r.left,
          y: window.screenY + r.top,
          width: r.width,
          height: r.height,
          activate: opts.activate?.() ?? false,
          ...(opts.altOnly ? { altOnly: true } : {})
        })
      }
    }
    if (!zones.length) { hostInside.value = false; sync() }
    post(zones)
  }

  // Last zones the main process accepted; unchanged zones aren't resent.
  let lastSent: string | null = null

  function post (zones: Array<{ id: string, x: number, y: number, width: number, height: number, activate: boolean, altOnly?: boolean }>) {
    const key = JSON.stringify(zones)
    if (key === lastSent) return
    // The socket may not be open yet right after startup; the periodic check catches up.
    try {
      Host.sendEvent({ name: 'OVERLAY->MAIN::woke-hover-zones', payload: { owner, zones, dpr: window.devicePixelRatio } })
      lastSent = key
    } catch {}
  }

  const listener = Host.onEvent('MAIN->OVERLAY::woke-hover', (e) => {
    if (e.id !== zoneId) return
    hostInside.value = e.inside
    sync()
  })
  const clickListener = Host.onEvent('MAIN->OVERLAY::woke-hover-click', (e) => {
    if (e.id === zoneId) opts.onClick?.(e.taken)
  })

  const contextListener = Host.onEvent('MAIN->OVERLAY::woke-hover-context', (e) => {
    if (e.id === zoneId) opts.onRightClick?.()
  })

  const onEnter = () => { domInside.value = true; sync() }
  const onLeave = () => { domInside.value = false; sync() }

  let observer: ResizeObserver | null = null
  let bound: HTMLElement | null = null
  function bind (node: HTMLElement | null | undefined) {
    if (bound) {
      bound.removeEventListener('mouseenter', onEnter)
      bound.removeEventListener('mouseleave', onLeave)
      observer?.unobserve(bound)
    }
    bound = node ?? null
    if (bound) {
      bound.addEventListener('mouseenter', onEnter)
      bound.addEventListener('mouseleave', onLeave)
      observer?.observe(bound)
    }
  }

  // Widgets move by changing their anchor, which also changes the rect;
  // a cheap periodic check covers drags and window moves (sent only if changed).
  // A zone that is off, and told as off, has nothing to check: every wake-up
  // costs while you play.
  const check = () => {
    send()
    if (opts.enabled() || lastSent !== NONE) addCheck(check); else removeCheck(check)
  }
  const resend = () => { lastSent = null; check() }

  onMounted(() => {
    observer = new ResizeObserver(() => send())
    bind(el.value)
    check()
    addResend(resend)
  })
  watch(el, (node) => { bind(node); send() })
  watch(() => [opts.enabled(), opts.activate?.()], check)
  watch(zonesMoved, () => { nextTick(send).catch(() => {}) })

  onUnmounted(() => {
    listener.abort()
    clickListener.abort()
    contextListener.abort()
    bind(null)
    observer?.disconnect()
    removeCheck(check)
    resends.delete(resend)
    lastSent = null
    post([])
  })

  return inside
}
