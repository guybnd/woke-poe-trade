import { describe, expect, it, vi } from 'vitest'

// The game switch pulls the whole app in: only its active game is read here.
vi.mock('@/web/woke/game', () => ({ activeGame: { value: 'poe2' } }))
import { swapGameFields, swapPobGameFields } from '@/web/woke/pob-builds/game-fields'
import type { GameFieldsWidget } from '@/web/woke/pob-builds/game-fields'
import { withAttributes } from '@/web/woke/pob-builds/poe2/tree-view'
import type { TreeNode } from '@/web/woke/pob-builds/passive-tree'

const poe1Widget = (): GameFieldsWidget => ({
  wmType: 'woke-pob-builds',
  buildsDir: 'D:/PoB',
  pinned: ['a.xml'],
  activeBuild: 'a.xml',
  followChars: { Bob: 'a.xml' },
  myNotes: { 'a.xml': 'buy a 6-link' }
})

describe('PoB builds settings per game', () => {
  it('leaves a PoE 1 config as it is in PoE 1', () => {
    const w = poe1Widget()
    expect(swapGameFields(w, 'poe1')).toBe(false)
    expect(w).toEqual(poe1Widget())
  })

  it('starts PoE 2 fresh, keeps PoE 1 aside, and brings it back', () => {
    const w = poe1Widget()
    expect(swapGameFields(w, 'poe2')).toBe(true)
    expect(w.fieldsGame).toBe('poe2')
    expect(w.buildsDir).toBe('')
    expect(w.activeBuild).toBeNull()
    expect(w.pinned).toEqual([])
    expect(w.myNotes).toBeUndefined()
    // PoE 2 picks its own build.
    w.activeBuild = 'flame.xml'
    w.pinned = ['flame.xml']
    // Back in PoE 1: exactly what was there, and PoE 2's waits.
    expect(swapGameFields(w, 'poe1')).toBe(true)
    expect(w.fieldsGame).toBeUndefined()
    expect(w.activeBuild).toBe('a.xml')
    expect(w.myNotes).toEqual({ 'a.xml': 'buy a 6-link' })
    expect(w.byGame?.poe2?.activeBuild).toBe('flame.xml')
    expect(w.byGame?.poe1).toBeUndefined()
    // And PoE 2 again.
    swapGameFields(w, 'poe2')
    expect(w.activeBuild).toBe('flame.xml')
    expect(w.pinned).toEqual(['flame.xml'])
    expect(w.byGame?.poe1?.buildsDir).toBe('D:/PoB')
  })

  it('is a no-op once swapped (another window saving the swapped config)', () => {
    const w = poe1Widget()
    swapGameFields(w, 'poe2')
    const copy = JSON.parse(JSON.stringify(w))
    expect(swapGameFields(copy, 'poe2')).toBe(false)
  })

  it('only touches PoB builds widgets', () => {
    const other = { wmType: 'woke-campaign', activeBuild: 'x' } as unknown as GameFieldsWidget
    expect(swapPobGameFields([other, poe1Widget()], 'poe2')).toBe(true)
    expect(other.activeBuild).toBe('x')
  })
})

describe('PoE 2 tree', () => {
  const node: TreeNode = { id: 1, x: 0, y: 0, kind: 'small', name: 'Attribute', stats: ['+5 to any Attribute'], out: [], icon: '', group: 0, radius: 0, angle: 0 }
  it('reads "+5 to any Attribute" as the attribute PoB picked', () => {
    const nodeOf = withAttributes(id => id === 1 ? node : undefined, { 1: 'dex' })
    expect(nodeOf(1)?.stats).toEqual(['+5 to Dexterity'])
    expect(withAttributes(() => node, undefined)(1)?.stats).toEqual(['+5 to any Attribute'])
  })
})
