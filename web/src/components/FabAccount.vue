<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { api, type FabStatus } from '../api'
import { formatNumber, t } from '../i18n'
import { showError } from '../ui'

const status = ref<FabStatus | null>(null)
const code = ref('')
const busy = ref(false)
let closed = false
let timer: ReturnType<typeof setTimeout> | undefined
async function poll() {
  try { const value = await api.fab(); if (!closed) status.value = value } catch { /* Retry on the next poll. */ }
  if (!closed) timer = setTimeout(() => void poll(), 3000)
}
async function run(action: () => Promise<FabStatus>) {
  busy.value = true
  try { status.value = await action() } catch (error) { showError((error as Error).message) }
  finally { busy.value = false }
}
async function connect() {
  const value = code.value
  code.value = ''
  await run(() => api.fabConnect(value))
}
onMounted(() => void poll())
onBeforeUnmount(() => { closed = true; clearTimeout(timer); code.value = '' })
</script>

<template>
  <section>
    <div class="sh"><h3>{{ t('fab-title') }}</h3></div>
    <p class="what">{{ t('fab-what') }}</p>
    <p v-if="!status" role="status">{{ t('settings-chatgpt-checking') }}</p>
    <template v-else-if="!status.connected">
      <a :href="status.login_url" target="_blank" rel="noopener noreferrer">{{ t('fab-login') }}</a>
      <form class="fab-login" @submit.prevent="connect">
        <label for="fab-code">{{ t('fab-paste') }}</label>
        <input id="fab-code" v-model="code" type="password" class="field" autocomplete="off" :spellcheck="false" maxlength="8192" :disabled="busy" />
        <button class="btn" type="submit" :disabled="busy || !code.trim()">{{ t('settings-chatgpt-finish') }}</button>
      </form>
    </template>
    <template v-else>
      <p>{{ t('settings-chatgpt-status-as', { email: status.name ?? 'Epic' }) }}</p>
      <p v-if="status.problem" role="alert">{{ status.problem }}</p>
      <p v-if="!status.enabled">{{ t('upload-stopped') }}</p>
      <div v-if="status.running" role="status" aria-live="polite">
        <p>{{ status.current ?? t('upload-waiting') }}</p>
        <progress :value="status.done" :max="Math.max(status.total, 1)" :aria-label="t('fab-title')" />
        <span>{{ formatNumber(status.done) }} / {{ formatNumber(status.total) }}</span>
      </div>
      <p>{{ t('fab-counts', { imported: status.imported, skipped: status.skipped, failed: status.failed }) }}</p>
      <p v-if="status.waiting_editor">{{ formatNumber(status.waiting_editor) }} {{ t('packs-unreal-needs-editor', { count: status.waiting_editor }) }} · <code>hoard unreal-worker --editor …</code></p>
      <div class="fab-actions">
        <button class="btn" :disabled="busy || status.running" @click="run(api.fabSync)">{{ t('fab-sync') }}</button>
        <button v-if="status.enabled" class="btn" :disabled="busy" @click="run(api.fabPause)">{{ t('fab-pause') }}</button>
        <button class="btn" :disabled="busy" @click="run(api.fabDisconnect)">{{ t('settings-chatgpt-sign-out') }}</button>
      </div>
    </template>
  </section>
</template>

<style scoped>
.fab-login { display: grid; gap: .65rem; margin-top: 1rem; max-width: 42rem; }
.fab-login .btn { justify-self: start; }
.fab-actions { display: flex; gap: .6rem; flex-wrap: wrap; }
progress { width: min(25rem, 80%); margin-right: .6rem; }
</style>
<style scoped src="./settingsForm.css"></style>
