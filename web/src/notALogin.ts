// Attributes for a field that holds a key, token or service password rather than the person's own login: a webhook's
// Authorization header, an API key, an S3 secret, an LDAP bind password. Password managers ignore autocomplete="off"
// on purpose, so beside a URL or a name such a field looks like a sign-in form, and 1Password offers to fill it or save
// it as a login. Each manager has its own opt-out; this is all of them. Bind it with v-bind="notALogin" on the secret
// and on the field it's paired with. The real sign-in and change-password forms keep their autocomplete hints instead.
export const notALogin = {
  'data-1p-ignore': '',
  'data-lpignore': 'true',
  'data-bwignore': '',
  'data-form-type': 'other',
} as const
