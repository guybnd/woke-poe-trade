import { clipboard, Clipboard, NativeImage } from 'electron'
import { watchClipboard } from '../../native/clipboard-watch'
import type { Logger } from '../RemoteLogger'

// woke: Windows says when something was copied, and the item is read then.
// This is for when it doesn't: without the addon, or with another program
// still holding the clipboard at that moment.
const POLL_DELAY = 24
const POLL_LIMIT = 500

// PoE must read clipboard within this timeframe,
// after that we restore clipboard.
// If game lagged for some reason, it will read
// wrong content (= restored clipboard, potentially containing password).
// woke: 120 → 250. The game does lag past 120 ms, and then it pastes your own
// text and presses Enter. This also spaces chat commands apart a little more.
const RESTORE_AFTER = 250

export class HostClipboard {
  private pollPromise?: Promise<string>
  // Looks for the item now, while one is waited for.
  private look?: () => void
  // Puts the player's own text back, soon after an item was read.
  private restoreNow?: () => void
  private elapsed = 0
  private shouldRestore = false

  private isRestored = true

  get isPolling () { return this.pollPromise != null }

  constructor (
    private logger: Logger
  ) {
    const refused = watchClipboard(() => { this.look?.() })
    if (refused) {
      this.logger.write(`info [ClipboardPoller] Looking for the item every ${POLL_DELAY} ms: ${refused}`)
    }
  }

  updateOptions (restoreClipboard: boolean) {
    this.shouldRestore = restoreClipboard
  }

  async readItemText (): Promise<string> {
    this.restoreNow?.()
    this.elapsed = 0
    if (this.pollPromise) {
      return await this.pollPromise
    }

    let textBefore = clipboard.readText()
    const imageBefore = this.shouldRestore && !textBefore ? keepImage() : null
    const restore = () => {
      if (imageBefore) clipboard.writeImage(imageBefore)
      else clipboard.writeText(textBefore)
    }
    if (isPoeItem(textBefore)) {
      textBefore = ''
      if (process.platform !== 'linux') {
        clipboard.writeText('')
      } else {
        // workaround KDE's "Prevent empty clipboard" feature
        // see https://github.com/SnosMe/awakened-poe-trade/issues/1790#issuecomment-4062830614
        clipboard.writeText(`__APT_FORCE_EMPTY_${Date.now()}`)
      }
    } else if (process.platform === 'linux') {
      // workaround bug in Proton 10+ https://github.com/SnosMe/awakened-poe-trade/issues/1846
      clipboard.writeText(`__APT_FORCE_EMPTY_${Date.now()}`)
    }

    this.pollPromise = new Promise((resolve, reject) => {
      let timer: NodeJS.Timeout
      const found = () => {
        const textAfter = clipboard.readText()
        if (!isPoeItem(textAfter) || isHalfCopied(textAfter)) return false
        clearTimeout(timer)
        this.look = undefined
        if (this.shouldRestore) this.restoreSoon(restore)
        this.pollPromise = undefined
        resolve(textAfter)
        return true
      }
      const poll = () => {
        if (!found()) {
          this.elapsed += POLL_DELAY
          if (this.elapsed < POLL_LIMIT) {
            timer = setTimeout(poll, POLL_DELAY)
          } else {
            this.look = undefined
            if (this.shouldRestore) {
              restore()
            }
            this.pollPromise = undefined

            this.logger.write('warn [ClipboardPoller] No item text found.')
            reject(new Error('Reading clipboard timed out'))
          }
        }
      }
      timer = setTimeout(poll, POLL_DELAY)
      this.look = found
    })

    return this.pollPromise
  }

  // Not at once: every program that watches the clipboard opens it right after
  // a copy, and Electron gives up quietly on a clipboard that stays taken. The
  // game may also be copying a second time, after two quick presses.
  private restoreSoon (restore: () => void) {
    const timer = setTimeout(() => { this.restoreNow?.() }, POLL_DELAY)
    this.restoreNow = () => {
      clearTimeout(timer)
      this.restoreNow = undefined
      restore()
    }
  }

  // when `shouldRestore` is false, this function continues
  // to work as a throttler for callback
  restoreShortly (cb: (clipboard: Clipboard) => void) {
    // Not only do we not overwrite the clipboard, but we don't exec callback.
    // This throttling helps against disconnects from "Too many actions".
    if (!this.isRestored) {
      return
    }

    this.restoreNow?.()
    this.isRestored = false
    const saved = clipboard.readText()
    const savedImage = this.shouldRestore && !saved ? keepImage() : null
    cb(clipboard)
    setTimeout(() => {
      if (this.shouldRestore) {
        if (savedImage) clipboard.writeImage(savedImage)
        else clipboard.writeText(saved)
      }
      this.isRestored = true
    }, RESTORE_AFTER)
  }
}

// woke: a screenshot on the clipboard used to be lost, as only text was kept.
function keepImage (): NativeImage | null {
  // Reading an image is slow; asking what's there isn't.
  if (!clipboard.availableFormats().some(f => f.startsWith('image/'))) return null
  const image = clipboard.readImage()
  return image.isEmpty() ? null : image
}

// A program can copy its text as 8-bit letters first and in full a moment later.
// Electron reads what's there, and gives each letter past ASCII as U+FF80 and up,
// which no item has ("Modifier ﾗ Life" for "Modifier — Life").
function isHalfCopied (text: string) {
  return /[\uFF80-\uFFFF]/.test(text)
}

function isPoeItem (text: string) {
  return LANGUAGE_DETECTOR.find(({ firstLine }) => text.startsWith(firstLine))
}

const LANGUAGE_DETECTOR = [{
  lang: 'en',
  firstLine: 'Item Class: '
}, {
  lang: 'ru',
  firstLine: 'Класс предмета: '
}, {
  lang: 'fr',
  firstLine: 'Classe d\'objet: '
}, {
  lang: 'de',
  firstLine: 'Gegenstandsklasse: '
}, {
  lang: 'pt',
  firstLine: 'Classe do Item: '
}, {
  lang: 'es',
  firstLine: 'Clase de objeto: '
}, {
  lang: 'th',
  firstLine: 'ชนิดไอเทม: '
}, {
  lang: 'ko',
  firstLine: '아이템 종류: '
}, {
  lang: 'cmn-Hant',
  firstLine: '物品種類: '
}, {
  lang: 'cmn-Hans',
  firstLine: '物品类别: '
}]
