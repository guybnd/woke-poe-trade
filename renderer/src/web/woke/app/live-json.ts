// A file of public/data, read on first use: one read for every caller, a
// failed one (a bad status too) dropped so the next ask tries again, and read
// anew once a live data update brings newer files (app/live-data.ts).
import { dataFileUrl, onSharedDataChange } from './live-data'

export interface LiveJson<T> {
  /** The file's data. The same promise for every caller until it's dropped;
   *  overtaken by a newer read, it follows that one. */
  load: () => Promise<T>
  /** Drops what was read; a read still running no longer counts. */
  forget: () => void
}

export interface LiveJsonOptions<T> {
  /** A failed read gives null instead of rejecting. */
  orNull?: boolean
  /** No live update brings this file (main's live-data.ts lists): kept through them. */
  bundled?: boolean
  /** With each read that's still the newest: not one newer data overtook. */
  use?: (value: T) => void
  /** Likewise with each failure. */
  failed?: (error: unknown) => void
  /** Newer data arrived and the old is dropped. `was`: the file had been asked for. */
  changed?: (was: boolean) => void
}

// `file` as a function: the file for the game running now, each kept apart.
// Make one per module, not per component: it listens for new data for good.
export function liveJson<F, T = F> (file: string | (() => string), parse: ((data: F) => T | Promise<T>) | undefined, options: LiveJsonOptions<T> & { orNull: true }): LiveJson<T | null>
export function liveJson<F, T = F> (file: string | (() => string), parse?: (data: F) => T | Promise<T>, options?: LiveJsonOptions<T>): LiveJson<T>
export function liveJson<F, T = F> (file: string | (() => string), parse?: (data: F) => T | Promise<T>, { orNull, bundled, use, failed, changed }: LiveJsonOptions<T> = {}): LiveJson<T | null> {
  const jobs = new Map<string, Promise<T | null>>()
  if (!bundled) {
    onSharedDataChange(() => {
      const was = jobs.size > 0
      jobs.clear()
      changed?.(was)
    })
  }
  async function read (name: string): Promise<T> {
    const res = await fetch(dataFileUrl(name))
    if (!res.ok) throw new Error(`${name}: HTTP ${res.status}`)
    const data = await res.json()
    return parse ? await parse(data) : data
  }
  return {
    load () {
      const name = typeof file === 'string' ? file : file()
      let job = jobs.get(name)
      if (!job) {
        const mine: Promise<T | null> = job = read(name)
          .then(value => {
            const now = jobs.get(name)
            if (now === mine) use?.(value)
            return now && now !== mine ? now : value
          })
          .catch((e: unknown) => {
            const now = jobs.get(name)
            if (now && now !== mine) return now
            if (now) { jobs.delete(name); failed?.(e) }
            if (orNull) return null
            throw e
          })
        jobs.set(name, job)
      }
      return job
    },
    forget () { jobs.clear() }
  }
}
