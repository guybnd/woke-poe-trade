// The page's own code for looks and small state, in today's real Electron.
import { nextTick } from 'vue'
import { uiSize } from '@/web/woke/ui/ui-size'
import { textScale } from '@/web/woke/ui/text-scale'
import { uiScale } from '@/web/woke/ui/scale'
import { density } from '@/web/woke/ui/density'
import { panelOpacity, panelSolidOnHover } from '@/web/woke/ui/panel-opacity'
import { APP_COLOR_PRESETS, DEFAULT_APP_COLORS, appColors } from '@/web/woke/ui/app-colors'
import { artGame, uiArt } from '@/web/woke/ui/ui-art'
import { useFold, useOneOpen } from '@/web/woke/ui/fold'
import { addPin, movePin, pins, pinScale, setPinOpacity } from '@/web/woke/pins/pins'
import { driverSeed } from '@/web/woke/price-insight/seed'
import { ninjaCardOpen } from '@/web/woke/price-insight/view'
import { groundOpen } from '@/web/woke/loot-filter/ground-open'
import { noteVersionLine, readSeen } from '@/web/woke/shared/game-version'

type Game = 'poe1' | 'poe2'
const see = (game: Game) => {
  artGame.value = game
  return JSON.parse(JSON.stringify({
    uiSize: uiSize.value, textScale: textScale.value, uiScale: uiScale.value, density: density.value, panelOpacity: panelOpacity.value, solid: panelSolidOnHover.value,
    colors: appColors.value, art: uiArt.value, pins: pins.value, pinScale: pinScale.value, seed: driverSeed.value, ninja: ninjaCardOpen.value, ground: groundOpen.value,
    seen: readSeen(game), folds: ['trade.history', 'stage:Dag 1 – é \u{1f600}'].map(k => useFold(k).value), one: useOneOpen('style').value
  }))
}
const dump = () => Object.fromEntries(Object.keys(localStorage).sort().map(k => [k, localStorage.getItem(k)]))

Object.assign(window, {
  look: {
    see,
    dump,
    async set (game: Game) {
      const two = game === 'poe2'
      artGame.value = game
      // The other game's art on this one: a pick, not the default.
      uiArt.value = two ? 'poe1' : 'poe2'
      uiSize.value = two ? 130 : 85
      textScale.value = two ? 110 : 90
      uiScale.value = two ? 120 : 80
      density.value = 'compact'
      panelOpacity.value = two ? 55 : 70
      panelSolidOnHover.value = false
      appColors.value = { ...DEFAULT_APP_COLORS, ...Object.values(APP_COLOR_PRESETS).at(-1) } as any
      addPin({ id: 'dock:market', kind: 'dock', title: two ? 'Märkte \u{1f600}' : 'Market', icon: 'fas fa-coins', data: { id: 'market' } })
      addPin({ id: 'dock:campaign', kind: 'dock', title: 'Campaign', icon: 'fas fa-flag', data: { id: 'campaign' }, at: { x: 40.5, y: 12.25 } })
      setPinOpacity('dock:market', 60)
      movePin('dock:market', { x: 7, y: 9 })
      pinScale.value = 75
      driverSeed.value = ['to Strength', two ? 'Spirit' : 'to Dexterity']
      ninjaCardOpen.value = true
      groundOpen.value = false
      useFold('trade.history').value = true
      useFold('stage:Dag 1 – é \u{1f600}').value = true
      useOneOpen<string>('style').value = 'two'
      noteVersionLine(`2025/01/01 [HTTP2] User agent: PoE ${two ? 'poe2_production/tags/0.5.5h' : 'release/tags/3.30.0e'} Windows x64`, 1700000000000, game)
      // Set as strings by windows too big to load here.
      localStorage.setItem('woke.settings.size', '{"w":900,"h":700}')
      localStorage.setItem('woke-loot-all-open', '0')
      // PoE 2's own days of prices, as background/poe2/ninja.ts keeps them.
      if (two) localStorage.setItem('woke.poe2.priceDays.Märkte \u{1f600}', '{"days":["2025-12-23","2025-12-24"],"prices":{"Made up":[1.5,null]}}')
      // Never to be brought over.
      localStorage.setItem('woke.panel-heights', '{"a":1}')
      localStorage.setItem('woke.lastLeaguePrices', '{"MADE-UP-OTHER":1}')
      localStorage.setItem('session-token', 'MADE-UP-SECRET')
      await nextTick()
    },
    // Enough changes for LevelDB to pack its files, more than once.
    async churn (rounds: number) {
      for (let i = 0; i < rounds; i++) {
        localStorage.setItem('woke.atlasTree', String(i) + 'abcdefgh'.repeat(40_000))
        localStorage.setItem(`woke.fold.passing-${i}`, '1')
        if (i > 3) localStorage.removeItem(`woke.fold.passing-${i - 3}`)
        uiSize.value = 70 + (i % 18) * 5
        await nextTick()
        await new Promise(resolve => setTimeout(resolve, 15))
      }
    },
    // What a player does later in the new app.
    async change () { appColors.value = null; uiSize.value = 100; await nextTick() }
  }
})
