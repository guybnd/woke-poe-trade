// Moving or renaming a trade search folder takes PoB builds' Trades tab links
// with it, in PoE 2 as in PoE 1, and never touches the other game's links.
// Before, PoE 2 skipped this (PoB builds was PoE 1 only then), so a PoE 2
// build's Trades tab lost its folder after a rename.
import { describe, it, expect } from 'vitest'
import { moveBuildFolderLinks } from '@/web/woke/trade-searches/build-links'
import { swapPobGameFields } from '@/web/woke/pob-builds/game-fields'
import type { GameFieldsWidget } from '@/web/woke/pob-builds/game-fields'

const pob = (): GameFieldsWidget & { tradeFolders?: Record<string, string> } => ({
  wmType: 'woke-pob-builds',
  tradeFolders: { 'Mirage/RF.xml': 'Builds/RF' },
  byGame: { poe2: { tradeFolders: { 'Monk/Invoker.xml': 'Builds/Monk', 'Bow.xml': 'Bows' } } }
})

describe('trade search folders and PoB build links', () => {
  it('PoE 2: a moved folder moves the PoE 2 build links, PoE 1\'s stay', () => {
    const w = pob()
    swapPobGameFields([w], 'poe2')
    moveBuildFolderLinks([w], 'Builds', 'Leagues/Builds')
    expect(w.tradeFolders).toEqual({ 'Monk/Invoker.xml': 'Leagues/Builds/Monk', 'Bow.xml': 'Bows' })
    expect(w.byGame?.poe1?.tradeFolders).toEqual({ 'Mirage/RF.xml': 'Builds/RF' })
  })

  it('PoE 1: as before, PoE 2\'s links stay', () => {
    const w = pob()
    moveBuildFolderLinks([w, { wmType: 'woke-trade-searches' }], 'Builds/RF', 'Builds/Righteous Fire')
    expect(w.tradeFolders).toEqual({ 'Mirage/RF.xml': 'Builds/Righteous Fire' })
    expect(w.byGame?.poe2?.tradeFolders).toEqual({ 'Monk/Invoker.xml': 'Builds/Monk', 'Bow.xml': 'Bows' })
  })
})
