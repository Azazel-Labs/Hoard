<script setup lang="ts">
// Settings → Account → Access tokens: the two ways to give something that can't sign in through the browser its own
// way in, side by side. A quick link is the one-click way: a single-use link whose token only exists once it's
// claimed, and goes away when left unused. A long-lived token is shown once and lasts until it's revoked. Below them,
// one list of what's out there: links waiting to be claimed, then tokens.
import { computed, onMounted, ref } from 'vue'
import { api, type AccessToken, type Role } from '../api'
import type { QuickyClaim } from '../types/server'
import { formatDate, formatNumber, t } from '../i18n'
import { confirmDialog, copyText, showError, showOk } from '../ui'
import { least, rank, roleLabel, rolesUpTo } from './accountRoles'

const props = defineProps<{ origin: string; admin: boolean; role: Role }>()

const tokens = ref<AccessToken[] | null>(null)
const claims = ref<QuickyClaim[]>([])
const busy = ref(false)
const choices = computed(() => rolesUpTo(props.role))

async function load() {
  try {
    const [tk, q] = await Promise.all([api.tokens(), api.quicky()])
    tokens.value = tk.tokens
    claims.value = q.claims
  } catch (e) {
    showError(t('account-load-failed', { error: (e as Error).message }))
  }
}
onMounted(load)

async function run(what: string, f: () => Promise<unknown>): Promise<boolean> {
  busy.value = true
  try {
    await f()
    return true
  } catch (e) {
    showError(t('account-failed', { what, error: (e as Error).message }))
    return false
  } finally {
    busy.value = false
  }
}

/** What was just made, shown once with its copy button: a token, or a quick link for someone else to claim. */
type Made = { kind: 'token'; name: string; secret: string } | { kind: 'link'; id: number; name: string; secret: string; until: string }
const made = ref<Made | null>(null)
async function copyMade() {
  if (!made.value) return
  if (await copyText(made.value.secret)) showOk(t('account-copied'))
  else showError(made.value.kind === 'token' ? t('account-copy-token-failed') : t('account-copy-failed'))
}
/** A day and a time, short: quick links last minutes to days, so the year says nothing. */
const SHORT: Intl.DateTimeFormatOptions = { month: 'short', day: 'numeric', hour: 'numeric', minute: '2-digit' }
const when = (seconds: number) => formatDate(new Date(seconds * 1000), SHORT)

// ---- a quick link: one click with the defaults, the details behind Options
const quick = ref({ name: '', role: 'view' as Role, minutes: 15, days: 7, options: false })
/** Named for when it was made unless you name it, so a few of them can be told apart in the list. */
const quickDefault = () => `${t('quicky-title')} ${formatDate(new Date(), SHORT)}`
const unit = (n: number, unit: 'minute' | 'day') => formatNumber(n, { style: 'unit', unit, unitDisplay: 'long' })
const quickSummary = computed(() =>
  t('quicky-summary', { role: roleLabel(quick.value.role), minutes: unit(quick.value.minutes, 'minute'), days: unit(quick.value.days, 'day') }),
)
async function makeQuick() {
  const q = quick.value
  const name = q.name.trim() || quickDefault()
  await run(t('account-token-failed'), async () => {
    const claim = await api.makeQuicky(name, q.role, q.minutes, q.days)
    made.value = { kind: 'link', id: claim.id, name: claim.name, secret: `${props.origin}/quicky#${claim.code}`, until: when(claim.expires_at) }
    q.name = ''
    await load()
  })
}
async function revokeClaim(claim: QuickyClaim) {
  if (await run(t('account-revoke-failed', { name: claim.name }), () => api.revokeQuicky(claim.id))) {
    if (made.value?.kind === 'link' && made.value.id === claim.id) made.value = null
    await load()
  }
}

// ---- a long-lived token
const tokenName = ref('')
const tokenRole = ref<Role>('view')
async function makeToken() {
  const name = tokenName.value.trim()
  if (!name) return
  await run(t('account-token-failed'), async () => {
    const res = await api.makeToken(name, tokenRole.value)
    made.value = { kind: 'token', name: res.name, secret: res.token }
    tokenName.value = ''
    await load()
  })
}
async function setTokenRole(tok: AccessToken, role: Role) {
  if (await run(t('account-role-failed', { name: tok.name }), () => api.setTokenRole(tok.id, role))) await load()
}
async function revoke(tok: AccessToken) {
  const ok = await confirmDialog({
    title: t('account-revoke-title', { name: tok.name }),
    body: t('account-revoke-body'),
    confirm: t('account-revoke'),
    danger: true,
  })
  if (ok && (await run(t('account-revoke-failed', { name: tok.name }), () => api.revokeToken(tok.id)))) {
    if (made.value?.kind === 'token' && made.value.name === tok.name) made.value = null
    await load()
  }
}

const day = (at: string | null) => (at ? formatDate(at, { dateStyle: 'medium' }) : t('account-never'))
const selectAll = (e: Event) => (e.target as HTMLInputElement).select()
</script>

<template>
  <section class="tokens" :aria-busy="busy">
    <div class="sh"><h3>{{ t('account-tokens') }}</h3></div>
    <p class="what">
      {{ t('account-tokens-intro') }}
      <template v-if="admin">{{ t('account-tokens-admin') }}</template>
    </p>

    <div class="ways">
      <form class="way quick" aria-labelledby="quick-title" @submit.prevent="makeQuick">
        <h4 id="quick-title">{{ t('quicky-title') }}</h4>
        <p class="what">{{ t('quicky-intro') }}</p>
        <p v-if="!quick.options" class="sum">{{ quickSummary }}</p>
        <div v-else id="quick-options" class="opts">
          <label>{{ t('account-token-name') }}<input v-model="quick.name" class="field" maxlength="80" autocomplete="off" :placeholder="quickDefault()" /></label>
          <label>{{ t('account-token-role') }}<select v-model="quick.role" class="field"><option v-for="r in choices" :key="r.id" :value="r.id" :title="r.hint">{{ r.label }}</option></select></label>
          <label>{{ t('quicky-minutes') }}<input v-model.number="quick.minutes" class="field" type="number" min="1" max="1440" required /></label>
          <label>{{ t('quicky-days') }}<input v-model.number="quick.days" class="field" type="number" min="1" max="365" required /></label>
        </div>
        <div class="acts">
          <button type="submit" class="btn primary" :disabled="busy">{{ t('quicky-make') }}</button>
          <button type="button" class="btn ghost" :aria-expanded="quick.options" aria-controls="quick-options" @click="quick.options = !quick.options">
            {{ t('quicky-options') }}
          </button>
        </div>
      </form>

      <form class="way lasting" aria-labelledby="lasting-title" @submit.prevent="makeToken">
        <h4 id="lasting-title">{{ t('account-lasting') }}</h4>
        <p class="what">{{ t('account-lasting-intro') }}</p>
        <label class="visually-hidden" for="token-name">{{ t('account-token-name') }}</label>
        <input id="token-name" v-model="tokenName" class="field" :placeholder="t('account-token-name-placeholder')" maxlength="80" autocomplete="off" required />
        <div class="acts">
          <label class="visually-hidden" for="token-role">{{ t('account-token-role') }}</label>
          <select id="token-role" v-model="tokenRole" class="field">
            <option v-for="r in choices" :key="r.id" :value="r.id" :title="r.hint">{{ r.label }}</option>
          </select>
          <button type="submit" class="btn" :disabled="busy">{{ t('account-make-token') }}</button>
        </div>
      </form>
    </div>

    <div v-if="made" class="made" role="status">
      <p v-if="made.kind === 'link'">{{ t('quicky-made', { name: made.name, at: made.until }) }}</p>
      <p v-else>{{ t('account-made-before') }}<strong>{{ made.name }}</strong>{{ t('account-made-after') }}</p>
      <div class="row">
        <input class="field mono" :value="made.secret" readonly :aria-label="made.kind === 'link' ? t('quicky-link') : t('account-new-token')" @focus="selectAll" />
        <button type="button" class="btn primary" @click="copyMade">{{ t('account-copy') }}</button>
      </div>
      <template v-if="made.kind === 'token'">
        <p class="use">
          {{ t('account-cli-1') }}<span class="mono">hoard --server {{ origin }} --token &lt;token&gt;</span>{{ t('account-cli-2') }}<span class="mono">HOARD_TOKEN</span>{{ t('account-cli-3') }}
        </p>
        <p class="use">{{ t('account-bearer') }} <span class="mono">Authorization: Bearer &lt;token&gt;</span></p>
      </template>
      <button type="button" class="btn ghost" @click="made = null">{{ t('account-done') }}</button>
    </div>

    <ul v-if="claims.length || tokens?.length" class="list">
      <li v-for="claim in claims" :key="`claim-${claim.id}`" class="pending">
        <span class="name">{{ claim.name }}</span>
        <small>{{ t('quicky-expires', { at: when(claim.expires_at) }) }}</small>
        <span class="role">{{ roleLabel(claim.role) }}</span>
        <button type="button" class="btn ghost" :disabled="busy" @click="revokeClaim(claim)">{{ t('account-revoke') }}</button>
      </li>
      <li v-for="tok in tokens" :key="tok.id">
        <span class="name">{{ tok.name }}</span>
        <small>{{
          tok.created_by
            ? t('account-token-meta-by', { made: day(tok.created_at), by: tok.created_by, used: day(tok.last_used_at) })
            : t('account-token-meta', { made: day(tok.created_at), used: day(tok.last_used_at) })
        }}<template v-if="tok.idle_days"> · {{ t('quicky-idle-note', { days: tok.idle_days }) }}</template></small>
        <!-- What it can do now: a token never does more than the account that made it, even one given more before
             that account was given less. Only one choice: no choosing. -->
        <span v-if="rank(least(role, tok.maker_role)) === 0" class="role">{{ roleLabel(least(tok.role, tok.maker_role)) }}</span>
        <select
          v-else
          class="field role"
          :value="least(tok.role, tok.maker_role)"
          :disabled="busy"
          :aria-label="t('account-what-can-do', { name: tok.name })"
          @change="setTokenRole(tok, ($event.target as HTMLSelectElement).value as Role)"
        >
          <option v-for="r in rolesUpTo(least(role, tok.maker_role))" :key="r.id" :value="r.id" :title="r.hint">{{ r.label }}</option>
        </select>
        <button type="button" class="btn ghost" :disabled="busy" @click="revoke(tok)">{{ t('account-revoke') }}</button>
      </li>
    </ul>
    <p v-else-if="tokens" class="what none">{{ t('account-no-tokens') }}</p>
  </section>
</template>

<style scoped>
/* Lists, rows and the made box look like the rest of Settings → Account's (AccountPanel). */
.tokens { display: grid; gap: 0.6rem; }
.sh { display: flex; align-items: center; justify-content: space-between; gap: 1rem; }
.sh h3 { margin: 0; }
.what { margin: 0; color: var(--muted); line-height: 1.5; }
.none { font-style: italic; }
.mono { overflow-wrap: anywhere; }
.row { display: flex; gap: 0.6rem; align-items: center; flex-wrap: wrap; }

.ways { display: grid; grid-template-columns: repeat(auto-fit, minmax(17rem, 1fr)); gap: 0.8rem; margin-block: 0.2rem; }
.way {
  display: flex; flex-direction: column; gap: 0.55rem;
  padding: 0.85rem 0.95rem; border: 1px solid var(--line); border-radius: 8px;
}
.way h4 { margin: 0; font-size: var(--step-0); }
.way .sum { margin: 0; color: var(--text); }
.opts { display: flex; flex-wrap: wrap; gap: 0.5rem 0.6rem; align-items: end; }
.opts label { display: grid; gap: 0.25rem; flex: 1 1 8rem; color: var(--muted); }
.opts .field { min-width: 0; width: 100%; }
.lasting > .field { width: 100%; min-width: 0; }
.acts select.field { width: auto; }
.acts { display: flex; gap: 0.5rem; align-items: center; margin-top: auto; padding-top: 0.15rem; }

.made { display: grid; gap: 0.5rem; justify-items: start; padding: 0.8rem 0.9rem; border: 1px solid var(--card-on-line); border-radius: 8px; background: var(--card-on); }
.made p { margin: 0; }
.made .row { width: 100%; }
.made .field { flex: 1; min-width: 0; }
.made .use { color: var(--muted); line-height: 1.5; }

.list { margin: 0; padding: 0; list-style: none; border-top: 1px solid var(--line); }
.list li { display: flex; gap: 0.8rem; align-items: center; padding: 0.45rem 0; border-bottom: 1px solid var(--line); }
.list .name { font-weight: 550; overflow-wrap: anywhere; }
.list li > small { flex: 1; color: var(--muted); }
.list .role:not(select) { color: var(--muted); }
.list .pending .name { font-style: italic; }
select.role { flex: 0 0 auto; width: auto; }
@media (max-width: 560px) {
  .list li { flex-wrap: wrap; }
  .list li > small { flex: 1 1 100%; order: 1; }
  .list li > .role, .list li > .btn { order: 2; }
}
</style>
