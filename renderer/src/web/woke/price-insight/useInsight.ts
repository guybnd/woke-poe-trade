import { computed, Ref } from 'vue'
import { usePoeninja } from '@/web/background/Prices'
import { useLeagues } from '@/web/background/Leagues'
import { isPoe2Data } from '@/assets/data'
import { itemChaos } from '../shared/price-row'
import { buildInsight, InsightListing, InsightOptions } from './insight'

// Trade API currency ids we can value through poe.ninja, besides chaos and divine.
const NINJA_CURRENCY: Record<string, string> = {
  exalted: 'Exalted Orb',
  alch: 'Orb of Alchemy',
  fusing: 'Orb of Fusing',
  chrome: 'Chromatic Orb',
  gcp: "Gemcutter's Prism",
  vaal: 'Vaal Orb',
  regal: 'Regal Orb',
  annul: 'Orb of Annulment',
  mirror: 'Mirror of Kalandra'
}

// PoE 2's sellers also ask in these (trade2's /data/static ids; poe.ninja
// prices them): a cheap rare at 1 Orb of Transmutation was left out of the
// estimate, which then read too high.
const POE2_NINJA_CURRENCY: Record<string, string> = {
  'transmute': 'Orb of Transmutation',
  'greater-orb-of-transmutation': 'Greater Orb of Transmutation',
  'perfect-orb-of-transmutation': 'Perfect Orb of Transmutation',
  'aug': 'Orb of Augmentation',
  'greater-orb-of-augmentation': 'Greater Orb of Augmentation',
  'perfect-orb-of-augmentation': 'Perfect Orb of Augmentation',
  'chance': 'Orb of Chance',
  'greater-chaos-orb': 'Greater Chaos Orb',
  'perfect-chaos-orb': 'Perfect Chaos Orb',
  'greater-regal-orb': 'Greater Regal Orb',
  'perfect-regal-orb': 'Perfect Regal Orb',
  'greater-exalted-orb': 'Greater Exalted Orb',
  'perfect-exalted-orb': 'Perfect Exalted Orb',
  'artificers': "Artificer's Orb",
  'bauble': "Glassblower's Bauble",
  'fracturing-orb': 'Fracturing Orb'
}

// The trade ids a listing's price can be valued in, for the game being played.
export function ninjaCurrencies (poe2 = isPoe2Data()): Record<string, string> {
  return poe2 ? { ...NINJA_CURRENCY, ...POE2_NINJA_CURRENCY } : NINJA_CURRENCY
}

export function useInsight (listings: Ref<InsightListing[]>, league: Ref<string>) {
  const ninja = usePoeninja()
  const leagues = useLeagues()

  // poe.ninja only holds the league picked in settings, and its rates are wrong
  // for any other. With no rate, poe.ninja's price and history stay out too.
  const divine = computed(() => league.value === leagues.selectedId.value ? ninja.xchgRate.value : undefined)

  // Rates for every convertible currency; re-read when poe.ninja reloads,
  // which also refreshes the divine rate.
  const options = computed<InsightOptions>(() => {
    const otherRates: Record<string, number> = {}
    if (divine.value != null) {
      for (const [id, name] of Object.entries(ninjaCurrencies())) {
        const chaos = itemChaos(ninja, name)
        if (chaos != null && chaos > 0) otherRates[id] = chaos
      }
    }
    return { divine: divine.value, otherRates }
  })

  const insight = computed(() => buildInsight(listings.value, options.value))

  return { insight, divine, options }
}
