// The app around the trade client: no network, the answer set by each case.
import { ref } from 'vue'

export const answer = { body: '{}', status: 200, asked: [] as string[], of: null as null | ((url: string) => { body: string, status: number }) }
export const league = ref<{ id: string, isPopular: boolean, realm: string } | undefined>()
const leagueId = ref<string | undefined>()
export function pickLeague (id: string) {
  league.value = { id, isPopular: true, realm: 'pc-ggg' }
  leagueId.value = id
}

export const ipc = {
  Host: {
    proxy: async (url: string) => {
      answer.asked.push(url)
      const a = answer.of ? answer.of(url) : answer
      return new Response(a.body, { status: a.status })
    }
  }
}
const app = { language: 'en', apiLatencySeconds: 2, accountName: '', widgets: [], woke: { off: [] } }
export const config = {
  AppConfig: () => app,
  poeWebApi: () => 'www.pathofexile.com',
  pushHostConfig: () => {},
  saveConfig: () => {},
  saveConfigQuietly: () => {},
  configReplaced: new Set(),
  beforeQuitSave: new Set(),
  onConfigTaken: () => {},
  updateConfig: () => {},
  rootFontPx: () => 16
}
export const leagues = { useLeagues: () => ({ selected: league, selectedId: leagueId, startedAt: ref(null) }) }
