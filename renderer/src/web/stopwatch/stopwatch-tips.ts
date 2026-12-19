// The Stopwatch's two buttons and their themed hover tips (title-tip.ts):
// the action, the player's own hotkey as key caps (data-tip-keys) and the
// mouse gestures (data-tip-acts). No hotkey set: no key caps. Same in PoE 1
// and PoE 2.
export interface StopwatchButton {
  icon: string
  title: string
  keys: string | undefined
  acts: string
}

export function stopwatchButtons (isRunning: boolean, toggleKey: string | null | undefined, resetKey: string | null | undefined): { toggle: StopwatchButton, reset: StopwatchButton } {
  const verb = isRunning ? 'Pause' : 'Start'
  return {
    toggle: {
      icon: isRunning ? 'fas fa-pause' : 'fas fa-play',
      title: verb,
      keys: toggleKey || undefined,
      acts: `click:${verb}|right:Reset`
    },
    reset: {
      icon: 'fas fa-redo',
      title: 'Reset',
      keys: resetKey || undefined,
      acts: 'click:Reset'
    }
  }
}
