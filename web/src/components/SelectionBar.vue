<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { api, type Asset, type BulkEdit, type Collection } from '../api'
import { filters } from '../filters'
import { t } from '../i18n'
import { showError, showOk } from '../ui'
import CollectionPicker from './CollectionPicker.vue'

// The bar along the bottom while assets are picked, kept to one row: tagging, filing and downloading out front,
// everything else under More. On a phone only the download stays out; tagging and filing move under More too.
const props = defineProps<{
  /** The ids picked. */
  checked: string[]
  /** The assets loaded in the grid. */
  items: Asset[]
  /** Whether the bag beside the grid has the download buttons, so the bar leaves them out. */
  bagShown: boolean
  /** The zip of what's picked. */
  zipUrl: string
  /** How many have a recovered WAV/PNG that can go in instead of the .uasset. */
  withSource: number
  editor: boolean
  member: boolean
  collections: Collection[]
  /** Whether everything picked is a favorite already. */
  allStarred: boolean
  /** How many the search finds, loaded or not. */
  total: number
  /** Everything the search finds is picked, not just `checked`: only what works on a search is offered. */
  allMatching: boolean
  /** Whether everything the search finds can be picked (not when it's by look or sound). */
  canMatchAll: boolean
  /** What's picked could be one song: two sounds or more. */
  songable: boolean
  /** A phone-width screen. */
  narrow: boolean
}>()
const preferSources = defineModel<boolean>('preferSources', { required: true })
const emit = defineEmits<{
  /** A bulk edit went through: show it on the loaded tiles. */
  patched: [ids: string[], edit: Omit<BulkEdit, 'ids'>]
  credits: []
  collect: [target: { id?: string; create?: string }]
  uncollect: [id: string]
  /** Make a unit of what's picked. */
  makeUnit: []
  /** Make one song of what's picked. */
  makeSong: []
  /** Take what's picked out of this unit. */
  ununit: [id: string]
  favorite: [on: boolean]
  all: []
  /** Pick everything the search finds. */
  matchAll: []
  /** Open the editor for what's picked. */
  edit: []
  archive: []
  done: []
}>()

const bulkTag = ref('')
const moreOpen = ref(false)
const moreEl = ref<HTMLElement | null>(null)
function closeMoreOutside(e: Event) {
  if (e instanceof KeyboardEvent ? e.key === 'Escape' : !moreEl.value?.contains(e.target as Node)) {
    if (e instanceof KeyboardEvent) e.stopPropagation()
    moreOpen.value = false
  }
}
watch(moreOpen, (o) => {
  const on = o ? document.addEventListener : document.removeEventListener
  on.call(document, 'click', closeMoreOutside)
  on.call(document, 'keydown', closeMoreOutside, true)
})
onBeforeUnmount(() => {
  document.removeEventListener('click', closeMoreOutside)
  document.removeEventListener('keydown', closeMoreOutside, true)
})
/** Run a More item and close the menu. */
function pick(run: () => void) {
  moreOpen.value = false
  run()
}
const bulkBusy = ref(false)

/** One edit to many assets in one go. False if it failed. */
async function bulkEdit(ids: string[], edit: Omit<BulkEdit, 'ids'>): Promise<boolean> {
  if (!ids.length) return true
  bulkBusy.value = true
  try {
    await api.bulkAssets({ ids, ...edit })
  } catch (e) {
    showError(t('app-bulk-failed', { count: ids.length, error: (e as Error).message }))
    return false
  } finally {
    bulkBusy.value = false
  }
  emit('patched', ids, edit)
  return true
}
async function bulkTagEdit(remove: boolean) {
  const tag = bulkTag.value.trim().toLowerCase()
  const ids = [...props.checked]
  if (!tag || !ids.length) return
  // Undo only touches the assets this changed.
  const has = (id: string) => !!props.items.find((a) => a.id === id)?.tags.some((t) => t.tag === tag)
  const touched = ids.filter((id) => has(id) === remove)
  if (!(await bulkEdit(ids, remove ? { remove_tags: [tag] } : { add_tags: [tag] }))) return
  bulkTag.value = ''
  const undo = remove ? { add_tags: [tag] } : { remove_tags: [tag] }
  showOk(remove ? t('app-bulk-untagged', { tag, count: touched.length }) : t('app-bulk-tagged', { tag, count: ids.length }), {
    label: t('app-undo'),
    run: () => void bulkEdit(touched, undo),
  })
}
/** Every checked asset already gone over: the button then takes the mark off instead. */
const allReviewed = computed(() => props.checked.length > 0 && props.checked.every((id) => !!props.items.find((a) => a.id === id)?.reviewed_at))
async function bulkReviewed() {
  const ids = [...props.checked]
  const to = !allReviewed.value
  // Undo only touches the ones this changed.
  const touched = ids.filter((id) => !!props.items.find((a) => a.id === id)?.reviewed_at !== to)
  if (!(await bulkEdit(ids, { reviewed: to }))) return
  showOk(to ? t('app-bulk-reviewed', { count: ids.length }) : t('app-bulk-unreviewed', { count: ids.length }), {
    label: t('app-undo'),
    run: () => void bulkEdit(touched, { reviewed: !to }),
  })
}
/** Keep the checked assets' rule and AI tags as a person's. */
async function bulkAccept() {
  const ids = [...props.checked]
  if (await bulkEdit(ids, { accept_all_tags: true })) showOk(t('app-bulk-accepted', { count: ids.length }))
}
</script>

<template>
  <div class="selbar" :class="{ narrow }" role="region" :aria-label="t('app-selected-label')">
    <strong>{{ allMatching ? t('app-selected-all', { count: total }) : checked.length ? t('app-selected', { count: checked.length }) : t('app-pick-assets') }}</strong>
    <button v-if="allMatching && editor" type="button" class="btn" :title="t('app-edit-selected-title')" @click="emit('edit')">{{ t('app-edit-selected') }}</button>
    <template v-if="!allMatching">
      <a v-if="checked.length && !bagShown" class="btn primary" :href="zipUrl" download>{{ t('app-download-zip') }}</a>
      <template v-if="editor && !narrow">
        <form class="bulktag" @submit.prevent="bulkTagEdit(false)">
          <label class="visually-hidden" for="bulk-tag">{{ t('app-bulk-tag-label') }}</label>
          <input id="bulk-tag" v-model="bulkTag" class="field" :placeholder="t('app-bulk-tag-placeholder')" autocomplete="off" :disabled="bulkBusy || !checked.length" />
          <template v-if="bulkTag.trim()">
            <button class="btn" type="submit" :disabled="bulkBusy" :aria-busy="bulkBusy" :title="t('app-bulk-tag-add-title')">{{ t('app-bulk-tag-add') }}</button>
            <button class="btn" type="button" :disabled="bulkBusy" :title="t('app-bulk-tag-remove-title')" @click="bulkTagEdit(true)">{{ t('app-bulk-tag-remove') }}</button>
          </template>
        </form>
        <!-- Typing a tag makes room for Add and Remove. -->
        <CollectionPicker
          v-if="checked.length && !bulkTag.trim()"
          :collections="collections"
          up
          @add="(id) => emit('collect', { id })"
          @create="(name) => emit('collect', { create: name })"
        />
      </template>
      <div v-if="checked.length || editor" ref="moreEl" class="more">
        <button type="button" class="btn icon" :aria-label="t('app-more')" :title="t('app-more')" :aria-expanded="moreOpen" @click="moreOpen = !moreOpen">
          <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true"><circle cx="3.5" cy="8" r="1.4" fill="currentColor" /><circle cx="8" cy="8" r="1.4" fill="currentColor" /><circle cx="12.5" cy="8" r="1.4" fill="currentColor" /></svg>
        </button>
        <Transition name="pop">
        <div v-if="moreOpen" class="menu-items">
          <template v-if="editor && narrow">
            <form class="bulktag" @submit.prevent="bulkTagEdit(false)">
              <label class="visually-hidden" for="bulk-tag">{{ t('app-bulk-tag-label') }}</label>
              <input id="bulk-tag" v-model="bulkTag" class="field" :placeholder="t('app-bulk-tag-placeholder')" autocomplete="off" :disabled="bulkBusy || !checked.length" />
              <button class="btn" type="submit" :disabled="!bulkTag.trim() || bulkBusy" :aria-busy="bulkBusy" :title="t('app-bulk-tag-add-title')">{{ t('app-bulk-tag-add') }}</button>
              <button class="btn" type="button" :disabled="!bulkTag.trim() || bulkBusy" :title="t('app-bulk-tag-remove-title')" @click="bulkTagEdit(true)">{{ t('app-bulk-tag-remove') }}</button>
            </form>
            <CollectionPicker
              v-if="checked.length"
              :collections="collections"
              up
              @add="(id) => pick(() => emit('collect', { id }))"
              @create="(name) => pick(() => emit('collect', { create: name }))"
            />
          </template>
          <button v-if="editor && checked.length" type="button" :title="t('app-edit-selected-title')" @click="pick(() => emit('edit'))">{{ t('app-edit-selected') }}</button>
          <template v-if="editor">
            <button type="button" :disabled="bulkBusy || !checked.length" :title="allReviewed ? t('app-bulk-unreview-title') : t('app-bulk-review-title')" @click="pick(bulkReviewed)">
              {{ allReviewed ? t('app-bulk-unreview') : t('app-bulk-review') }}
            </button>
            <button type="button" :disabled="bulkBusy || !checked.length" :title="t('app-bulk-accept-title')" @click="pick(bulkAccept)">{{ t('app-bulk-accept') }}</button>
            <button v-if="filters.collection && checked.length" type="button" @click="pick(() => emit('uncollect', filters.collection!.id))">
              {{ t('app-remove-from-collection', { name: filters.collection.name }) }}
            </button>
            <button v-if="checked.length" type="button" :title="t('app-make-unit-title')" @click="pick(() => emit('makeUnit'))">{{ t('app-make-unit') }}</button>
            <button v-if="songable" type="button" :title="t('app-make-song-title')" @click="pick(() => emit('makeSong'))">{{ t('app-make-song') }}</button>
            <button v-if="filters.unit && checked.length" type="button" @click="pick(() => emit('ununit', filters.unit!.id))">
              {{ t('app-remove-from-unit', { name: filters.unit.name }) }}
            </button>
          </template>
          <button v-if="member && checked.length" type="button" @click="pick(() => emit('favorite', !allStarred))">
            {{ allStarred ? t('app-unfavorite') : t('app-favorite') }}
          </button>
          <template v-if="checked.length && !bagShown">
            <button type="button" :title="t('app-credits-title')" @click="pick(() => emit('credits'))">{{ t('app-credits') }}</button>
            <label v-if="withSource" class="srccheck" :title="t('app-prefer-sources-title')">
              <input v-model="preferSources" type="checkbox" /> {{ t('app-prefer-sources', { count: withSource }) }}
            </label>
          </template>
          <button v-if="canMatchAll && total > items.length" type="button" @click="pick(() => emit('matchAll'))">{{ t('app-select-matching', { count: total }) }}</button>
          <button v-else-if="checked.length < items.length" type="button" @click="pick(() => emit('all'))">{{ t('app-select-all', { count: items.length }) }}</button>
          <button v-if="editor" type="button" class="danger" :disabled="!checked.length || bulkBusy" :title="t('app-archive-selected-title')" @click="pick(() => emit('archive'))">{{ t('app-archive') }}</button>
        </div>
        </Transition>
      </div>
    </template>
    <!-- Beside the bag, its own button clears the selection. -->
    <button v-if="!bagShown" type="button" class="btn ghost icon" :aria-label="t('bag-clear')" :title="t('bag-clear')" @click="emit('done')">
      <svg viewBox="0 0 16 16" width="13" height="13" aria-hidden="true"><path d="m4 4 8 8M12 4l-8 8" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" /></svg>
    </button>
  </div>
</template>

<style scoped>
/* Over the bottom of the grid's own column, so it never covers the filters or a panel beside it. */
.selbar {
  grid-area: main; align-self: end; justify-self: center; z-index: 25;
  margin: 0 1rem 1rem; max-width: calc(100% - 2rem); min-width: 0;
  display: flex; align-items: center; gap: 0.6rem; flex-wrap: nowrap;
  padding: 0.5rem 0.5rem 0.5rem 1rem; border: 1px solid var(--muted); border-radius: var(--r-tile);
  background: var(--raised); box-shadow: 0 10px 30px var(--shadow); font-size: var(--step--1);
}
.selbar > strong { white-space: nowrap; }
.selbar > .btn { white-space: nowrap; flex: none; }
.bulktag { display: flex; gap: 0.35rem; min-width: 0; flex: 0 1 auto; }
.bulktag .field { width: 11rem; min-width: 5rem; flex: 0 1 11rem; padding: 0.35em 0.6em; }
.bulktag .btn, .selbar > :deep(.picker) { flex: none; }
.selbar :deep(.picker .btn) { white-space: nowrap; }
.icon { padding: 0.4em 0.5em; }
.more { position: relative; flex: none; }
.menu-items {
  position: absolute; right: 0; bottom: calc(100% + 0.6rem); z-index: 2; min-width: 13rem; padding: 0.3rem;
  display: flex; flex-direction: column; background: var(--raised); border: 1px solid var(--line);
  border-radius: var(--r-tile); box-shadow: var(--elev-3); transform-origin: bottom right;
}
.menu-items > button {
  border: 0; background: none; text-align: left; color: inherit; padding: 0.5rem 0.6rem; border-radius: var(--r-chip);
  cursor: pointer; white-space: nowrap; transition: background-color var(--dur-1);
}
.menu-items > button:hover:not(:disabled) { background: var(--panel); }
.menu-items > button:disabled { color: var(--faint); cursor: default; }
.menu-items > .danger { color: var(--danger); }
.menu-items .bulktag { padding: 0.3rem 0.3rem 0.5rem; border-bottom: 1px solid var(--line); margin-bottom: 0.3rem; }
.menu-items .bulktag .field { flex: 1; width: auto; }
.menu-items :deep(.picker) { padding: 0 0.3rem 0.4rem; }
.srccheck { display: flex; gap: 0.4rem; align-items: center; padding: 0.5em 0.7em; color: var(--muted); }
/* On a phone the menu spans the bar it opens from. */
.selbar.narrow .more { position: static; }
.selbar.narrow .menu-items { left: 0; right: 0; }
@media (max-width: 900px) {
  .selbar {
    position: fixed; left: 0.5rem; right: 0.5rem; bottom: 0.5rem; margin: 0; max-width: none; justify-self: stretch;
    gap: 0.5rem; justify-content: flex-end;
  }
  .selbar > strong { margin-right: auto; }
}
.pop-enter-from { translate: 0 4px; }
</style>
