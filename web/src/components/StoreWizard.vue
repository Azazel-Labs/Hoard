<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { api, type StoreEntry, type StoreId } from '../api'
import { t } from '../i18n'
const props = defineProps<{ store: StoreId | 'fab'; name: string }>()
const emit = defineEmits<{ close: []; started: [] }>()
const items = ref<StoreEntry[]>([])
const selected = ref(new Set<string>())
const query = ref('')
const busy = ref(false)
const problem = ref('')
const loaded = ref(false)
const review = ref(false)
const force = ref(false)
const limit = ref(100)
let closed = false
const filtered = computed(() => items.value.filter(i => i.title.toLocaleLowerCase().includes(query.value.toLocaleLowerCase())))
const chosen = computed(() => items.value.filter(i => selected.value.has(i.id)))
const previous = computed(() => chosen.value.filter(i => i.imported))
function toggle(id: string) { if (selected.value.has(id)) selected.value.delete(id); else selected.value.add(id); force.value = false }
function choose(all: boolean) { selected.value = new Set(items.value.filter(i => all || !i.imported).map(i => i.id)); force.value = false }
async function load() {
  busy.value = true; problem.value = ''
  try {
    const result = await api.storeLibrary(props.store)
    if (!closed) { items.value = result; choose(false); loaded.value = true }
  } catch (error) { if (!closed) problem.value = (error as Error).message }
  finally { busy.value = false }
}
async function start() {
  busy.value = true; problem.value = ''
  try {
    await api.storeImport(props.store, { items: chosen.value.map(i => i.id), reimport: force.value ? previous.value.map(i => i.id) : [] })
    if (!closed) emit('started')
  } catch (error) { if (!closed) problem.value = (error as Error).message }
  finally { busy.value = false }
}
onMounted(() => void load())
onBeforeUnmount(() => { closed = true })
</script>
<template>
  <div class="wizard" :data-wizard="store">
    <h4>{{ name }} · {{ review ? t('store-wizard-review') : t('store-wizard-open') }}</h4>
    <p class="what">{{ t('store-wizard-help') }}</p>
    <p v-if="problem" role="alert">{{ problem }}</p>
    <p v-if="busy" role="status">{{ t('settings-chatgpt-checking') }}</p>
    <template v-if="loaded && !review">
      <input v-model="query" class="field" type="search" :aria-label="t('app-search-label')" :placeholder="t('app-search-placeholder')" @input="limit = 100" />
      <div class="actions">
        <button class="btn" :disabled="busy" @click="choose(false)">{{ t('store-wizard-new') }}</button>
        <button class="btn" :disabled="busy" @click="choose(true)">{{ t('app-select-all', { count: items.length }) }}</button>
        <button class="btn" :disabled="busy" @click="selected.clear()">{{ t('bag-clear') }}</button>
      </div>
      <div class="items">
        <label v-for="item in filtered.slice(0, limit)" :key="item.id" class="item">
          <input type="checkbox" :checked="selected.has(item.id)" :disabled="busy" @change="toggle(item.id)" />
          <span>{{ item.title }}<small>{{ item.imported ? t('store-wizard-known') : t('store-wizard-fresh') }}</small></span>
        </label>
      </div>
      <button v-if="filtered.length > limit" class="btn" @click="limit += 100">{{ t('store-wizard-more') }}</button>
      <p>{{ t('app-selected', { count: chosen.length }) }}</p>
    </template>
    <template v-if="review">
      <p>{{ t('app-selected', { count: chosen.length }) }}</p>
      <ul class="items"><li v-for="item in chosen" :key="item.id">{{ item.title }} <small v-if="item.imported">— {{ t('store-wizard-known') }}</small></li></ul>
      <label v-if="previous.length" class="force"><input v-model="force" type="checkbox" :disabled="busy" />{{ t('store-wizard-force') }}</label>
    </template>
    <div class="actions">
      <button v-if="!loaded" class="btn" :disabled="busy" @click="load">{{ t('settings-ai-refresh') }}</button>
      <button v-if="loaded && !review" class="btn" :disabled="busy || !chosen.length" @click="review = true">{{ t('store-wizard-review') }}</button>
      <button v-if="review" class="btn" :disabled="busy || (!!previous.length && !force)" @click="start">{{ t('store-wizard-import') }}</button>
      <button v-if="review" class="btn" :disabled="busy" @click="review = false">{{ t('store-wizard-back') }}</button>
      <button class="btn" :disabled="busy && review" @click="emit('close')">{{ t('app-cancel') }}</button>
    </div>
  </div>
</template>
<style scoped>
.wizard { margin-top: 1rem; border-top: 1px solid var(--line, #666); padding-top: 1rem; }
h4 { font-size: 1.1rem; margin: 0 0 .8rem; }
.actions { display: flex; flex-wrap: wrap; gap: .6rem; margin: .8rem 0; }
.items { max-height: 24rem; overflow: auto; margin: 1rem 0; }
.item { display: flex; gap: .7rem; padding: .6rem .2rem; align-items: center; }
.item span { overflow-wrap: anywhere; }
small { display: block; opacity: .7; }
.force { display: flex; gap: .7rem; align-items: start; padding: 1rem 0; }
.field { width: 100%; }
</style>
<style scoped src="./settingsForm.css"></style>
