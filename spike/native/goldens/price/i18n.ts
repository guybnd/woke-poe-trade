// vue-i18n with the app's English strings, for setup() called outside a window.
import fs from 'fs'
import path from 'path'
import { createI18n } from '../../../../renderer/node_modules/vue-i18n/dist/vue-i18n.node.mjs'

export * from '../../../../renderer/node_modules/vue-i18n/dist/vue-i18n.node.mjs'

const en = JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../../renderer/public/data/en/app_i18n.json'), 'utf-8'))
export const strings = createI18n({ legacy: false, locale: 'en', fallbackLocale: 'en', messages: { en } }).global
export const useI18n = () => strings
