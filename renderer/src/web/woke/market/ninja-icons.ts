// Item art from poe.ninja for categories the game data has no art for yet
// (3.30 Viscera): public/data/league/ninja-icons.json, built by
// scripts/build-ninja-icons.mjs. Read only when such an item is on screen.
import { shallowRef } from 'vue'
import { liveJson } from '../app/live-json'

const PREFIX = 'https://web.poecdn.com/gen/image/'

// Types with art in the file; others never trigger a read.
export const NINJA_ICON_TYPES = new Set(['Viscera'])

const icons = shallowRef<Record<string, Record<string, string>> | null>(null)
// A failed read isn't retried on every redraw: only after new data arrives.
let failed = false
const file = liveJson<Record<string, Record<string, string>>>('league/ninja-icons.json', undefined, {
  orNull: true,
  use: data => { icons.value = data },
  failed: (e) => { failed = true; console.warn('[market] No poe.ninja art', e) },
  changed: () => { failed = false; icons.value = null }
})

function load (): void {
  if (!failed) file.load().catch(() => {})
}

// Reactive: undefined until the file is read, then the item's art if listed.
export function ninjaArt (type: string, name: string): string | undefined {
  if (!NINJA_ICON_TYPES.has(type)) return undefined
  if (!icons.value) { load(); return undefined }
  const path = icons.value[type]?.[name]
  return path ? PREFIX + path : undefined
}
