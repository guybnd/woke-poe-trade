// Problems shown on the toolkit health icon, which appears only while
// something is wrong. Modules report a line under their own key and clear it
// (null) when it's fixed.
import { shallowReactive } from 'vue'

export const healthProblems = shallowReactive(new Map<string, string>())

export function reportProblem (key: string, text: string | null) {
  if (text) {
    if (healthProblems.get(key) !== text) healthProblems.set(key, text)
  } else if (healthProblems.has(key)) {
    healthProblems.delete(key)
  }
}

// Client.txt couldn't be found: one line, whoever noticed (the campaign guide,
// PoE 2's file check in poe2/game-health.ts), so they share the 'client-log' key.
export function clientLogMissing (game: { id: string, name: string }): string {
  return game.id === 'poe1'
    ? 'Client.txt not found, so the campaign tracker can\'t follow you. Set its path in Settings › Game & league.'
    : `${game.name}'s Client.txt isn't found yet, so the tools that follow your zones and level-ups can't. Start the game, or set it in Settings › Game & league.`
}

// The Settings page that fixes a problem line, so a click on the line goes
// there. Lines with no page here (a PoB build to pick again) aren't clickable.
export const HOTKEY_PROBLEMS = 'hotkeys'
export function problemSettingsPage (key: string): string | undefined {
  if (key === HOTKEY_PROBLEMS) return 'Hotkeys'
  if (key === 'client-log' || key === 'game-settings') return 'Game & league'
  return undefined
}
