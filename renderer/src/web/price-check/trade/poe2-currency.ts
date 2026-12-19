// PoE 2's default listing currency (the price check settings' Online filter),
// kept apart from PoE 1's widget defaultCurrency as PoE 2's league is
// (config.woke.poe2), so a PoE 2 pick never changes PoE 1's searches.
// Unset (a fresh profile): any currency, what PoE 1's "Both Orbs" means there.
import { ensureWokeConfig } from '@/web/woke/modules'

type Config = Parameters<typeof ensureWokeConfig>[0]

export function poe2DefaultCurrency (config: Config): string | null {
  return config.woke?.poe2?.defaultCurrency ?? null
}

export function setPoe2DefaultCurrency (config: Config, currency: string | null): void {
  const woke = ensureWokeConfig(config).woke
  woke.poe2 = { ...woke.poe2, defaultCurrency: currency }
}
