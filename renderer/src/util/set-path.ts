/** Sets a value deep in an object by its dotted path, making the objects on the way. */
export function setPath (target: object, path: string, value: unknown): void {
  const keys = path.split('.')
  const last = keys.pop()!
  let at = target as Record<string, unknown>
  for (const key of keys) {
    if (typeof at[key] !== 'object' || at[key] === null) at[key] = {}
    at = at[key] as Record<string, unknown>
  }
  at[last] = value
}
