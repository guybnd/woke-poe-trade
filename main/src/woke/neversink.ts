// NeverSink's PoE 1 filter straight from GitHub (download and cache code in
// neversink-source.ts, shared with PoE 2), plus the game's own filter setting.
import { promises as fs } from 'fs'
import ini from 'ini'
import { neverSinkSource } from './neversink-source'

export { LEVELS, versionOf, compareVersions } from './neversink-source'

// Styles as NeverSink names their folders; '' is the default look.
export const STYLES = ['', 'ABYSS', 'ALLOY', 'AZURITE', 'COBALT', 'CRIMSON', 'ELDER', 'GAIA', 'LUNARIS', 'NECROS', 'PURPLE', 'TABULA RASA', 'VAAL', 'VELVET', 'WOW']

const source = neverSinkSource({
  repo: 'NeverSinkDev/NeverSink-Filter',
  fallbackRef: 'master',
  fileStem: "NeverSink's filter",
  styles: STYLES,
  cacheDir: 'neversink',
  changelogMark: v => `VERSION ${v}`,
  label: "NeverSink's filter"
})

export const latestNeverSink = source.latest
export const downloadNeverSink = source.download
export const readNeverSink = source.read
export const cachedNeverSink = source.cached
export const pruneNeverSink = source.prune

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
