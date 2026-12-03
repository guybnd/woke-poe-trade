// The same keys in every table (ui/table-keys, WOKEPOET-917): what a key does,
// where the selection and the time window go, and which table it is for.
import { describe, expect, it } from 'vitest'
import { matchesQuery, pickTable, stepOption, stepRow, tableKeyAction } from '@/web/woke/ui/table-keys'

const key = (k: string, mods: { ctrl?: boolean, shift?: boolean, meta?: boolean, alt?: boolean, prevented?: boolean } = {}) => ({
  key: k, ctrlKey: !!mods.ctrl, metaKey: !!mods.meta, shiftKey: !!mods.shift, altKey: !!mods.alt, defaultPrevented: !!mods.prevented
})

describe('tableKeyAction', () => {
  it('reads /, the arrows, Enter and Shift + ← →', () => {
    expect(tableKeyAction(key('/'), false)).toBe('search')
    expect(tableKeyAction(key('ArrowDown'), false)).toBe('down')
    expect(tableKeyAction(key('ArrowUp'), false)).toBe('up')
    expect(tableKeyAction(key('Enter'), false)).toBe('open')
    expect(tableKeyAction(key('ArrowLeft', { shift: true }), false)).toBe('earlier')
    expect(tableKeyAction(key('ArrowRight', { shift: true }), false)).toBe('later')
  })
  it('/ with Shift (German, French, Nordic layouts) still searches', () => {
    expect(tableKeyAction(key('/', { shift: true }), false)).toBe('search')
    expect(tableKeyAction(key('/', { shift: true }), true)).toBeNull()
  })
  it('leaves plain ← →, Shift + ↑ ↓ and other keys alone', () => {
    expect(tableKeyAction(key('ArrowLeft'), false)).toBeNull()
    expect(tableKeyAction(key('ArrowRight'), false)).toBeNull()
    expect(tableKeyAction(key('ArrowDown', { shift: true }), false)).toBeNull()
    expect(tableKeyAction(key('a'), false)).toBeNull()
    expect(tableKeyAction(key('Escape'), false)).toBeNull()
  })
  it('never takes a key with Ctrl, Alt or Meta, or one a row already used', () => {
    expect(tableKeyAction(key('/', { ctrl: true }), false)).toBeNull()
    expect(tableKeyAction(key('ArrowDown', { alt: true }), false)).toBeNull()
    expect(tableKeyAction(key('ArrowLeft', { shift: true, ctrl: true }), false)).toBeNull()
    expect(tableKeyAction(key('ArrowDown', { meta: true }), false)).toBeNull()
    expect(tableKeyAction(key('Enter', { prevented: true }), false)).toBeNull()
  })
  it('in a text field: only Esc (leave) and ↓ (to the first row)', () => {
    expect(tableKeyAction(key('/'), true)).toBeNull()
    expect(tableKeyAction(key('ArrowUp'), true)).toBeNull()
    expect(tableKeyAction(key('Enter'), true)).toBeNull()
    expect(tableKeyAction(key('ArrowLeft', { shift: true }), true)).toBeNull()
    expect(tableKeyAction(key('Escape'), true)).toBe('leave')
    expect(tableKeyAction(key('ArrowDown'), true)).toBe('first')
  })
})

describe('stepRow', () => {
  it('starts at the top from no selection', () => {
    expect(stepRow(-1, 5, 1)).toBe(0)
    expect(stepRow(-1, 5, -1)).toBe(0)
  })
  it('moves one row and stops at the ends', () => {
    expect(stepRow(0, 5, 1)).toBe(1)
    expect(stepRow(4, 5, 1)).toBe(4)
    expect(stepRow(2, 5, -1)).toBe(1)
    expect(stepRow(0, 5, -1)).toBe(0)
  })
  it('a list that shrank under the selection starts again', () => {
    expect(stepRow(7, 3, 1)).toBe(0)
  })
  it('no rows: nothing', () => {
    expect(stepRow(0, 0, 1)).toBe(-1)
  })
})

describe('stepOption', () => {
  // Market's Prices: 3h 12h 1d 3d 7d; Net worth's chart: 3h 24h 7d League.
  it('steps one option and does not wrap', () => {
    expect(stepOption(4, 5, 1)).toBe(-1)
    expect(stepOption(4, 5, -1)).toBe(3)
    expect(stepOption(0, 4, -1)).toBe(-1)
    expect(stepOption(0, 4, 1)).toBe(1)
  })
  it('no option picked: nothing', () => {
    expect(stepOption(-1, 4, 1)).toBe(-1)
  })
})

describe('pickTable', () => {
  // A stand-in element: holds the names given.
  const el = (name: string, holds: string[] = []) => ({
    name,
    contains (n: unknown) {
      const id = typeof n === 'object' && n ? (n as { name: string }).name : n as string
      return id === name || holds.includes(id)
    }
  })
  const market = el('market', ['row', 'inner', 'innerRow'])
  const inner = el('inner', ['innerRow'])
  const sales = el('sales', ['saleRow'])
  const on = () => true

  it('the table holding the focus', () => {
    expect(pickTable('saleRow' as unknown as Node, false, [market, sales], null, on)).toBe(sales)
    expect(pickTable('row' as unknown as Node, false, [market, sales], sales, on)).toBe(market)
  })
  it('the innermost of nested tables', () => {
    expect(pickTable('innerRow' as unknown as Node, false, [market, inner], null, on)).toBe(inner)
  })
  it('focus in a control outside every table: none', () => {
    expect(pickTable('settings' as unknown as Node, false, [market, sales], market, on)).toBeNull()
  })
  it('focus nowhere: only the table the last click was in', () => {
    expect(pickTable(null, true, [market, sales], sales, on)).toBe(sales)
    // At startup, or after a click in another window (Loot filter's blank
    // space): no table, even when only one is on screen.
    expect(pickTable(null, true, [market, sales], null, on)).toBeNull()
    expect(pickTable(null, true, [market], null, on)).toBeNull()
    // The last clicked one was hidden since: none.
    expect(pickTable(null, true, [market, sales], sales, t => t === market)).toBeNull()
  })
})

describe('matchesQuery', () => {
  // A PoE 1 and a PoE 2 listing name, as the Listed table shows them.
  it('every word, any case, anywhere in the name', () => {
    expect(matchesQuery('Mageblood Heavy Belt', 'mage belt')).toBe(true)
    expect(matchesQuery('Mageblood Heavy Belt', 'mage ring')).toBe(false)
    expect(matchesQuery('Astramentis Onyx Amulet', 'ONYX')).toBe(true)
    expect(matchesQuery('Astramentis Onyx Amulet', '  ')).toBe(true)
  })
})
