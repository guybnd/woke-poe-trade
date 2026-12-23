// PoE 2 lists only the tools that work there (web/woke/game.ts, WOKEPOET-730).
import { describe, it, expect, vi } from 'vitest'

const load = async () => {
  vi.resetModules()
  const modules = await import('@/web/woke/modules')
  const game = await import('@/web/woke/game')
  return { ...modules, ...game }
}

// Tools for panels only PoE 2 has.
const POE2_ONLY = ['runeshape-scan']

describe('tools in PoE 2', () => {
  it('each tool says which games it works in, PoE 1 when it says nothing', async () => {
    const m = await load()
    const { toolGames } = await import('@/web/woke/game-profile')
    for (const def of m.MODULES) {
      expect(def.games === undefined || def.games.length > 0).toBe(true)
      // PoE 2-only tools are named here, so one can't drop PoE 1 by mistake.
      if (POE2_ONLY.includes(def.id)) expect(toolGames(def)).toEqual(['poe2'])
      else expect(toolGames(def)).toContain('poe1')
    }
    const poe2 = m.MODULES.filter(def => toolGames(def).includes('poe2')).map(def => def.id)
    m.hideForGame('poe2')
    expect(m.MODULES.map(def => def.id)).toEqual(poe2)
  })

  it('leaves PoE 1 with every tool but the PoE 2-only ones', async () => {
    const m = await load()
    const { toolGames } = await import('@/web/woke/game-profile')
    const poe1 = m.MODULES.filter(def => toolGames(def).includes('poe1')).map(def => def.id)
    expect(m.MODULES.length - poe1.length).toBeGreaterThan(0)
    m.hideForGame('poe1')
    expect(m.MODULES.map(def => def.id)).toEqual(poe1)
    const config = { widgets: [{ wmType: 'woke-runeshape-scan' }], woke: { setupDone: true, off: [] } }
    expect(m.isModuleOn(config, 'runeshape-scan')).toBe(false)
    expect(m.isWidgetTypeOn(config, 'woke-runeshape-scan')).toBe(false)
    expect(m.isHiddenByGame('woke-runeshape-scan')).toBe(true)
    expect(m.isModuleOn(config, 'essence-scan')).toBe(true)
    // PoE 1's own tools stay.
    expect(m.isHiddenByGame('woke-essence-scan')).toBe(false)
  })

  it('lists only the PoE 2 tools, and their windows count as off', async () => {
    const m = await load()
    m.hideForGame('poe2')
    // Exactly the tools that list PoE 2 (each port adds 'poe2' to its games), so
    // a new port doesn't have to edit a list here.
    const ids = m.MODULES.map(x => x.id)
    expect(ids).toEqual(expect.arrayContaining(['apt-item-info', 'apt-price-check', 'campaign', 'death-recap', 'loot-filter', 'map-mods', 'market', 'pob-builds', 'regex-library', 'session-analytics', 'session-story', 'trade', 'trade-searches']))
    expect(m.MODULES.every(x => x.games?.includes('poe2'))).toBe(true)
    expect(ids).not.toContain('atlas')
    const config = { widgets: [{ wmType: 'woke-atlas-strategies' }], woke: { setupDone: true, off: [] } }
    expect(m.isWidgetTypeOn(config, 'woke-atlas-strategies')).toBe(false)
    expect(m.isWidgetTypeOn(config, 'woke-regex-library')).toBe(true)
    // Hidden tools are off for direct checks too (hotkeys, price check strips).
    expect(m.isModuleOn(config, 'map-mods')).toBe(true)
    expect(m.isModuleOn(config, 'atlas')).toBe(false)
    expect(m.isModuleOn(config, 'apt-item-info')).toBe(true)
    expect(m.isModuleOn(config, 'apt-price-check')).toBe(true)
  })

  it('keeps an opt-in tool that joins later off the list', async () => {
    const m = await load()
    m.hideForGame('poe2')
    m.addModule({ id: 'net-worth', name: 'Net worth', description: '', group: 'economy', widgetTypes: ['woke-net-worth'], icon: { fa: '' }, needs: [], optIn: true })
    expect(m.MODULES.some(x => x.id === 'net-worth')).toBe(false)
  })

  it('takes the other game\'s tools out of All tools, not even listed as off', async () => {
    const m = await load()
    expect(m.isHiddenByGame('woke-atlas-strategies')).toBe(false)
    m.hideForGame('poe2')
    expect(m.isHiddenByGame('woke-atlas-strategies')).toBe(true)
    expect(m.isHiddenByGame('woke-net-worth')).toBe(true)
    expect(m.isHiddenByGame('woke-regex-library')).toBe(false)
    // APT's own windows (stopwatch, images) work in either game.
    expect(m.isHiddenByGame('stopwatch')).toBe(false)
  })

  it('a fresh config starts with every tool on, in either game', async () => {
    for (const game of ['poe1', 'poe2'] as const) {
      const m = await load()
      m.hideForGame(game)
      expect(m.ensureWokeConfig({ widgets: [] }).woke.off).toEqual([])
    }
  })

  it('a preset picked in PoE 2 keeps PoE 1 tools that were off', async () => {
    const m = await load()
    m.hideForGame('poe2')
    const config = { widgets: [], woke: { setupDone: true, off: ['atlas', 'apt-item-info'] } }
    m.applyPreset(config, { id: 'everything', label: 'Everything', on: 'all' })
    expect(config.woke.off.sort()).toEqual(['apt-item-info', 'atlas'])
  })

  it("trying a preset, then Everything, leaves the other game's tools on", async () => {
    for (const game of ['poe1', 'poe2'] as const) {
      const m = await load()
      m.hideForGame(game)
      const config = m.ensureWokeConfig({ widgets: [] })
      for (const id of ['mapper', 'price-check-only', 'everything']) m.applyPreset(config, m.PRESETS.find(p => p.id === id)!)
      expect(config.woke.off, game).toEqual([])
    }
  })
})
