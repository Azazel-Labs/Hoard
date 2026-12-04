<script setup lang="ts">
import { ref } from 'vue'
import { t } from '../i18n'
import { copyText, showError, showOk } from '../ui'
import UiLayer from './UiLayer.vue'

// The fragment never reaches HTTP logs. Opening the page or a link preview must not redeem it.
const code = location.hash.slice(1)
const token = ref('')
const error = ref('')
const busy = ref(false)
const days = ref(7)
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
async function copy() {
  if (await copyText(token.value)) showOk(t('account-copied'))
  else showError(t('account-copy-token-failed'))
}
</script>

<template>
  <main class="claim">
    <h1>{{ t('quicky-title') }}</h1>
    <template v-if="token">
      <p>{{ t('account-new-token') }}</p>
      <input class="field mono" :value="token" readonly :aria-label="t('account-new-token')" />
      <button class="btn" type="button" @click="copy">{{ t('account-copy') }}</button>
      <p>{{ t('quicky-idle-note', { days }) }}</p>
    </template>
    <template v-else>
      <p>{{ t('quicky-claim-hint') }}</p>
      <button class="btn primary" type="button" :disabled="busy || !/^[a-f0-9]{64}$/.test(code)" @click="claim">{{ t('quicky-claim') }}</button>
      <p>{{ t('quicky-api') }}</p>
      <code>POST /api/auth/quicky/claim<br />{ "code": "&lt;fragment&gt;" }</code>
    </template>
    <p v-if="error" role="alert">{{ error }}</p>
  </main>
  <UiLayer />
</template>

<style scoped>
.claim { display: grid; gap: 1rem; max-width: 42rem; margin: 10vh auto; padding: 1rem; }
h1, p { margin: 0; }
.field { width: 100%; min-width: 0; }
button { justify-self: start; }
[role=alert] { color: var(--danger); }
</style>
