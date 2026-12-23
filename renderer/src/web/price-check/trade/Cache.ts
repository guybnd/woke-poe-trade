// Answers kept for a while, by what was asked. The order in which a question's
// fields were set makes no difference.
function keyOf (question: unknown): string {
  return JSON.stringify(question, (_name, value: unknown) => {
    if (value == null || typeof value !== 'object' || Array.isArray(value)) return value
    const fields = value as Record<string, unknown>
    return Object.fromEntries(Object.keys(fields).sort().map(name => [name, fields[name]]))
  })
}

export class Cache {
  private readonly answers = new Map<string, { value: unknown, timer: ReturnType<typeof setTimeout> }>()

  get<T = unknown> (question: unknown): T | undefined {
    return this.answers.get(keyOf(question))?.value as T | undefined
  }

  set<T = unknown> (question: unknown, value: T, seconds: number): void {
    const key = keyOf(question)
    clearTimeout(this.answers.get(key)?.timer)
    const timer = setTimeout(() => { this.answers.delete(key) }, seconds * 1000)
    this.answers.set(key, { value, timer })
  }

  clear (): void {
    for (const { timer } of this.answers.values()) clearTimeout(timer)
    this.answers.clear()
  }
}
