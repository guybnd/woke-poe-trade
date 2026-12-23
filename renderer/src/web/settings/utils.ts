// What the settings pages share. A page edits a draft of the settings, handed
// to it as `config`; a tool's page also gets its own widget as `configWidget`.
import { computed, type PropType } from 'vue'
import type { Config } from '@/web/Config'
import type { Widget } from '@/web/overlay/interfaces'

export function configProp<W = undefined> () {
  return {
    config: { type: Object as PropType<Config>, required: true as const },
    configWidget: { type: Object as PropType<W>, default: undefined as unknown as W }
  }
}

/** One setting, for v-model. `of` is asked each time: the draft can be replaced. */
export function configModelValue<T extends object, K extends keyof T> (of: () => T, key: K) {
  return computed<T[K]>({
    get: () => of()[key],
    set: (value) => { of()[key] = value }
  })
}

/** The same for one object, without a computed: a plain `.value` to read and write. */
export function _configModelValue<T extends object, K extends keyof T> (of: T, key: K) {
  return {
    get value (): T[K] { return of[key] },
    set value (value: T[K]) { of[key] = value }
  }
}

export function findWidget<W extends Widget> (type: string, config: Config) {
  return config.widgets.find(widget => widget.wmType === type) as W | undefined
}
