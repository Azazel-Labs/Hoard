<script setup lang="ts">
import { onBeforeUnmount, onMounted, reactive, ref } from 'vue'
import { api, type StoreId, type StoreOptions, type StoreStatus } from '../api'
import { formatNumber, t } from '../i18n'
import { showError } from '../ui'

const stores = ref<StoreStatus[]>([])
const drafts = reactive<Partial<Record<StoreId, StoreOptions>>>({})
const keys = reactive<Partial<Record<StoreId, string>>>({})
const busy = ref(false)
const problem = ref('')
let revision = 0
let closed = false
let timer: ReturnType<typeof setTimeout> | undefined
function receive(values: StoreStatus[]) {
  if (closed) return
  stores.value = values
  for (const s of values) drafts[s.id] ??= { ...s.options }
}
async function poll() {
  const version = revision
  try {
    const values = await api.stores()
    if (!busy.value && version === revision) { receive(values); problem.value = '' }
  } catch { if (!closed) problem.value = t('stores-sync-failed') }
  if (!closed) timer = setTimeout(() => void poll(), 3000)
}
async function run(action: () => Promise<StoreStatus[]>) {
  busy.value = true
  revision++
  try { receive(await action()); problem.value = '' } catch (error) { showError((error as Error).message) }
  finally { busy.value = false; revision++ }
}
async function connect(s: StoreStatus) {
  const key = keys[s.id] ?? ''
  keys[s.id] = ''
  await run(() => api.storeConnect(s.id, key, { ...drafts[s.id]! }))
}
function needsKey(id: StoreId) { return id === 'itch' || id === 'blenderkit' }
function isCatalog(id: StoreId) { return id === 'polyhaven' || id === 'ambientcg' }
function description(id: StoreId) {
  switch (id) {
    case 'itch': return t('stores-itch')
    case 'polyhaven': case 'ambientcg': return t('stores-catalog')
    case 'blenderkit': return t('stores-blenderkit')
    case 'unity': return t('stores-unity')
  }
}
const keyLinks = { itch: 'https://itch.io/user/settings/api-keys', blenderkit: 'https://www.blendkit.com/profile/' }
onMounted(() => void poll())
onBeforeUnmount(() => { closed = true; clearTimeout(timer); for (const id of Object.keys(keys) as StoreId[]) keys[id] = '' })
</script>

<template>
  <section v-if="!stores.length"><p role="status">{{ problem || t('settings-chatgpt-checking') }}</p></section>
  <section v-for="s in stores" :key="s.id" :data-store="s.id">
    <div class="sh"><h3>{{ s.name }}</h3></div>
    <p class="what">{{ description(s.id) }}</p>
    <form v-if="!s.connected && drafts[s.id]" class="store-form" @submit.prevent="connect(s)">
      <template v-if="needsKey(s.id)">
        <a :href="keyLinks[s.id as keyof typeof keyLinks]" target="_blank" rel="noopener noreferrer">{{ t('settings-ai-get-key') }}</a>
        <label :for="`store-key-${s.id}`">{{ t('settings-ai-key') }}</label>
        <input :id="`store-key-${s.id}`" v-model="keys[s.id]" type="password" class="field" autocomplete="off" :spellcheck="false" maxlength="8192" :disabled="busy" />
      </template>
      <template v-if="s.id === 'unity'">
        <label :for="`store-folder-${s.id}`">{{ t('locations-folder-placeholder') }}</label>
        <input :id="`store-folder-${s.id}`" v-model="drafts[s.id]!.folder" class="field" :disabled="busy" />
      </template>
      <template v-if="isCatalog(s.id) || s.id === 'blenderkit'">
        <label :for="`store-resolution-${s.id}`">{{ t('image-resolution') }}</label>
        <select :id="`store-resolution-${s.id}`" v-model.number="drafts[s.id]!.resolution" class="field" :disabled="busy">
          <option v-for="n in [1, 2, 4, 8]" :key="n" :value="n">{{ n }}K</option>
        </select>
        <div class="categories">
          <label class="check"><input v-model="drafts[s.id]!.models" type="checkbox" :disabled="busy" />{{ t('api-kind-model') }}</label>
          <label v-if="isCatalog(s.id)" class="check"><input v-model="drafts[s.id]!.materials" type="checkbox" :disabled="busy" />{{ t('api-kind-material') }}</label>
          <label class="check"><input v-model="drafts[s.id]!.hdris" type="checkbox" :disabled="busy" />HDRI</label>
        </div>
      </template>
      <button class="btn" type="submit" :disabled="busy || (needsKey(s.id) && !keys[s.id]?.trim()) || ((isCatalog(s.id) || s.id === 'blenderkit') && !drafts[s.id]!.models && !(isCatalog(s.id) && drafts[s.id]!.materials) && !drafts[s.id]!.hdris)">{{ t('stores-start') }}</button>
    </form>
    <template v-else-if="s.connected">
      <p v-if="s.problem" role="alert">{{ s.problem }}</p>
      <p v-if="!s.enabled">{{ t('upload-stopped') }}</p>
      <div v-if="s.running" role="status" aria-live="polite">
        <p>{{ s.current ?? t('upload-waiting') }}</p>
        <progress :value="s.done" :max="Math.max(s.total, 1)" :aria-label="s.name" />
        <span>{{ formatNumber(s.done) }} / {{ formatNumber(s.total) }}</span>
      </div>
      <p>{{ t('fab-counts', { imported: s.imported, skipped: s.skipped, failed: s.failed }) }}</p>
      <p v-if="s.waiting_editor">{{ formatNumber(s.waiting_editor) }} {{ t('packs-unreal-needs-editor', { count: s.waiting_editor }) }} · <code>hoard unreal-worker --editor …</code></p>
      <div class="store-actions">
        <button class="btn" :disabled="busy || s.running" @click="run(() => api.storeSync(s.id))">{{ t('fab-sync') }}</button>
        <button v-if="s.enabled" class="btn" :disabled="busy" @click="run(() => api.storePause(s.id))">{{ t('fab-pause') }}</button>
        <button class="btn" :disabled="busy" @click="run(() => api.storeDisconnect(s.id))">{{ t('account-disconnect') }}</button>
      </div>
    </template>
  </section>
</template>

<style scoped>
.store-form { display: grid; gap: .65rem; margin-top: 1rem; max-width: 42rem; }
.store-form .btn { justify-self: start; }
.store-actions, .categories { display: flex; gap: .6rem; flex-wrap: wrap; }
progress { width: min(25rem, 80%); margin-right: .6rem; }
</style>
<style scoped src="./settingsForm.css"></style>
