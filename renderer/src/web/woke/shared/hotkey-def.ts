// What one tool hotkey is. The tools' own are in hotkey-defs.ts (Net worth's in
// net-worth/widget.ts: it loads only with the stash reader). Registering
// (shortcuts.ts) and Settings (settings/hotkey-fields.ts) both read them.
// Kept free of imports that run: startup code and Config.ts reach this file.
import type { ShortcutAction } from '@ipc/types'
import type { Widget } from '@/web/overlay/widgets'
import type { Game } from '../game-profile'

export interface HotkeyDef<W extends Widget = Widget> {
  // The window's setting that holds the key.
  prop: keyof W & string
  // Its name in Settings.
  label: string
  // The games that have it, when its window works in both. Left out: every
  // game the window works in.
  games?: Game[]
  // It does something now: while false it isn't registered.
  when?: (w: W) => boolean
  // Settings marks the key as free too while `when` is false.
  freeUnlessWhen?: boolean
  action: (w: W) => ShortcutAction['action']
  keepModKeys?: true
  // Its name in Ctrl + Space, for one that can be run from there. Read by
  // Ctrl + Space once it moves over (search/rows/commands.ts still keeps its own list).
  command?: string
  // It opens the tool's own window: the tab bar shows it on the tool's tab.
  opensWindow?: boolean
  // Starts or steers a screen scan (listed on Settings › Screen reading).
  scan?: boolean
}

export interface ToolHotkeys {
  // Settings page that owns them.
  page: string
  keys: HotkeyDef[]
}

export function toolHotkeys<W extends Widget> (page: string, keys: Array<HotkeyDef<W>>): ToolHotkeys {
  return { page, keys: keys as unknown as HotkeyDef[] }
}

export function hotkeyOf (def: HotkeyDef, w: Widget): string | null {
  return (w as unknown as Record<string, string | null | undefined>)[def.prop] ?? null
}

// The keys a window has in this game.
export function hotkeysHere (keys: HotkeyDef[], game: Game): HotkeyDef[] {
  return keys.filter(d => !d.games || d.games.includes(game))
}

export function hotkeyShortcuts (keys: HotkeyDef[], w: Widget, game: Game): ShortcutAction[] {
  const out: ShortcutAction[] = []
  for (const d of hotkeysHere(keys, game)) {
    const shortcut = hotkeyOf(d, w)
    if (!shortcut || (d.when && !d.when(w))) continue
    out.push({ shortcut, ...(d.keepModKeys && { keepModKeys: true }), action: d.action(w) })
  }
  return out
}
