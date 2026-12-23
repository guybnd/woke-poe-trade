// Text from a website, for the downloads a tool waits on. A site that stops
// answering is given up on, or the tool would wait for good. A slow download
// that keeps coming is left to finish. Shorter than the overlay's own wait for
// one request (hostRequest: 20 to 30 s), so the player sees which site it was;
// several downloads in turn can still outlast it.
const STALL_MS = 15_000

type Fetch = (url: string, init: { headers: Record<string, string>, signal: AbortSignal }) => Promise<Response>

// `text` is empty unless `ok`.
export async function fetchText (fetch: Fetch, url: string, headers: Record<string, string>): Promise<{ ok: boolean, status: number, text: string }> {
  const abort = new AbortController()
  let timer: NodeJS.Timeout | undefined
  let giveUp = () => {}
  const stalled = new Promise<never>((_resolve, reject) => {
    giveUp = () => {
      reject(new Error(`${new URL(url).hostname} stopped answering. Try again later.`))
      abort.abort()
    }
  })
  const waitAgain = () => {
    clearTimeout(timer)
    timer = setTimeout(giveUp, STALL_MS)
  }
  const read = async () => {
    const res = await fetch(url, { headers, signal: abort.signal })
    if (!res.ok) {
      res.body?.cancel().catch(() => {})
      return { ok: false, status: res.status, text: '' }
    }
    const decoder = new TextDecoder()
    const reader = res.body?.getReader()
    let text = ''
    while (reader) {
      waitAgain()
      const { done, value } = await reader.read()
      if (done) break
      text += decoder.decode(value, { stream: true })
    }
    return { ok: true, status: res.status, text: text + decoder.decode() }
  }
  waitAgain()
  try {
    return await Promise.race([read(), stalled])
  } finally {
    clearTimeout(timer)
  }
}
