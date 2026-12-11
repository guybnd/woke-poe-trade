// The Campaign settings' personal notes in PoE 2 list 1.0's acts: Acts 1-6,
// no Early Access interludes (they offered Interlude 1-3 and no Acts 5 and 6).
import { describe, expect, it } from 'vitest'
import { POE2_NOTE_ACTS } from '@/web/woke/campaign/campaign-editor.vue'
import { CHAPTERS } from '@/web/woke/poe2/run-timer'
import { poe2ActLabel } from '@/web/woke/poe2/campaign'

describe('PoE 2 campaign act notes', () => {
  it('offer a note for each of 1.0\'s acts and no interludes', () => {
    expect(POE2_NOTE_ACTS).toEqual(CHAPTERS)
    expect(POE2_NOTE_ACTS.map(poe2ActLabel)).toEqual(['Act 1', 'Act 2', 'Act 3', 'Act 4', 'Act 5', 'Act 6'])
  })
})
