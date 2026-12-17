// Every right-click menu row gets an icon from its label when it names none
// (Guy's pick A, 2026-12-17), in the words the UI kit uses everywhere.
import { describe, it, expect } from 'vitest'
import { autoIcon, headingIcon } from '@/web/woke/ui/menu-icons'

describe('menu icons', () => {
  it('picks the house icons for the usual words', () => {
    expect(autoIcon('Remove')).toBe('fas fa-trash')
    expect(autoIcon('Rename')).toBe('fas fa-pen')
    expect(autoIcon('Move to folder')).toBe('fas fa-folder-open')
    expect(autoIcon('Duplicate')).toBe('far fa-clone')
    expect(autoIcon('Copy name')).toBe('fas fa-copy')
    expect(autoIcon('Stash search')).toBe('fas fa-box-archive')
  })

  it('reads the price check mod menu', () => {
    expect(autoIcon('Search only this')).toBe('fas fa-magnifying-glass')
    expect(autoIcon('My roll')).toBe('fas fa-crosshairs')
    expect(autoIcon('10% under')).toBe('fas fa-arrow-down')
    expect(autoIcon('10% over')).toBe('fas fa-arrow-up')
    expect(autoIcon('Next tier up')).toBe('fas fa-arrow-up')
    expect(autoIcon('All tiers…')).toBe('fas fa-layer-group')
    expect(autoIcon('Clear min and max')).toBe('fas fa-xmark')
    expect(autoIcon('Change to pseudo')).toBe('fas fa-right-left')
    expect(autoIcon('Show the mod behind it')).toBe('fas fa-code-branch')
    expect(autoIcon('Fractured only')).toBe('fas fa-gem')
  })

  it('never uses the ✓, which marks the chosen row', () => {
    for (const l of ['Always hide', 'Always show', 'Always', 'Tick it', 'Include', 'By price estimate']) expect(autoIcon(l)).not.toBe('fas fa-check')
    expect(autoIcon('Always hide')).toBe('fas fa-eye-slash')
    expect(autoIcon('Always show')).toBe('fas fa-eye')
  })

  it('falls back to a small dot, never a blank square', () => {
    expect(autoIcon('Zzz')).toContain('w-menu-dot')
  })

  it('gives headings an icon from their words', () => {
    expect(headingIcon('Min')).toBe('fas fa-sliders')
    expect(headingIcon('Next price checks, tick this mod')).toBe('fas fa-rotate-right')
    expect(headingIcon('Something else')).toBeUndefined()
  })
})
