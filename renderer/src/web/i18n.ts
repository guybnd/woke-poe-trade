// The app's own words. They come from public/data/en/app_i18n.json: a tree of
// texts, found by a dotted path, with {0}, {1}... for what goes into them. One
// it lacks is its own path, so t('Some words') says that.
import { Fragment, h, shallowRef } from 'vue'
import type { FunctionalComponent, VNode } from 'vue'

export interface Messages { [key: string]: string | Messages }
type Translate = (key: string, list?: readonly unknown[]) => string

const texts = shallowRef<Messages>({})

function find (key: string): string | undefined {
  let at: string | Messages | undefined = texts.value
  for (const part of key.split('.')) {
    if (typeof at !== 'object' || !Object.hasOwn(at, part)) return undefined
    at = at[part]
  }
  return typeof at === 'string' ? at : undefined
}

const textOf = (key: string) => find(key) ?? key

/** The text at `key`, with `list` put in its places. */
export const t: Translate = (key, list = []) =>
  textOf(key).replace(/\{(\d+)\}/g, (_, n) => String(list[Number(n)] ?? ''))

/** Whether there is a text at `key`. */
export const te = (key: string) => find(key) !== undefined

const i18n = { t, te }
export const useI18n = () => i18n

/** The same, with ':key' for a key under `name`. */
export function useI18nNs (name: string): { t: Translate } {
  return { t: (key, list) => t(key.startsWith(':') ? `${name}.${key.slice(1)}` : key, list) }
}

/** The text at `keypath` with elements in its places: the slot's, in order. */
export const I18nT: FunctionalComponent<{ keypath: string, tag?: string }> = ({ keypath, tag }, { slots }) => {
  const parts: VNode[] = slots.default?.() ?? []
  // Every other piece of the split is a place's number.
  const children = textOf(keypath).split(/\{(\d+)\}/).map((piece, i) => i % 2 ? parts[Number(piece)] : piece)
  return tag ? h(tag, null, children) : h(Fragment, null, children)
}
I18nT.props = ['keypath', 'tag']

/** Puts the texts in place. */
export function setMessages (messages: Messages) { texts.value = messages }

export async function init () {
  const file = await fetch(`${import.meta.env.BASE_URL}data/en/app_i18n.json`)
  setMessages(await file.json())
}
