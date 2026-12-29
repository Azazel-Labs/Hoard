// What an account or a token may do, as Settings → Account shows and chooses it.
import type { Role } from '../api'
import { t } from '../i18n'

export interface RoleChoice {
  id: Role
  label: string
  hint: string
}

/** A function, so the labels are read in the current language each time they're shown. */
export const ROLES = (): RoleChoice[] => [
  { id: 'view', label: t('account-role-view'), hint: t('account-role-view-hint') },
  { id: 'edit', label: t('account-role-edit'), hint: t('account-role-edit-hint') },
  { id: 'admin', label: t('account-role-admin'), hint: t('account-role-admin-hint') },
]
export const roleLabel = (r: Role) => ROLES().find((x) => x.id === r)!.label
export const rank = (r: Role) => ROLES().findIndex((x) => x.id === r)
export const least = (a: Role, b: Role) => (rank(a) <= rank(b) ? a : b)
/** What a token may be given: up to what you can do, and what the account that made it can. */
export const rolesUpTo = (most: Role) => ROLES().slice(0, rank(most) + 1)
