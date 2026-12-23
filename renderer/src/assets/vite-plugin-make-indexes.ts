import type { Plugin } from 'vite'
import { fileURLToPath } from 'url'
import { makeIndexFiles } from './make-index-files.mjs'

// An editor saves several files at once, and a data script writes them all.
const SETTLE_MS = 100

/** Makes the data's lookup tables when Vite starts, and again when the data changes. */
export function makeIndexFilesPlugin (): Plugin {
  return {
    name: 'make-index-files',
    buildStart: makeIndexFiles,
    configureServer ({ watcher, config }) {
      let settling: NodeJS.Timeout | undefined
      watcher.add(fileURLToPath(new URL('../../public/data/**/*.ndjson', import.meta.url)))
      watcher.on('change', (file) => {
        if (!file.endsWith('.ndjson')) return
        clearTimeout(settling)
        settling = setTimeout(() => {
          makeIndexFiles()
          config.logger.info('The item and stat lookup tables were made again.', { timestamp: true })
        }, SETTLE_MS)
      })
    }
  }
}
