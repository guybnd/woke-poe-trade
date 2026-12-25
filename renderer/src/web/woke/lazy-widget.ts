import { defineAsyncComponent } from 'vue'
import type { Component } from 'vue'
import { pushHostConfig, saveFilledIn } from '@/web/Config'
import type { WidgetSpec } from '@/web/overlay/interfaces'
import { captureVueError } from './app/report'
import { codeLoaded, loadsLater } from './early-keys'
import { codeIs } from './shared/empty-window'
import { inNativeApp } from './shared/native'

export type WidgetComponent = Component & { widget: WidgetSpec }

// Each widget's code loads the first time one of its type is mounted. The
// overlay mounts only widgets of switched-on modules, so a tool that's off
// never loads. The spec stays at hand for the registry and config defaults.
export function lazyWidget (spec: WidgetSpec, load: () => Promise<{ default: Component }>): WidgetComponent {
  // The browser keeps a file that failed as failed, whoever asks: only under
  // another address is it asked for again. Its error has the address.
  let file: string | undefined
  let nth = 0
  loadsLater(spec.type)
  return Object.assign(defineAsyncComponent({
    loader: async () => {
      codeIs(spec.type, 'on its way')
      const m = await (file ? import(/* @vite-ignore */ `${file}?again=${++nth}`) as ReturnType<typeof load> : load())
      codeIs(spec.type, 'there')
      hostConfigAfterMount()
      codeLoaded(spec.type)
      return m
    },
    // Vue keeps it as failed too, and the window would stay away until a restart.
    onError (err, retry, fail, times) {
      file ??= /https?:\/\/\S+\.js/.exec(String(err?.message))?.[0]
      if (times < TRIES) { setTimeout(retry, RETRY_MS * times); return }
      codeIs(spec.type, `failed ${times} times: ${err.message}`, retry)
      captureVueError(err, null, `loading ${spec.type}`)
      // In the native app it can be asked for again (empty-window.ts).
      if (!inNativeApp()) fail()
    }
  }), { widget: spec })
}
const TRIES = 3
const RETRY_MS = 300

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
