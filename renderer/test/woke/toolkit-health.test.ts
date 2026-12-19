import { describe, expect, it } from 'vitest'
import { hasNewProblem, HOTKEY_PROBLEMS, problemSettingsPage } from '@/web/woke/dock/health'
import { pageByName } from '@/web/woke/settings/pages'

// The Toolkit card's lines open the page that fixes them (PoE 1 and PoE 2:
// the same keys; PoE 2's file check reports under client-log/game-settings).
describe('the Settings page a Toolkit problem opens', () => {
  it('sends hotkey problems to Hotkeys and missing game files to Game & league', () => {
    expect(problemSettingsPage(HOTKEY_PROBLEMS)).toBe('Hotkeys')
    expect(problemSettingsPage('client-log')).toBe('Game & league')
    expect(problemSettingsPage('game-settings')).toBe('Game & league')
  })

  it('leaves lines with no page unclickable', () => {
    expect(problemSettingsPage('pob-active-build')).toBeUndefined()
  })

  it('names real pages', () => {
    for (const key of [HOTKEY_PROBLEMS, 'client-log', 'game-settings']) {
      expect(pageByName(problemSettingsPage(key)!), key).toBeDefined()
    }
  })
})

// A new problem brings a dismissed Toolkit icon back (PoE 1 and PoE 2 share it).
describe('a new Toolkit problem', () => {
  it('counts as new once per key, start-up included', () => {
    const seen = new Set<string>()
    expect(hasNewProblem(seen, [HOTKEY_PROBLEMS])).toBe(true)
    expect(hasNewProblem(seen, [HOTKEY_PROBLEMS])).toBe(false)
    expect(hasNewProblem(seen, [HOTKEY_PROBLEMS, 'client-log'])).toBe(true)
    expect(hasNewProblem(seen, [])).toBe(false)
  })
})
