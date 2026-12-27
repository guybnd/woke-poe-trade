// A tool's key pressed before its code has loaded: just after start, and with
// each cold start of the native app's page. The press waits here and is heard
// once the tool is mounted, instead of being lost. Ctrl + Space, the map check
// and Craft keep theirs themselves (index.ts).
import { Host } from '@/web/background/IPC'
import { AppConfig } from '@/web/Config'

/** Longer than the native app keeps one for a page that starts. */
const KEPT_MS = 20_000
const lazy = new Set<string>()
const loaded = new Set<string>()
let waits: Array<{ type: string, target: string, at: number, up: boolean }> = []
let overlay = false

/** The tool a key belongs to: "woke-challenges:12", "woke-regex:12:3". */
function typeOf (target: string): string | undefined {
  const id = /^[^:]+:(\d+)/.exec(target)?.[1]
  return id && AppConfig()?.widgets.find(w => w.wmId === Number(id))?.wmType
}

/** A tool whose code comes later. */
export function loadsLater (type: string) { lazy.add(type) }

export function listenEarly () {
  Host.onEvent('MAIN->CLIENT::widget-action', (e) => {
    const type = typeOf(e.target)
    if (!type || !lazy.has(type) || loaded.has(type)) return
    // Pressed again because nothing came: once, or it would open and shut.
    waits = waits.filter(w => w.target !== e.target)
    waits.push({ type, target: e.target, at: Date.now(), up: overlay })
  })
  // Back in the game: a window doesn't open over it any more. A key that never
  // brought the overlay up (a scan's) still counts.
  Host.onEvent('MAIN->OVERLAY::focus-change', (s) => {
    overlay = s.overlay
    if (overlay) for (const w of waits) w.up = true
    else waits = waits.filter(w => !w.up)
  })
}

/** Its code is there. Its window mounts first, which is when it listens. */
export function codeLoaded (type: string) {
  setTimeout(() => {
    if (loaded.has(type)) return
    loaded.add(type)
    const mine = waits.filter(w => w.type === type)
    waits = waits.filter(w => w.type !== type)
    for (const w of mine) if (Date.now() - w.at < KEPT_MS) Host.selfDispatch({ name: 'MAIN->CLIENT::widget-action', payload: { target: w.target } })
  })
}
