// The files the local server hands out: the app's page and downloaded data.
// Uploaded pictures are in host-files/file-uploads.ts.
import type { EventEmitter } from 'events'
import type { IncomingMessage, ServerResponse } from 'http'
import path from 'path'
import { sendFile } from './host-files/request-guard'
import { liveDataRoot } from './woke/live-data'

// The browser needs these named; it works out the rest (pictures, fonts, sound).
const CONTENT_TYPES: Record<string, string> = {
  '.html': 'text/html',
  '.js': 'text/javascript',
  '.json': 'application/json',
  '.svg': 'image/svg+xml'
}

// Other listeners answer these.
const NOT_FILES = ['/config', '/uploads', '/proxy', '/live-data/']

/** Item and stat data downloaded since the last release. */
export function serveLiveData (routes: EventEmitter): void {
  routes.on('request', (req: IncomingMessage, res: ServerResponse) => {
    if (req.method !== 'GET' || !req.url?.startsWith('/live-data/')) return
    sendFile(liveDataRoot(), req.url.slice('/live-data'.length), res)
  })
}

/** The page itself: its build sits in `root`. */
export function servePage (routes: EventEmitter, root: string): void {
  routes.on('request', (req: IncomingMessage, res: ServerResponse) => {
    const url = req.url ?? '/'
    if (NOT_FILES.some(start => url.startsWith(start))) return
    const urlPath = url.split(/[?#]/, 1)[0]
    const file = urlPath === '/' ? '/index.html' : urlPath
    const type = CONTENT_TYPES[path.extname(file)]
    if (type) res.setHeader('content-type', type)
    sendFile(root, file, res)
  })
}
