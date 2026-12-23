// Hover zones for woke widgets. While the game has focus the overlay window is
// click-through, so the renderer never sees mouse hover. Widgets register
// screen rects here; we watch the global mouse and tell them when it enters
// or leaves. A zone marked `activate` also takes the mouse while it's over the
// zone, so clicks land there instead of in the game. The game keeps the keyboard
// until such a click, and gets it back when the mouse leaves. None of this opens
// the overlay: see OverlayWindow.assertCardActive.
import { powerMonitor, screen } from 'electron'
import type { Rectangle } from 'electron'
import { uIOhook, UiohookKey } from '../../native/uiohook'
import type { UiohookKeyboardEvent, UiohookMouseEvent } from '../../native/uiohook'
import type { ServerEvents } from '../server'
import type { OverlayWindow } from '../windowing/OverlayWindow'

const LEFT_BUTTON = 1
const MAX_HOLD_MS = 30_000
const RIGHT_BUTTON = 2
// Windows repeats a held key's keydown about every 30 ms after half a second;
// no Alt keydown for this long means the keyup was lost.
const ALT_REPEAT_MS = 1500

interface Zone {
  id: string
  // Where the overlay said it is, and the same in screen pixels. Kept apart so
  // a display change can convert it again.
  dip: Rectangle
  rect: Rectangle
  activate: boolean
  // Takes the mouse only while Alt is held (a tooltip kept over the game):
  // otherwise clicks go through it to the game.
  altOnly: boolean
  inside?: boolean
}

const takes = (z: Zone, altDown: boolean) => z.activate && (!z.altOnly || altDown)

export class WokeHoverTracker {
  private zones = new Map<string, Zone[]>()
  // All zones in one array, rebuilt when zones change, so the mousemove
  // handler (hundreds of calls a second with a gaming mouse) allocates nothing.
  private flat: Zone[] = []
  private listening = false
  // Holding a button means moving or casting: don't catch the mouse then.
  private heldButtons = new Set<unknown>()
  // A left press that landed on the overlay (a pin's title, a slider) and is
  // still down. The hook reports no moves during a drag, so the only position
  // main knows is where the press was; zones the page sends as the dragged
  // thing moves would be checked against that stale point and let go of the
  // mouse mid-drag. Until the button comes up, the drag keeps the mouse.
  private overlayPress = false
  private mouseX: number | null = null
  private mouseY = 0
  // When the hook last reported the mouse, for the log: a hook Windows dropped
  // goes quiet, and the mouse then never leaves a zone.
  private lastHookAt = 0
  // Alt held, seen by the hook: only watched while an Alt-only zone exists.
  private altDown = false
  private watchingAlt = false
  // A held key repeats its keydown; a lost keyup (Win+L, a UAC prompt, a dropped
  // hook) would otherwise leave Alt "held" and the kept tooltip taking clicks.
  private altTimer: ReturnType<typeof setTimeout> | null = null

  constructor (
    private server: ServerEvents,
    private overlay: OverlayWindow
  ) {
    this.overlay.onGameActive = () => {
      if (this.listening && this.mouseX != null) this.update(this.mouseX, this.mouseY)
    }
    // For the overlay's failsafe, which reads the cursor itself (in DIP).
    this.overlay.isOverClickZone = (p) => this.flat.some(z => takes(z, this.altDown) && contains(z.dip, p.x, p.y))
    this.overlay.describeZones = () => this.describe()
    // A drag reports no moves. If the hook died mid-drag the button never
    // comes up for us, so a long hold stops counting.
    this.overlay.isButtonHeld = () => this.heldButtons.size > 0 && Date.now() - this.lastHookAt < MAX_HOLD_MS
    // A reloaded page registers its zones again; the old page's are gone. Kept,
    // they'd catch the mouse where nothing shows any more.
    this.overlay.onPageReload = () => {
      // Keep where the mouse is, so the new page's zones are checked against
      // it: a mouse resting on an icon across a reload is still on it.
      const { mouseX, mouseY } = this
      this.clear(false)
      this.mouseX = mouseX
      this.mouseY = mouseY
    }
    // The rescue hotkey: drop every zone, and have the page send its live ones.
    this.overlay.onRescue = () => {
      this.setAlt(false)
      this.clear(true)
      this.server.sendEventTo('broadcast', { name: 'MAIN->OVERLAY::woke-hover-resend', payload: undefined })
    }
    this.server.onEventAnyClient('OVERLAY->MAIN::woke-hover-zones', ({ owner, zones }) => {
      const prev = this.zones.get(owner) ?? []
      const converted: Zone[] = zones.map(z => {
        const dip = { x: z.x, y: z.y, width: z.width, height: z.height }
        return {
          id: z.id,
          activate: Boolean(z.activate),
          altOnly: Boolean(z.altOnly),
          dip,
          rect: toScreenRect(dip),
          inside: prev.find(p => p.id === z.id)?.inside ?? false
        }
      })
      for (const p of prev) {
        if (p.inside && !converted.some(z => z.id === p.id)) this.emit(p.id, false)
      }
      if (converted.length) this.zones.set(owner, converted)
      else this.zones.delete(owner)
      this.flat = [...this.zones.values()].flat()
      this.updateListening()
      // A zone can appear or vanish under a mouse that isn't moving.
      if (this.listening && this.mouseX != null) this.update(this.mouseX, this.mouseY)
      // A reloaded overlay reuses zone ids and starts out thinking the mouse is
      // elsewhere. The mouse won't enter again, so tell it.
      for (const zone of converted) {
        if (zone.inside) this.emit(zone.id, true)
      }
    })
    // The same zone is somewhere else in screen pixels after a scale change.
    const convertAgain = () => {
      for (const zone of this.flat) zone.rect = toScreenRect(zone.dip)
      if (this.listening && this.mouseX != null) this.update(this.mouseX, this.mouseY)
    }
    screen.on('display-metrics-changed', convertAgain)
    screen.on('display-added', convertAgain)
    screen.on('display-removed', convertAgain)
    // A button let go while the hook was down would keep the dock from ever
    // catching the mouse again.
    powerMonitor.on('resume', () => { this.heldButtons.clear(); this.overlayPress = false; this.setAlt(false) })
    powerMonitor.on('lock-screen', () => this.setAlt(false))
    // A button on a card opened something that needs the real overlay (settings).
    this.server.onEventAnyClient('OVERLAY->MAIN::woke-open-overlay', () => {
      this.overlay.assertOverlayActive()
    })
  }

  private clear (tellPage: boolean) {
    if (!this.zones.size) return
    if (tellPage) {
      for (const zone of this.flat) if (zone.inside) this.emit(zone.id, false)
    }
    this.zones.clear()
    this.flat = []
    this.updateListening()
  }

  private describe () {
    const zones = this.flat.filter(z => takes(z, this.altDown))
      .map(z => `${z.id}@${Math.round(z.dip.x)},${Math.round(z.dip.y)} ${Math.round(z.dip.width)}x${Math.round(z.dip.height)}${z.inside ? ' (inside)' : ''}`)
    const hook = !this.listening
      ? 'hook not watching'
      : this.lastHookAt ? `hook last saw the mouse ${((Date.now() - this.lastHookAt) / 1000).toFixed(1)} s ago` : 'hook saw no mouse yet'
    return `${zones.length} click zones [${zones.join('; ')}], ${hook}`
  }

  private updateListening () {
    const alt = this.flat.some(z => z.altOnly)
    if (alt && !this.watchingAlt) {
      uIOhook.addListener('keydown', this.handleKeyDown)
      uIOhook.addListener('keyup', this.handleKeyUp)
      this.watchingAlt = true
    } else if (!alt && this.watchingAlt) {
      uIOhook.removeListener('keydown', this.handleKeyDown)
      uIOhook.removeListener('keyup', this.handleKeyUp)
      this.watchingAlt = false
      this.setAlt(false)
    }
    const want = this.zones.size > 0
    if (want && !this.listening) {
      uIOhook.addListener('mousemove', this.handleMouseMove)
      uIOhook.addListener('mousedown', this.handleMouseDown)
      uIOhook.addListener('mouseup', this.handleMouseUp)
      this.listening = true
    } else if (!want && this.listening) {
      uIOhook.removeListener('mousemove', this.handleMouseMove)
      uIOhook.removeListener('mousedown', this.handleMouseDown)
      uIOhook.removeListener('mouseup', this.handleMouseUp)
      this.listening = false
      this.heldButtons.clear()
      this.overlayPress = false
      this.mouseX = null
      this.lastHookAt = 0
      this.overlay.giveMouse('no dock zones left')
      this.overlay.releaseCard('no dock zones left')
    }
  }

  private update (x: number, y: number) {
    this.mouseX = x
    this.mouseY = y
    let inActivateZone = false
    for (const zone of this.flat) {
      const inside = contains(zone.rect, x, y)
      if (inside !== zone.inside) {
        zone.inside = inside
        this.emit(zone.id, inside)
      }
      if (inside && takes(zone, this.altDown)) inActivateZone = true
    }

    if (!inActivateZone) {
      if (this.overlayPress && this.overlay.isButtonHeld()) return inActivateZone
      this.overlay.giveMouse()
      this.overlay.releaseCard()
    } else if (this.heldButtons.size === 0) {
      this.overlay.takeMouse()
    }
    return inActivateZone
  }

  private setAlt (down: boolean) {
    if (this.altTimer) clearTimeout(this.altTimer)
    this.altTimer = down ? setTimeout(() => this.setAlt(false), ALT_REPEAT_MS) : null
    if (down === this.altDown) return
    this.altDown = down
    // The page's keyword tooltips open with Alt, and the game has the keyboard.
    this.server.sendEventTo('broadcast', { name: 'MAIN->OVERLAY::woke-alt', payload: { down } })
    if (this.listening && this.mouseX != null) this.update(this.mouseX, this.mouseY)
  }

  private readonly handleKeyDown = (e: UiohookKeyboardEvent) => {
    if (e.keycode === UiohookKey.Alt || e.keycode === UiohookKey.AltRight) this.setAlt(true)
  }

  private readonly handleKeyUp = (e: UiohookKeyboardEvent) => {
    if (e.keycode === UiohookKey.Alt || e.keycode === UiohookKey.AltRight) this.setAlt(false)
  }

  private readonly handleMouseMove = (e: UiohookMouseEvent) => {
    this.lastHookAt = Date.now()
    this.update(e.x, e.y)
  }

  private readonly handleMouseUp = (e: UiohookMouseEvent) => {
    this.lastHookAt = Date.now()
    this.heldButtons.delete(e.button)
    if (e.button === LEFT_BUTTON) this.overlayPress = false
    this.update(e.x, e.y)
  }

  private readonly handleMouseDown = (e: UiohookMouseEvent) => {
    // Only if the mouse was already taken, or a card already has focus, did this
    // click reach the overlay.
    const reachedOverlay = this.overlay.isMouseTaken || this.overlay.isCardActive
    this.lastHookAt = Date.now()
    // Bring `inside` up to date first, so a click also counts as entering.
    const inActivateZone = this.update(e.x, e.y)
    this.heldButtons.add(e.button)
    if (e.button === LEFT_BUTTON) this.overlayPress = inActivateZone && (reachedOverlay || this.overlay.isInteractable)
    if (inActivateZone && reachedOverlay) this.overlay.assertCardActive()
    // A right click needs the mouse taken: otherwise the game got it too, and it
    // may be a skill on its way past.
    if (e.button === RIGHT_BUTTON && (reachedOverlay || this.overlay.isInteractable)) {
      for (const zone of this.flat) {
        if (zone.inside) this.server.sendEventTo('broadcast', { name: 'MAIN->OVERLAY::woke-hover-context', payload: { id: zone.id } })
      }
    }
    if (e.button !== LEFT_BUTTON) return
    for (const zone of this.flat) {
      if (zone.inside) {
        this.server.sendEventTo('broadcast', { name: 'MAIN->OVERLAY::woke-hover-click', payload: { id: zone.id, taken: reachedOverlay } })
      }
    }
  }

  private emit (id: string, inside: boolean) {
    this.server.sendEventTo('broadcast', { name: 'MAIN->OVERLAY::woke-hover', payload: { id, inside } })
  }
}

function toScreenRect (rect: Rectangle): Rectangle {
  // Same conversion as APT's WidgetAreaTracker: uiohook reports physical
  // pixels on Windows, CSS pixels elsewhere.
  if (process.platform === 'win32') {
    return screen.dipToScreenRect(null, {
      x: Math.round(rect.x),
      y: Math.round(rect.y),
      width: Math.round(rect.width),
      height: Math.round(rect.height)
    })
  }
  return rect
}

function contains (rect: Rectangle, x: number, y: number): boolean {
  return x >= rect.x && x <= rect.x + rect.width && y >= rect.y && y <= rect.y + rect.height
}
