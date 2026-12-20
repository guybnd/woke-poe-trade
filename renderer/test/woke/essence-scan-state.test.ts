// The essence scan's state line (Guy's pick ess-off A): one light and one word.
import { describe, expect, it } from 'vitest'
import { scanState } from '@/web/woke/essence-scan/scan-state'

describe('essence scan state', () => {
  it('is Off, Scanning or Paused, with the matching light', () => {
    expect(scanState(false, false)).toEqual({ word: 'Off', led: 'off' })
    expect(scanState(true, false)).toEqual({ word: 'Scanning', led: 'on' })
    // Paused for the map scan wins over running: main still counts it as running.
    expect(scanState(true, true)).toEqual({ word: 'Paused', led: 'warn' })
    expect(scanState(false, true)).toEqual({ word: 'Paused', led: 'warn' })
  })
})
