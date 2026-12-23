// Why reading an item failed, for the app log: the kind of error and where in
// the code. Never the error's own message: it can quote the copy.

const NOT_THERE = /^Cannot read properties of (?:undefined|null)/
const PLACE = /([\w.-]{1,80}\.(?:js|ts|vue))(?:\?[^\s:)]*)?(:\d+:\d+)\)?$/

export function failureReason (e: unknown): string {
  try {
    if (!(e instanceof Error)) return 'unknown error'
    const kind = NOT_THERE.exec(e.message)?.[0] ?? e.constructor.name
    const places = placesOf(e)
    return places.length ? `${kind} at ${places.join(' < ')}` : kind
  } catch {
    return 'unknown error'
  }
}

// The stack repeats the message, so only what follows it is read. A message
// changed since isn't in the stack: then no place is safe to log.
function placesOf ({ message, stack = '' }: Error): string[] {
  const from = message ? stack.indexOf(message) : -1
  if (from < 0) return []
  const calls = stack.slice(from + message.length).split('\n').filter(line => line.startsWith('    at '))
  return calls.slice(0, 3).flatMap(line => {
    const place = PLACE.exec(line)
    return place ? [place[1] + place[2]] : []
  })
}
