// PoE 1's league answers in Ctrl+Space: Betrayal, Viscera, Valdo maps, quest
// items, and tonight's session.
import { shallowRef } from 'vue'
import { isPoe2Data } from '@/assets/data'
import { AppConfig } from '@/web/Config'
import { onSharedDataChange } from '@/web/woke/app/live-data'
import { isModuleOn } from '../../modules'
import { MECHANICS_TYPE } from '../../mechanics/widget'
import type { MechanicsWidget } from '../../mechanics/widget'
import { loadQuestItems, questItemLookup, questTables } from '../../quest-items/quest-items'
import { loadViscera } from '../../wickerman/viscera'
import type { VisceraTable } from '../../wickerman/viscera'
import { betrayalLookup } from '../lookups/betrayal'
import { valdoLookup } from '../lookups/valdo'
import { visceraLookup } from '../lookups/viscera'
import type { SearchProvider } from '../provider'
import { loadSession, sessionLookup } from '../session'
import { knownItem } from './cards'

const english = () => AppConfig().language === 'en'

// With the slots you edited in League mechanics.
export const betrayal: SearchProvider = {
  id: 'betrayal',
  lookup: () => betrayalLookup(() => (AppConfig<MechanicsWidget>(MECHANICS_TYPE)?.betrayalOverrides ?? {}))
}

// 3.30 Wickerman module: Viscera facts, a data file read on open while it's on.
const table = shallowRef<VisceraTable | null>(null)
onSharedDataChange(() => { table.value = null })
export const visceraTable = () => isModuleOn(AppConfig(), 'wickerman') ? table.value : null
export const viscera: SearchProvider = {
  id: 'viscera',
  lookup: () => visceraLookup(visceraTable()),
  open: () => {
    if (table.value || !isModuleOn(AppConfig(), 'wickerman')) return
    loadViscera().then(t => { table.value = t }).catch(() => {})
  }
}

export const valdo: SearchProvider = { id: 'valdo', lookup: () => valdoLookup(name => english() && knownItem('UNIQUE', name)) }

// What each does and where it drops. English only: the names are English.
export const questItems: SearchProvider = {
  id: 'quest-items',
  lookup: () => questItemLookup(english() ? questTables.poe1.value : null),
  open: () => {
    if (!questTables.poe1.value && !isPoe2Data() && english()) loadQuestItems('poe1').catch(() => {})
  }
}

export const session: SearchProvider = { id: 'session', lookup: sessionLookup, open: loadSession }
