// Tables that need more than their type: added as the port reaches them.
import { loadGameData } from '../../../../renderer/test/helpers/game-data'

export async function useLootGame () {
  await loadGameData()
  return { more: (_t: Record<string, any>): Array<[string, string, any, string?]> => [] }
}
