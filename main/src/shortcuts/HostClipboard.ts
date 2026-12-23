// The player's clipboard, which the app has to borrow: the game hands an item
// over through it, and text is typed into the game by pasting it.
import { clipboard, type Clipboard, type NativeImage } from 'electron'
import type { Logger } from '../RemoteLogger'

// 48 → 24. The wait between PoE writing the item text and us noticing
// it averages half this delay, so the price check opens ~12 ms sooner.
const POLL_DELAY = 24
const GIVE_UP_AFTER = 500

// 120 → 250. The game does lag past 120 ms, and then it pastes your own
// text (a password, say) and presses Enter. This also spaces chat commands apart a little more:
// the game answers a burst of them with a "Too many actions" disconnect.
const RESTORE_AFTER = 250

// How an item's text starts, in each language the games ship in.
const ITEM_STARTS = [
  'Item Class: ',
  'Класс предмета: ',
  'Classe d\'objet: ',
  'Gegenstandsklasse: ',
  'Classe do Item: ',
  'Clase de objeto: ',
  'ชนิดไอเทม: ',
  '아이템 종류: ',
  '物品種類: ',
  '物品类别: '
]
const isItem = (text: string) => ITEM_STARTS.some(start => text.startsWith(start))

export class HostClipboard {
  private shouldRestore = false
  // The read under way, if any, and how long it has waited.
  private reading: Promise<string> | null = null
  private waited = 0
  private isLent = false

  constructor (private readonly logger: Logger) {}

  updateOptions (restoreClipboard: boolean) {
    this.shouldRestore = restoreClipboard
  }

  /**
   * The item the game is about to write. The caller presses the copy keys right
   * after this call, so the clipboard is made ready before it returns.
   */
  readItemText (): Promise<string> {
    // Pressed again on a slow game: one read, with the full wait from here.
    this.waited = 0
    this.reading ??= this.waitForItem().finally(() => { this.reading = null })
    return this.reading
  }

  private async waitForItem (): Promise<string> {
    let textBefore = clipboard.readText()
    const imageBefore = this.shouldRestore && !textBefore ? keepImage() : null
    // The item from last time would pass for the new one, so it goes for good.
    const hadItem = isItem(textBefore)
    if (hadItem) textBefore = ''
    const restore = () => {
      if (!this.shouldRestore) return
      if (imageBefore) clipboard.writeImage(imageBefore)
      else clipboard.writeText(textBefore)
    }

    if (process.platform === 'linux') {
      // Never empty: KDE's "Prevent empty clipboard" would put the old text
      // back (upstream #1790). Always written, as a way round a Proton 10+ bug
      // (upstream #1846). Different each time.
      clipboard.writeText(`waiting_${Date.now()}`)
    } else if (hadItem) {
      clipboard.writeText('')
    }

    while (true) {
      await new Promise(resolve => { setTimeout(resolve, POLL_DELAY) })
      this.waited += POLL_DELAY
      const text = clipboard.readText()
      if (isItem(text)) {
        restore()
        return text
      }
      if (this.waited >= GIVE_UP_AFTER) {
        restore()
        this.logger.write('warn [ClipboardPoller] No item text found.')
        throw new Error('Reading clipboard timed out')
      }
    }
  }

  /**
   * Lends the clipboard to `cb` and gives the player's own back shortly after
   * `cb` is done: typing takes time too, and the game reads after the last key.
   * Until then every other call is dropped.
   */
  restoreShortly (cb: (clipboard: Clipboard) => void) {
    if (this.isLent) return
    this.isLent = true

    const saved = clipboard.readText()
    const savedImage = this.shouldRestore && !saved ? keepImage() : null
    try {
      cb(clipboard)
    } finally {
      setTimeout(() => {
        this.isLent = false
        if (!this.shouldRestore) return
        if (savedImage) clipboard.writeImage(savedImage)
        else clipboard.writeText(saved)
      }, RESTORE_AFTER)
    }
  }
}

// A screenshot on the clipboard used to be lost, as only text was kept.
function keepImage (): NativeImage | null {
  // Reading an image is slow; asking what's there isn't.
  if (!clipboard.availableFormats().some(f => f.startsWith('image/'))) return null
  const image = clipboard.readImage()
  return image.isEmpty() ? null : image
}
