import { defineAsyncComponent } from 'vue'
import type { Component } from 'vue'
import { pushHostConfig, saveFilledIn } from '@/web/Config'
import type { WidgetSpec } from '@/web/overlay/interfaces'

export type WidgetComponent = Component & { widget: WidgetSpec }

// Each widget's code loads the first time one of its type is mounted. The
// overlay mounts only widgets of switched-on modules, so a tool that's off
// never loads. The spec stays at hand for the registry and config defaults.
export function lazyWidget (spec: WidgetSpec, load: () => Promise<{ default: Component }>): WidgetComponent {
  return Object.assign(defineAsyncComponent(() => load().then(m => { hostConfigAfterMount(); return m })), { widget: spec })
}

// A widget fills in config defaults (its hotkeys among them) when it mounts.
// The overlay sends main its hotkeys once at start, before a lazy widget is
// in; so send them again just after one mounts. Several at once send once.
let hostConfigQueued = false
// The settings with the defaults are saved once, when the tools of the start are in.
let settled: ReturnType<typeof setTimeout> | null = null
let hasSettled = false
function hostConfigAfterMount () {
  if (!hasSettled) {
    if (settled) clearTimeout(settled)
    settled = setTimeout(() => { hasSettled = true; saveFilledIn() }, 1000)
  }
  if (hostConfigQueued) return
  hostConfigQueued = true
  setTimeout(() => {
    hostConfigQueued = false
    pushHostConfig()
  }, 50)
}
