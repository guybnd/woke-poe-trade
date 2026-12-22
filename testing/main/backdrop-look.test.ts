// The overlay backdrop's look (Guy, 22 Dec): the Darken slider's strength sets
// how dark, the look sets where. Today's stored grey keeps working.
import { describe, expect, it } from 'vitest'
import { backdropPaint, backdropColour, NO_BACKDROP } from '../../renderer/src/web/woke/ui/see-through'

describe('backdropPaint', () => {
  it('draws nothing when the slider is at 0', () => {
    expect(backdropPaint(NO_BACKDROP, 'vignette')).toBe('none')
    expect(backdropPaint(NO_BACKDROP, 'dim')).toBe('none')
  })
  it('flat keeps the stored colour as it is', () => {
    expect(backdropPaint('rgba(129, 139, 149, 0.15)', 'flat')).toBe('rgba(129, 139, 149, 0.15)')
  })
  it('the vignette is clear in the middle and darker at the edges, by the slider', () => {
    const v = backdropPaint('rgba(129, 139, 149, 0.15)', 'vignette')
    expect(v).toMatch(/^radial-gradient\(/)
    expect(v).toContain('rgba(0, 0, 0, 0) 34%')
    expect(v).toContain('rgba(0, 0, 0, 0.615) 100%')
    // Stronger slider, darker edges, capped so the game never goes black.
    expect(backdropPaint(backdropColour(60), 'vignette')).toContain('rgba(0, 0, 0, 0.9) 100%')
  })
  it('soft dim is black, no grey cast', () => {
    expect(backdropPaint(backdropColour(20), 'dim')).toBe('rgba(0, 0, 0, 0.3)')
  })
})
