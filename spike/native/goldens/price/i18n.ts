// The app's own translator with its English strings loaded, for setup() called outside a window.
import fs from 'fs'
import path from 'path'
import { setMessages, useI18n } from '../../../../renderer/src/web/i18n'

export * from '../../../../renderer/src/web/i18n'

setMessages(JSON.parse(fs.readFileSync(path.resolve(__dirname, '../../../../renderer/public/data/en/app_i18n.json'), 'utf-8')))
export const strings = useI18n()
