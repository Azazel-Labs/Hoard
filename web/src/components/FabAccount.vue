<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { api, type FabStatus } from '../api'
import { formatNumber, t } from '../i18n'
import { showError } from '../ui'
import StoreWizard from './StoreWizard.vue'
import StoreImportProgress from './StoreImportProgress.vue'

const status = ref<FabStatus | null>(null)
const code = ref('')
const choosing = ref(false)
const signingIn = ref(false)
let revision = 0
const busy = ref(false)
let closed = false
let timer: ReturnType<typeof setTimeout> | undefined
async function poll() {
  const version = revision
  try { const value = await api.fab(); if (!closed && !busy.value && version === revision) status.value = value } catch { /* Retry on the next poll. */ }
  if (!closed) timer = setTimeout(() => void poll(), 3000)
}
async function run(action: () => Promise<FabStatus>) {
  busy.value = true
  revision++
  try { status.value = await action(); return true } catch (error) { showError((error as Error).message); return false }
  finally { busy.value = false; revision++ }
}
async function connect() {
  const value = code.value
  code.value = ''
  if (await run(() => api.fabConnect(value))) { signingIn.value = false; choosing.value = true }
}
onMounted(() => void poll())
onBeforeUnmount(() => { closed = true; clearTimeout(timer); code.value = '' })
</script>

<template>
  <section data-store="fab">
    <div class="sh"><h3>{{ t('fab-title') }}</h3></div>
    <p class="what">{{ t('fab-what') }}</p>
    <p v-if="!status" role="status">{{ t('settings-chatgpt-checking') }}</p>
    <template v-else-if="!status.connected || signingIn">
      <a :href="status.login_url" target="_blank" rel="noopener noreferrer">{{ t('fab-login') }}</a>
      <form class="fab-login" @submit.prevent="connect">
        <label for="fab-code">{{ t('fab-paste') }}</label>
        <input id="fab-code" v-model="code" type="password" class="field" autocomplete="off" :spellcheck="false" maxlength="8192" :disabled="busy" />
        <button class="btn" type="submit" :disabled="busy || !code.trim()">{{ t('settings-chatgpt-finish') }}</button>
      </form>
      <button v-if="status.connected" class="btn" @click="signingIn = false">{{ t('app-cancel') }}</button>
    </template>
    <template v-else>
      <p>{{ t('settings-chatgpt-status-as', { email: status.name ?? 'Epic' }) }}</p>
      <p v-if="status.problem" role="alert">{{ status.problem }}</p>
      <StoreImportProgress :status="status" />
      <p v-if="status.waiting_editor">{{ t('app-library') }} · {{ formatNumber(status.waiting_editor) }} {{ t('packs-unreal-needs-editor', { count: status.waiting_editor }) }} · <code>hoard unreal-worker --editor …</code></p>
      <div class="fab-actions">
        <button class="btn" :disabled="busy || status.enabled || status.running" @click="choosing = true">{{ t('fab-sync') }}</button>
        <button class="btn" :disabled="busy || status.enabled || status.running" @click="signingIn = true; choosing = false">{{ t('fab-login') }}</button>
        <button v-if="status.enabled" class="btn" :disabled="busy" @click="run(api.fabPause)">{{ t('fab-pause') }}</button>
        <button class="btn" :disabled="busy" @click="run(api.fabDisconnect)">{{ t('settings-chatgpt-sign-out') }}</button>
      </div>
      <StoreWizard v-if="choosing && !status.enabled && !status.running" store="fab" name="Fab" @close="choosing = false" @started="choosing = false; run(api.fab)" />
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
