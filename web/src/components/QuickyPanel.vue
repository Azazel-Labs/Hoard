<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { api, type Role } from '../api'
import type { QuickyClaim } from '../types/server'
import { formatDate, t } from '../i18n'
import { copyText, showError, showOk } from '../ui'

const props = defineProps<{ origin: string; roles: { id: Role; label: string; hint: string }[]; role: Role }>()
const name = ref('Quicky')
const role = ref<Role>('view')
const minutes = ref(15)
const days = ref(7)
const claims = ref<QuickyClaim[]>([])
const made = ref('')
const madeId = ref<number | null>(null)
const busy = ref(false)
async function load() { claims.value = (await api.quicky()).claims }
onMounted(() => load().catch((e: Error) => showError(e.message)))
async function make() {
  busy.value = true
  try {
    const claim = await api.makeQuicky(name.value, role.value, minutes.value, days.value)
    made.value = `${props.origin}/quicky#${claim.code}`
    madeId.value = claim.id
    await load()
  } catch (e) { showError((e as Error).message) } finally { busy.value = false }
}
async function copy() {
  if (await copyText(made.value)) showOk(t('account-copied'))
  else showError(t('account-copy-failed'))
}
async function revoke(id: number) {
  busy.value = true
  try {
    await api.revokeQuicky(id)
    if (madeId.value === id) made.value = ''
    await load()
  } catch (e) { showError((e as Error).message) } finally { busy.value = false }
}
</script>

<template>
  <section class="quicky">
    <h3>{{ t('quicky-title') }}</h3>
    <p>{{ t('quicky-intro') }}</p>
    <form @submit.prevent="make">
      <label>{{ t('account-token-name') }}<input v-model="name" class="field" required maxlength="80" /></label>
      <label>{{ t('account-token-role') }}<select v-model="role" class="field"><option v-for="r in roles" :key="r.id" :value="r.id">{{ r.label }}</option></select></label>
      <label>{{ t('quicky-minutes') }}<input v-model.number="minutes" class="field" type="number" min="1" max="1440" required /></label>
      <label>{{ t('quicky-days') }}<input v-model.number="days" class="field" type="number" min="1" max="365" required /></label>
      <button class="btn" :disabled="busy || !name.trim()">{{ t('quicky-make') }}</button>
    </form>
    <div v-if="made" class="link" role="status">
      <input class="field mono" :value="made" readonly :aria-label="t('quicky-link')" @focus="($event.target as HTMLInputElement).select()" />
      <button class="btn" type="button" @click="copy">{{ t('account-copy') }}</button>
    </div>
    <ul>
      <li v-for="claim in claims" :key="claim.id">
        <strong>{{ claim.name }}</strong>
        <span>{{ t('quicky-expires', { at: formatDate(new Date(claim.expires_at * 1000).toISOString(), { dateStyle: 'short', timeStyle: 'short' }) }) }}</span>
        <button class="btn ghost" type="button" :disabled="busy" @click="revoke(claim.id)">{{ t('account-revoke') }}</button>
      </li>
    </ul>
  </section>
</template>

<style scoped>
.quicky { display: grid; gap: 0.8rem; }
h3, p { margin: 0; }
p, li span { color: var(--muted); }
form { display: flex; flex-wrap: wrap; gap: 0.8rem; align-items: end; }
label { display: grid; gap: 0.3rem; }
input[type=number] { width: 8rem; }
.link { display: flex; gap: 0.5rem; }
.link input { flex: 1; min-width: 0; }
ul { list-style: none; padding: 0; margin: 0; }
li { display: flex; gap: 0.8rem; align-items: center; flex-wrap: wrap; padding: 0.4rem 0; }
</style>
