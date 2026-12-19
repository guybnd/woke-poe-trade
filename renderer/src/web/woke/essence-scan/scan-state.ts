// The essence scan's state as the dock card and the Start / Stop button show
// it (Guy's pick ess-off A, 2026-12-20): one light and one word.
export type ScanLed = 'off' | 'on' | 'warn'

export function scanState (running: boolean, paused: boolean): { word: 'Off' | 'Scanning' | 'Paused', led: ScanLed } {
  // Paused for the map scan: main still counts it as running.
  if (paused) return { word: 'Paused', led: 'warn' }
  return running ? { word: 'Scanning', led: 'on' } : { word: 'Off', led: 'off' }
}
