import { createApp, watch } from 'vue'
import App from './web/App.vue'
import * as I18n from './web/i18n'
import * as Data from './assets/data'
import { initConfig, AppConfig, onConfigTaken } from './web/Config'
import { Host } from './web/background/IPC'
import { perfMark, perfTimeAsync } from './web/woke/shared/perf'
import { captureRendererErrors, captureVueError } from './web/woke/app/report'
import { checkLiveDataNow, rescheduleLiveDataChecks, startLiveDataChecks, useDownloadedData } from './web/woke/app/live-data'
import { useLeagues } from './web/background/Leagues'
import { loadPersonal, tidyPersonal } from './web/woke/personal'
import { activeGame, loadGame } from './web/woke/game'
import { loadDrawMode } from './web/woke/ui/draw-mode'
import './web/woke/tab-bar/news-files'
import { swapPobGameFields, type GameFieldsWidget } from './web/woke/pob-builds/game-fields'
import { swapLootFilterGameFields, type LootGameFieldsWidget } from './web/woke/loot-filter/game-fields'
import { setSmallUnitPick } from './web/woke/ui/small-unit'
import { priceUnitFor } from './web/woke/ui/price-unit'
// woke: right-click on any price offers the unit switch.
import './web/woke/ui/price-unit-menu'

// woke: the first-run setup window loads this page with #setup. It needs no
// item data, so it opens quicker.
const isSetupWindow = window.location.hash === '#setup'

;(async function () {
  // woke: settings may have to save while loading (see initConfig), which needs
  // the connection first.
  await perfTimeAsync('Startup: connect to app', Host.init())
  // woke: personal-only features (personal.flag) join before anything mounts.
  await Promise.all([
    perfTimeAsync('Startup: load settings', initConfig()),
    // Net worth picks its PoE 2 window by the game, so the game comes first.
    loadGame(isSetupWindow).then(() => isSetupWindow ? undefined : loadPersonal()),
    loadDrawMode()
  ])
  tidyPersonal(AppConfig())
  // woke: PoB builds keeps its folder and per-build settings per game, on
  // this load and every config taken in later (another window, Settings).
  // woke: the loot filter keeps its file, edits and Loot tab settings per game too.
  onConfigTaken(config => {
    swapPobGameFields(config.widgets as unknown as GameFieldsWidget[], activeGame.value)
    swapLootFilterGameFields(config.widgets as unknown as LootGameFieldsWidget[], activeGame.value)
    // woke: the unit prices read in, this game's pick (ui/price-unit.ts).
    setSmallUnitPick(priceUnitFor(config, activeGame.value))
  })
  // woke: these two don't depend on each other, so load them side by side.
  const [i18nPlugin] = await Promise.all([
    perfTimeAsync('Startup: load translations', I18n.init(AppConfig().language)),
    isSetupWindow ? Promise.resolve() : perfTimeAsync('Startup: load item + stat data', Data.init(AppConfig().language))
  ])
  captureRendererErrors()
  if (!isSetupWindow) {
    await useDownloadedData(AppConfig().language)
    startLiveDataChecks(() => AppConfig().language, () => useLeagues().startedAt.value)
    watch(() => useLeagues().startedAt.value, () => { rescheduleLiveDataChecks() })
  }

  watch(() => AppConfig().language, async () => {
    if (!isSetupWindow) {
      await Data.loadForLang(AppConfig().language)
      await useDownloadedData(AppConfig().language)
      checkLiveDataNow()
    }
    await I18n.loadLang(AppConfig().language)
  })

  // woke: page-wide hooks (ui/page-hooks.ts): the mouse wheel steps number
  // boxes, and title hovers show in the app's card. Their own chunk, so
  // startup JS stays inside the budget.
  import('./web/woke/ui/page-hooks').catch(() => {})
  const app = createApp(App)
  app.config.errorHandler = captureVueError
  app.use(i18nPlugin).mount('#app')
  perfMark('App mounted')
})()
