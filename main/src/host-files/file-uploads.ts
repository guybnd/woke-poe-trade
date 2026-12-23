// Pictures the player drops into the overlay (an image strip, a cheat sheet).
// Kept in the config folder under the hash of what's in them, so the same
// picture twice is one file. Settings hold that name, so how it's made can't change.
import { createHash } from 'crypto'
import type { EventEmitter } from 'events'
import { promises as fs } from 'fs'
import type { IncomingMessage, ServerResponse } from 'http'
import path from 'path'
import { app } from 'electron'
import { sendFile } from './request-guard'

const MAX_BYTES = 16_000_000

/** The request's body; null when it was too long and has been cut off. */
async function readBody (req: IncomingMessage): Promise<Buffer | null> {
  const parts: Buffer[] = []
  let size = 0
  for await (const part of req as AsyncIterable<Buffer>) {
    if (size > MAX_BYTES) {
      req.destroy()
      return null
    }
    parts.push(part)
    size += part.length
  }
  return Buffer.concat(parts)
}

async function keep (folder: string, contents: Buffer, extension: string): Promise<string> {
  const name = createHash('md5').update(contents).digest('hex') + extension
  await fs.mkdir(folder, { recursive: true })
  await fs.writeFile(path.join(folder, name), contents)
  return name
}

export function addFileUploadRoutes (routes: EventEmitter) {
  const uploadsPath = path.join(app.getPath('userData'), 'apt-data', 'files')

  routes.addListener('request', (req: IncomingMessage, res: ServerResponse) => {
    if (req.method !== 'GET' || !req.url?.startsWith('/uploads/')) return
    // Uploads are served with no content type: the browser mustn't guess one
    // (a dropped .html or .svg could otherwise run as a page).
    res.setHeader('X-Content-Type-Options', 'nosniff')
    sendFile(uploadsPath, req.url.slice('/uploads'.length), res)
  })

  routes.addListener('request', (req: IncomingMessage, res: ServerResponse) => {
    if (req.method !== 'POST' || !req.url?.startsWith('/uploads/')) return
    const extension = path.extname(req.url)
    readBody(req).then(async (contents) => {
      if (!contents) return
      const name = await keep(uploadsPath, contents, extension)
      res.setHeader('content-type', 'application/json')
      res.end(JSON.stringify({ name }))
    }).catch(() => {
      // The page went away, or the disk is full: no answer means it failed.
      res.destroy()
    })
  })
}
