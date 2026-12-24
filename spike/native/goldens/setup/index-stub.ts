// main/src/woke/index.ts for setup.ts: only the list of messages.
export const handlers: Record<string, (args: any) => Promise<unknown>> = {}
export function registerWokeHandler (op: string, fn: (args: any) => Promise<unknown>) { handlers[op] = fn }
