// A setting row's "changed" mark: the default and how to go back to it
// (WSettingRow's `reset`, settings polish pick A). null while at the default.
export interface RowReset {
  // The default, as the row shows it.
  text: string
  apply: () => void
}

export const onOffText = (v: boolean) => v ? 'On' : 'Off'

export function resetTo<T> (now: T, def: T, set: (v: T) => void, fmt: (v: T) => string = String): RowReset | null {
  return now === def ? null : { text: fmt(def), apply: () => set(def) }
}
