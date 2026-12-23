// The app's own words in the player's language. They come from
// public/data/<lang>/app_i18n.json: a tree of texts, found by a dotted path,
// with {0}, {1}... for what goes into them. A text the language lacks reads in
// English; one English lacks too is its own path, so t('Some words') says that.
import { Fragment, h, nextTick, shallowRef } from 'vue'
import type { FunctionalComponent, VNode } from 'vue'

export interface Messages { [key: string]: string | Messages }
type Translate = (key: string, list?: readonly unknown[]) => string

const DEFAULT_LANG = 'en'
const lang = shallowRef(DEFAULT_LANG)
// English, plus the language in use.
const texts = shallowRef<Record<string, Messages>>({})

function find (key: string, inLang: string): string | undefined {
  let at: string | Messages | undefined = texts.value[inLang]
  for (const part of key.split('.')) {
    if (typeof at !== 'object' || !Object.hasOwn(at, part)) return undefined
    at = at[part]
  }
  return typeof at === 'string' ? at : undefined
}

const textOf = (key: string) => find(key, lang.value) ?? find(key, DEFAULT_LANG) ?? key

/** The text at `key`, with `list` put in its places. */
export const t: Translate = (key, list = []) =>
  textOf(key).replace(/\{(\d+)\}/g, (_, n) => String(list[Number(n)] ?? ''))

/** Whether a language (the one in use, by default) has a text of its own. */
export const te = (key: string, inLang = lang.value) => find(key, inLang) !== undefined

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

/** Puts a language's texts in place. */
export function setMessages (forLang: string, messages: Messages) {
  texts.value = { ...texts.value, [forLang]: messages }
}

async function fetchMessages (forLang: string) {
  const file = await fetch(`${import.meta.env.BASE_URL}data/${forLang}/app_i18n.json`)
  setMessages(forLang, await file.json())
}

export async function init (first: string) {
  await fetchMessages(DEFAULT_LANG)
  await loadLang(first)
}

export async function loadLang (next: string): Promise<void> {
  if (next !== DEFAULT_LANG) await fetchMessages(next)
  lang.value = next
  // The language left behind goes; English stays, for the texts others lack.
  const { [DEFAULT_LANG]: english, [next]: own } = texts.value
  texts.value = { [DEFAULT_LANG]: english, [next]: own }

  document.documentElement.lang = next

  await nextTick()
}
