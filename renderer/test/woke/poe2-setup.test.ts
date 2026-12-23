// A PoE 2 start shows nothing PoE 1-specific in setup and Settings lists:
// presets and What's new lines follow the game (WOKEPOET-729 gap brief).
import { describe, it, expect, vi } from 'vitest'

describe('PoE 2 setup lists', () => {
  it('offers only presets made for the game', async () => {
    vi.resetModules()
    const { PRESETS } = await import('@/web/woke/modules')
    const { toolGames } = await import('@/web/woke/game-profile')
    const ids = (game: 'poe1' | 'poe2') => PRESETS.filter(p => toolGames(p).includes(game)).map(p => p.id)
    expect(ids('poe1')).toEqual(PRESETS.map(p => p.id))
    expect(ids('poe2')).toEqual(['everything', 'mapper', 'leveling', 'trader', 'price-check-only'])
  })

  it("keeps a PoE 2 preset to PoE 2's tools", async () => {
    vi.resetModules()
    const { MODULES, PRESETS, applyPreset, ensureWokeConfig } = await import('@/web/woke/modules')
    const { hideForGame } = await import('@/web/woke/game')
    hideForGame('poe2')
    const config = ensureWokeConfig({ widgets: [] as Array<{ wmType: string }> })
    applyPreset(config, PRESETS.find(p => p.id === 'leveling')!)
    const on = MODULES.filter(m => m.group !== 'apt' && !m.optIn && !config.woke.off.includes(m.id)).map(m => m.id)
    expect(on.sort()).toEqual(['campaign', 'megalo', 'pob-builds', 'regex-library', 'run-timer'])
  })

  it('marks the preset that is on, in either game', async () => {
    for (const game of ['poe1', 'poe2'] as const) {
      vi.resetModules()
      const { PRESETS, activePreset, applyPreset, ensureWokeConfig } = await import('@/web/woke/modules')
      const { hideForGame } = await import('@/web/woke/game')
      hideForGame(game)
      const config = ensureWokeConfig({ widgets: [] as Array<{ wmType: string }> })
      expect(activePreset(config.woke.off, PRESETS)?.id).toBe('everything')
      for (const p of PRESETS) {
        applyPreset(config, p)
        expect(activePreset(config.woke.off, PRESETS)?.id, `${game} ${p.id}`).toBe(p.id)
      }
      config.woke.off = ['market']
      expect(activePreset(config.woke.off, PRESETS)).toBeUndefined()
    }
  })

  it("sets up the game picked, not the one the app runs for", async () => {
    const { setupGame } = await import('@/web/woke/game')
    expect(setupGame('poe1', 'poe2', '')).toBe('poe2')
    expect(setupGame('poe2', 'poe1', '?setup-game=poe2')).toBe('poe1')
    expect(setupGame('poe1', 'auto', '')).toBe('poe1')
    expect(setupGame('poe1', 'auto', '?setup-game=poe2&setup-step=tools')).toBe('poe2')
    expect(setupGame('poe2', 'auto', '?setup-game=x')).toBe('poe2')
  })

  it('follows a character per game', async () => {
    const { followChar, setFollowChar } = await import('@/web/woke/campaign/follow-char')
    const w = { charName: 'PoeOneGuy' }
    expect(followChar(w, 'poe1')).toBe('PoeOneGuy')
    expect(followChar(w, 'poe2')).toBe('')
    setFollowChar(w, 'PoeTwoGal', 'poe2')
    expect(w).toEqual({ charName: 'PoeOneGuy', charNamePoe2: 'PoeTwoGal' })
  })

  it("tells PoE 2 only the What's new lines made for it", async () => {
    vi.resetModules()
    const news = await import('@/web/woke/tab-bar/news')
    const line = { id: 'x', wmType: 'price-check', name: 'Price check', note: 'New: x', since: '1.330.25' }
    expect(news.newsInGame(line, 'poe1')).toBe(true)
    expect(news.newsInGame(line, 'poe2')).toBe(false)
    expect(news.newsInGame({ ...line, games: ['poe1', 'poe2'] }, 'poe2')).toBe(true)
    // liveNews follows this start's game.
    const before = news.liveNews('0.0.0-test').length
    news.setNewsGame('poe2')
    expect(news.liveNews('0.0.0-test').length).toBe(news.NEWS.filter(n => n.games?.includes('poe2')).length)
    news.setNewsGame('poe1')
    expect(news.liveNews('0.0.0-test').length).toBe(before)
  })

  it("tells toolkit health when PoE 2's files aren't found", async () => {
    const { gameFileProblems } = await import('@/web/woke/poe2/game-files')
    const all = { log: 'C:/PoE2/logs/Client.txt', config: 'C:/Docs/poe2_production_Config.ini' }
    expect(gameFileProblems(all, true)).toEqual({ log: null, config: null })
    const none = gameFileProblems({ log: null, config: null }, true)
    expect(none.log).toMatch(/^Path of Exile 2's Client\.txt isn't found yet.*Game & league\.$/)
    expect(none.config).toContain('poe2_production_Config.ini')
    // No tool reads the log: its absence is no problem.
    expect(gameFileProblems({ log: null, config: all.config }, false).log).toBeNull()
  })

  it('names the PoE 2 settings file and folder', async () => {
    const { GAME_PROFILES } = await import('@/web/woke/game-profile')
    expect(GAME_PROFILES.poe1.configFile).toBe('production_Config.ini')
    expect(GAME_PROFILES.poe2.configFile).toBe('poe2_production_Config.ini')
    expect(GAME_PROFILES.poe2.folder).toBe('Path of Exile 2')
  })
})
