import { auditBases, netFromAudit } from '@/web/woke/loot-filter/safety'

/** The bases the safety net shows for a filter: the audit and what it keeps, as compose.ts runs them. */
export function safetyBases (doc: Parameters<typeof auditBases>[0], lookup: Parameters<typeof auditBases>[1], minChaos: number, skip?: Parameters<typeof netFromAudit>[1]) {
  return netFromAudit(auditBases(doc, lookup, minChaos), skip)
}
