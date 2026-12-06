// Units: a named thing (a character, a prop) and the assets that make it up, each in one role.
import type { UnitRole } from './api'
import { t } from './i18n'

/** Every role, in the order a unit lists its members. */
export const UNIT_ROLES: readonly UnitRole[] = ['main', 'look', 'rig', 'animation', 'part', 'skin', 'variant', 'sound', 'extra']

/** Roles whose members carry a label saying which one they are (`red`, `winter`). */
export const LABELED: readonly UnitRole[] = ['skin', 'variant']

/** A role's name, as a person reads it. */
export function roleName(role: UnitRole): string {
  switch (role) {
    case 'main': return t('unit-role-main')
    case 'look': return t('unit-role-look')
    case 'rig': return t('unit-role-rig')
    case 'animation': return t('unit-role-animation')
    case 'part': return t('unit-role-part')
    case 'skin': return t('unit-role-skin')
    case 'variant': return t('unit-role-variant')
    case 'sound': return t('unit-role-sound')
    default: return t('unit-role-extra')
  }
}

/** The role an asset of this kind most likely has in a unit it's put in. */
export function likelyRole(kind: string): UnitRole {
  if (kind === 'animation') return 'animation'
  if (kind === 'audio') return 'sound'
  if (kind === 'texture' || kind === 'material') return 'look'
  if (kind === 'model') return 'part'
  return 'extra'
}

/** A role and label as history keeps them (`skin|red`, `main`), in words. */
export function roleText(state: string): string {
  const [role, label] = state.split('|')
  const name = (UNIT_ROLES as readonly string[]).includes(role) ? roleName(role as UnitRole) : role
  return label ? `${name} (${label})` : name
}
