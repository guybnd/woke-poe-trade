// Toolkit health in PoE 1 where the native app follows the campaign, so no
// WidgetCampaign runs here to say that Client.txt isn't found. PoE 2 has its
// own check (poe2/game-health.ts). Its own chunk, loaded by game.ts.
import { AppConfig } from '@/web/Config'
import { clientLogMissing, reportProblem } from '../dock/health'
import { GAME_PROFILES } from '../game-profile'
import { isWidgetTypeOn } from '../modules'
import { hostRequest } from '../shared/host'
import { CAMPAIGN_TYPE } from './widget'

// The app looks for the log once it has its settings: give it time.
const FIRST_LOOK_MS = 30_000
const AGAIN_MS = 60_000

const follows = () => isWidgetTypeOn(AppConfig(), CAMPAIGN_TYPE) && AppConfig().widgets.some(w => w.wmType === CAMPAIGN_TYPE)

export function watchCampaignLog (): void {
  const look = async () => {
    try {
      const { log } = await hostRequest('game-files', null, 5000)
      reportProblem('client-log', follows() && !log ? clientLogMissing(GAME_PROFILES.poe1) : null)
    } catch {}
    // On and on: the guide can be placed, and a path set, at any time.
    setTimeout(look, AGAIN_MS)
  }
  setTimeout(look, FIRST_LOOK_MS)
}
