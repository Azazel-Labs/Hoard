<script setup lang="ts">
import { computed, ref } from 'vue'
import { t } from '../i18n'
import { copyText, showError, showOk } from '../ui'
import UiLayer from './UiLayer.vue'

// The fragment never reaches HTTP logs. Opening the page or a link preview must not redeem it.
const code = location.hash.slice(1)
/** A link cut short or copied without its end can't be claimed: say so up front, not with a dead button. */
const wellFormed = /^[a-f0-9]{64}$/.test(code)
const token = ref('')
const error = ref('')
const busy = ref(false)
const days = ref(7)
// Where to use it, once claimed: an MCP app (Claude Code in one command), or the command line.
const origin = location.origin
const mcpUrl = `${origin}/mcp`
const claudeCode = computed(() => `claude mcp add --transport http --scope user hoard ${mcpUrl} --header "Authorization: Bearer ${token.value}"`)
async function claim() {
  busy.value = true
  error.value = ''
  try {
    const response = await fetch('/api/auth/quicky/claim', {
      method: 'POST', credentials: 'omit', cache: 'no-store',
      headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ code }),
    })
    if (!response.ok) throw new Error(t('quicky-invalid'))
    const result = await response.json() as { token: string; idle_days: number }
    token.value = result.token
    days.value = result.idle_days
    history.replaceState(null, '', '/quicky')
  } catch (e) { error.value = (e as Error).message } finally { busy.value = false }
}
async function copy(text: string) {
  if (await copyText(text)) showOk(t('account-copied'))
  else showError(t('account-copy-token-failed'))
}
</script>

<template>
  <main class="claim">
    <h1>{{ t('quicky-title') }}</h1>
    <template v-if="token">
      <p>{{ t('account-new-token') }}</p>
      <div class="row">
        <input class="field mono" :value="token" readonly :aria-label="t('account-new-token')" />
        <button class="btn primary" type="button" @click="copy(token)">{{ t('account-copy') }}</button>
      </div>
      <p class="muted">{{ t('quicky-idle-note', { days }) }}</p>
      <label for="mcp-address">{{ t('account-mcp-address') }}</label>
      <div class="row">
        <input id="mcp-address" class="field mono" :value="mcpUrl" readonly />
        <button class="btn" type="button" @click="copy(mcpUrl)">{{ t('account-copy') }}</button>
      </div>
      <ul class="use">
        <li>
          <strong>Claude Code:</strong> {{ t('account-claude-code-1') }}<span class="mono">{{ claudeCode }}</span>
          <button type="button" class="btn ghost small" @click="copy(claudeCode)">{{ t('account-copy') }}</button>
        </li>
        <li>{{ t('account-bearer') }} <span class="mono">Authorization: Bearer &lt;token&gt;</span></li>
        <li>{{ t('account-cli-1') }}<span class="mono">hoard --server {{ origin }} --token &lt;token&gt;</span>{{ t('account-cli-2') }}<span class="mono">HOARD_TOKEN</span>{{ t('account-cli-3') }}</li>
      </ul>
    </template>
    <template v-else>
      <p>{{ t('quicky-claim-hint') }}</p>
      <button class="btn primary" type="button" :disabled="busy || !wellFormed" @click="claim">{{ t('quicky-claim') }}</button>
      <p>{{ t('quicky-api') }}</p>
      <code>POST /api/auth/quicky/claim<br />{ "code": "&lt;fragment&gt;" }</code>
    </template>
    <p v-if="error || (!token && !wellFormed)" role="alert">{{ error || t('quicky-invalid') }}</p>
  </main>
  <UiLayer />
</template>

<style scoped>
.claim { display: grid; gap: 0.8rem; max-width: 42rem; margin: 10vh auto; padding: 1rem; }
h1, p { margin: 0; }
.field { width: 100%; min-width: 0; }
button { justify-self: start; }
.row { display: flex; gap: 0.5rem; }
.row .field { flex: 1; }
.muted, .use { color: var(--muted); }
.use { margin: 0; padding-left: 1.1rem; display: grid; gap: 0.5rem; line-height: 1.5; }
.use strong { color: var(--text); }
.mono { overflow-wrap: anywhere; }
.small { padding-block: 0.1rem; font-size: 0.85em; }
[role=alert] { color: var(--danger); }
</style>
