// The filter's rule groups by name.
import { EDITOR_GROUPS, UNTAGGED_PREFIX } from './parse'
import { groupLabel } from './names'
import { OWN_RULE_TYPE } from './edits'
import { BUILD_RULE_TYPE } from './build-rules'
import { SAFETY_RULE_TYPE } from './safety'

// Rule groups the editor adds, by display name.
const OWN_GROUPS: Record<string, string> = {
  [OWN_RULE_TYPE]: EDITOR_GROUPS[OWN_RULE_TYPE],
  [BUILD_RULE_TYPE]: EDITOR_GROUPS[BUILD_RULE_TYPE],
  [SAFETY_RULE_TYPE]: EDITOR_GROUPS[SAFETY_RULE_TYPE]
}

export function groupName (type: string | null): string {
  if (!type) return 'Untagged'
  if (type.startsWith(UNTAGGED_PREFIX)) return type.slice(UNTAGGED_PREFIX.length) || 'Untagged'
  if (OWN_GROUPS[type]) return OWN_GROUPS[type]
  return groupLabel(type)
}
