// What's left of NeverSink's PoE 1 filter in the app (retired for good,
// WOKEPOET-764): the strictness level names and version helpers the PoE 2
// filter shares, and what the game says about the filter it loaded.
import { promises as fs } from 'fs'
import ini from 'ini'

export const LEVELS = ['0-SOFT', '1-REGULAR', '2-SEMI-STRICT', '3-STRICT', '4-VERY-STRICT', '5-UBER-STRICT', '6-UBER-PLUS-STRICT']

export function versionOf (text: string): string | null {
  return /^#\s*VERSION:\s*(\S+)/m.exec(text.slice(0, 4096))?.[1] ?? null
}

export function compareVersions (a: string, b: string): number {
  return a.localeCompare(b, 'en', { numeric: true, sensitivity: 'base' })
}

// item_filter_loaded_successfully holds the name of the filter that loaded,
// not true or false (older games wrote true/false).
export function filterLoaded (raw: unknown, name: string | null): boolean | null {
  if (raw == null) return null
  const value = String(raw)
  if (value === 'true') return true
  // The game may write the name with or without ".filter", in another case.
  const stem = (s: string) => s.replace(/\.filter$/i, '').toLowerCase()
  return name != null && value !== '' && stem(value) === stem(name)
}

// What the game itself has selected, from production_Config.ini: the filter
// name and whether it loaded (false when the game rejected the file).
export async function gameFilterSetting (configPath: string | null): Promise<{ name: string | null, loaded: boolean | null }> {
  if (!configPath) return { name: null, loaded: null }
  try {
    const parsed = ini.parse((await fs.readFile(configPath, 'utf8')).trimStart())
    const ui = parsed.UI ?? {}
    const name = typeof ui.item_filter === 'string' && ui.item_filter ? ui.item_filter : null
    const raw = ui.item_filter_loaded_successfully
    return { name, loaded: filterLoaded(raw, name) }
  } catch {
    return { name: null, loaded: null }
  }
}
