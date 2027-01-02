<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue'
import {
  api, collectionCreditsUrl, collectionZipUrl, packCreditsUrl, packZipUrl, thumbUrl, type AssetKind, type Collection, type Pack, type Stats, type UnrealPackStatus,
} from '../api'
import { humanBytes } from '../format'
import { KIND_LABEL } from '../kinds'
import { confirmDialog, undoable } from '../ui'
import { archiveWithUndo } from '../archive'
import { may, mayEdit } from '../auth'
import { canDrawThumbs, cancelThumbRun, makePackThumbs, thumbRun } from '../browserThumbs'
import { motionFps } from '../motion2d'
import { language, t } from '../i18n'
import { lazy } from '../lazy'
import { prefs } from '../prefs'
import ShowcaseCover from './ShowcaseCover.vue'
import PackPanel from './PackPanel.vue'
// Only an editor opening a pack's store details needs the form.
const PackContextForm = lazy(() => import('./PackContextForm.vue'), () => t('app-lazy-pack-details'))

const props = defineProps<{ packs: Pack[]; stats: Stats | null; collections: Collection[] }>()

/** May change packs and collections (a guest is asked to sign in when they try). */
const editor = computed(() => mayEdit())

// Close an open "More" menu when clicking anywhere else.
function closeMenus(e: MouseEvent) {
  for (const d of document.querySelectorAll<HTMLDetailsElement>('.packs details.menu[open]')) {
    if (!d.contains(e.target as Node)) d.removeAttribute('open')
  }
}
// Esc closes an open menu and hands focus back to its button.
function escMenus(e: KeyboardEvent) {
  if (e.key !== 'Escape') return
  for (const d of document.querySelectorAll<HTMLDetailsElement>('.packs details.menu[open]')) {
    d.removeAttribute('open')
    d.querySelector('summary')?.focus()
  }
}
onMounted(() => {
  document.addEventListener('click', closeMenus)
  document.addEventListener('keydown', escMenus)
})
onBeforeUnmount(() => {
  document.removeEventListener('click', closeMenus)
  document.removeEventListener('keydown', escMenus)
})

// Deleted packs and collections vanish at once and only go from the server once their Undo toast runs out.
const hidden = reactive(new Set<string>())
/** Packs that just finished: their row flashes once so the moment doesn't go unnoticed. */
const justReady = reactive(new Set<string>())
const lastStatus = new Map<string, Pack['status']>()
watch(() => props.packs, (list) => {
  for (const p of list) {
    const was = lastStatus.get(p.id)
    if (was && was !== 'ready' && p.status === 'ready') {
      justReady.add(p.id)
      setTimeout(() => justReady.delete(p.id), 1600)
    }
    lastStatus.set(p.id, p.status)
  }
}, { immediate: true })
const visiblePacks = computed(() => props.packs.filter((p) => !hidden.has(p.id)))
const visibleCollections = computed(() => props.collections.filter((c) => !hidden.has(c.id)))

// ---- finding packs: words, what's in them, where they're at, where they came from, and an order.
const query = ref('')
const kind = ref<AssetKind | ''>('')
const state = ref<'' | 'working' | 'failed' | 'untagged' | 'unlicensed'>('')
/** A store's name, `none` for packs with no store page, or empty for any. */
const store = ref('')
type PackSort = 'created' | 'updated' | 'name' | 'size' | 'assets'
/** Which way round each order usually goes: names A to Z, everything else most first. */
const SORT_UP: Record<PackSort, boolean> = { created: false, updated: false, name: true, size: false, assets: false }
const sort = ref<PackSort>('created')
const sortUp = ref(false)
// Another order starts its usual way round.
watch(sort, (by) => (sortUp.value = SORT_UP[by]))
const sortWay = computed(() => {
  const up = sortUp.value
  switch (sort.value) {
    case 'name':
      return up ? t('app-sort-a-to-z') : t('app-sort-z-to-a')
    case 'size':
      return up ? t('packs-sort-smallest') : t('packs-sort-size')
    case 'assets':
      return up ? t('packs-sort-fewest') : t('packs-sort-assets')
    default:
      return up ? t('packs-sort-old') : t('packs-sort-new')
  }
})
const working = (p: Pack) => p.status === 'uploading' || p.status === 'ingesting' || p.status === 'analyzing'

/** Kinds some pack has, most common first, for the kind chips. */
const kindsPresent = computed(() => {
  const n = new Map<AssetKind, number>()
  for (const p of visiblePacks.value) {
    for (const [k, c] of Object.entries(p.kinds ?? {})) if (c) n.set(k as AssetKind, (n.get(k as AssetKind) ?? 0) + 1)
  }
  return [...n.entries()].sort((a, b) => b[1] - a[1]).map(([k]) => k)
})
const stores = computed(() => [...new Set(visiblePacks.value.map((p) => p.store).filter((s): s is string => !!s))].sort())
const filtering = computed(() => !!(query.value.trim() || kind.value || state.value || store.value))
function clearFinding() {
  query.value = ''
  kind.value = ''
  state.value = ''
  store.value = ''
}

const shown = computed(() => {
  // Every word has to turn up somewhere: the name, store, license, description or tags.
  const words = query.value.trim().toLowerCase().split(/\s+/).filter(Boolean)
  const list = visiblePacks.value.filter((p) => {
    if (kind.value && !p.kinds?.[kind.value]) return false
    if (state.value === 'working' && !working(p)) return false
    if (state.value === 'failed' && p.status !== 'failed') return false
    if (state.value === 'untagged' && (p.description || p.tags.length)) return false
    if (state.value === 'unlicensed' && (p.license?.trim() || p.license_tier)) return false
    if (store.value === 'none' ? !!p.store_url : store.value && p.store !== store.value) return false
    if (!words.length) return true
    const hay = [p.name, p.store, p.license, p.license_tier, p.description, ...p.tags].filter(Boolean).join(' ').toLowerCase()
    return words.every((w) => hay.includes(w))
  })
  // Each ascending; turned round for the other way.
  const by: Record<PackSort, (a: Pack, b: Pack) => number> = {
    created: (a, b) => a.created_at.localeCompare(b.created_at),
    updated: (a, b) => (a.updated_at || a.created_at).localeCompare(b.updated_at || b.created_at),
    name: (a, b) => a.name.localeCompare(b.name, language(), { numeric: true, sensitivity: 'base' }),
    size: (a, b) => a.total_bytes - b.total_bytes,
    assets: (a, b) => a.asset_count - b.asset_count,
  }
  const cmp = by[sort.value]
  return list.sort(sortUp.value ? cmp : (a, b) => cmp(b, a))
})

// Rows go into the page a batch at a time as the list scrolls, so a library of thousands of packs opens at once.
const BATCH = 40
const limit = ref(BATCH)
watch([query, kind, state, store, sort, sortUp], () => (limit.value = BATCH))
const rendered = computed(() => shown.value.slice(0, limit.value))
const moreEl = ref<HTMLElement | null>(null)
let moreObserver: IntersectionObserver | undefined
watch(moreEl, (el) => {
  moreObserver?.disconnect()
  if (!el) return
  moreObserver = new IntersectionObserver((entries) => {
    if (entries.some((e) => e.isIntersecting)) limit.value += BATCH
  }, { rootMargin: '1200px 0px' })
  moreObserver.observe(el)
})
onBeforeUnmount(() => moreObserver?.disconnect())

/** `v-focus`: take the keyboard when shown (the rename box). */
const vFocus = { mounted: (el: HTMLInputElement) => el.select() }

// Renaming a pack: searches, links and collections refer to it by id, so nothing else changes.
const renamingPack = ref<string | null>(null)
const packName = ref('')
function startPackRename(p: Pack) {
  renamingPack.value = p.id
  packName.value = p.name
}
async function savePackRename(p: Pack) {
  const name = packName.value.trim()
  renamingPack.value = null
  if (!name || name === p.name) return
  try {
    await api.renamePack(p.id, name)
    emit('changed')
  } catch (e) {
    emit('error', t('packs-rename-failed', { error: (e as Error).message }))
  }
}
const emit = defineEmits<{ browse: [Pack]; browseCollection: [Collection]; changed: []; error: [string] }>()

// Collections: rename inline, delete with a confirmation.
const renaming = ref<string | null>(null)
const nameDraft = ref('')
function startRename(c: Collection) {
  renaming.value = c.id
  nameDraft.value = c.name
}
async function saveRename(c: Collection) {
  const name = nameDraft.value.trim()
  renaming.value = null
  if (!name || name === c.name) return
  try {
    await api.updateCollection(c.id, { name })
    emit('changed')
  } catch (e) {
    emit('error', t('packs-rename-failed', { error: (e as Error).message }))
  }
}
function removeCollection(c: Collection) {
  undoable(t('packs-collection-deleted', { name: c.name }), {
    apply: () => hidden.add(c.id),
    revert: () => hidden.delete(c.id),
    commit: async () => {
      try {
        await api.deleteCollection(c.id)
        emit('changed')
      } catch (e) {
        hidden.delete(c.id)
        emit('error', t('packs-delete-failed', { error: (e as Error).message }))
      }
    },
  })
}

function statusText(status: Pack['status']): string {
  switch (status) {
    case 'uploading': return t('packs-status-uploading')
    case 'ingesting': return t('packs-status-ingesting')
    case 'analyzing': return t('packs-status-analyzing')
    case 'ready': return t('packs-status-ready')
    case 'failed': return t('packs-status-failed')
  }
  return status
}

function progress(p: Pack): number {
  return p.files_total ? Math.min(100, Math.round((p.files_done / p.files_total) * 100)) : 0
}

async function retag(p: Pack, llm: boolean) {
  try {
    await api.retagPack(p.id, llm ? { rules: false, llm: true } : { rules: true, llm: false })
    emit('changed')
  } catch (e) {
    emit('error', t('packs-retag-failed', { error: (e as Error).message }))
  }
}

async function readFiles(p: Pack) {
  try {
    await api.readPackFiles(p.id)
    emit('changed')
  } catch (e) {
    emit('error', t('packs-read-files-failed', { error: (e as Error).message }))
  }
}

// The store details form: one pack open at a time.
const editing = ref<string | null>(null)
function editContext(p: Pack) {
  editing.value = editing.value === p.id ? null : p.id
}

// Unreal conversion panel: one pack open at a time, like the store details.
const unrealOpen = ref<string | null>(null)
const unrealStatus = ref<UnrealPackStatus | null>(null)
const unrealOpts = reactive({ discard_originals: false, drop_unsupported: false })
const unrealBusy = ref(false)

async function openUnreal(p: Pack) {
  if (unrealOpen.value === p.id) {
    unrealOpen.value = null
    return
  }
  try {
    unrealStatus.value = await api.unrealStatus(p.id)
    unrealOpts.discard_originals = false
    unrealOpts.drop_unsupported = false
    unrealOpen.value = p.id
    editing.value = null
  } catch (e) {
    emit('error', t('packs-unreal-load-failed', { error: (e as Error).message }))
  }
}

async function convertUnreal(p: Pack) {
  if (unrealOpts.discard_originals && !(await confirmDialog({
    title: t('packs-unreal-discard-title'),
    body: t('packs-unreal-discard-body', { name: p.name }),
    confirm: t('packs-unreal-discard-confirm'),
    danger: true,
  }))) return
  unrealBusy.value = true
  try {
    await api.unrealConvert(p.id, { ...unrealOpts })
    unrealOpen.value = null
    emit('changed')
  } catch (e) {
    emit('error', t('packs-unreal-convert-failed', { error: (e as Error).message }))
  } finally {
    unrealBusy.value = false
  }
}

function unrealFact(p: Pack): string {
  const left = p.unreal_packages ?? 0
  const done = p.unreal_converted ?? 0
  if (!left) return t('packs-unreal-fact-converted', { done })
  if (!done) return t('packs-unreal-fact-packages', { left })
  return t('packs-unreal-fact-both', { done, left })
}

/** What a finished "Make thumbnails in this browser" run did. */
function thumbSummary(): string {
  const lead = thumbRun.done < thumbRun.total
    ? t('packs-thumbs-canceled', { done: thumbRun.done, total: thumbRun.total })
    : t('packs-thumbs-drew', { count: thumbRun.total })
  return thumbRun.failed
    ? t('packs-thumbs-result-failed', { lead, improved: thumbRun.improved, failed: thumbRun.failed })
    : t('packs-thumbs-result', { lead, improved: thumbRun.improved })
}

/** To the archive (Undo on the toast brings it back); it's deleted for good from there. */
async function archive(p: Pack) {
  hidden.add(p.id)
  const ok = await archiveWithUndo(t('packs-archived', { name: p.name, count: p.asset_count }), { packs: [p.id] }, () => {
    hidden.delete(p.id)
    emit('changed')
  })
  if (!ok) hidden.delete(p.id)
}

// ---- background work paused because the disk or memory ran out
const resuming = ref(false)
async function resume() {
  resuming.value = true
  try {
    await api.resumeJobs()
    emit('changed')
  } catch (e) {
    emit('error', (e as Error).message)
  } finally {
    resuming.value = false
  }
}

// ---- the cards
/** A phone shows the kind, status and store filters only once asked (Filters, with how many are set). */
const filtersOpen = ref(false)
const filtersSet = computed(() => [kind.value, state.value, store.value].filter(Boolean).length)
/** The packs found: how many, their assets and their size, above the cards. */
const summary = computed(() => {
  const list = shown.value
  return [
    t('packs-count', { count: list.length }),
    t('packs-assets', { count: list.reduce((n, p) => n + p.asset_count, 0) }),
    humanBytes(list.reduce((n, p) => n + p.total_bytes, 0)),
  ].join(' · ')
})
/** What a pack holds, most first, for the bar on its card. */
function kindsOf(p: Pack): { kind: AssetKind; count: number; label: string }[] {
  return Object.entries(p.kinds ?? {})
    .filter(([, n]) => n)
    .map(([k, n]) => ({ kind: k as AssetKind, count: n as number, label: `${KIND_LABEL[k as AssetKind] ?? k} ${n}` }))
    .sort((a, b) => b.count - a.count)
}
/** The pack whose details are open beside the cards, without going into it. */
const aboutId = ref<string | null>(null)
const about = computed(() => (aboutId.value ? props.packs.find((p) => p.id === aboutId.value) ?? null : null))
function escAbout(e: KeyboardEvent) {
  if (e.key === 'Escape' && aboutId.value) aboutId.value = null
}
onMounted(() => document.addEventListener('keydown', escAbout))
onBeforeUnmount(() => document.removeEventListener('keydown', escAbout))
function browseFromAbout(p: Pack) {
  aboutId.value = null
  emit('browse', p)
}
/** A card with something open in it (store details, the Unreal form, thumbnails being drawn) takes the whole row. */
const wide = (p: Pack) => editing.value === p.id || unrealOpen.value === p.id || thumbRun.packId === p.id
function licenseText(p: Pack): string {
  const license = p.license ?? t('packs-license-not-found')
  return p.license_tier ? t('packs-license-tier', { license, tier: p.license_tier }) : t('packs-license', { license })
}
</script>

<template>
  <div class="packs">
    <div v-if="stats?.paused" class="paused" role="alert">
      <div>
        <strong>{{ stats.paused.short === 'memory' ? t('packs-paused-memory') : stats.paused.short === 'cache' ? t('packs-paused-cache') : t('packs-paused-disk') }}</strong>
        <span>{{ stats.paused.short === 'cache' ? t('packs-paused-cache-what') : t('packs-paused-what') }}</span>
        <small :title="stats.paused.detail">{{ stats.paused.detail }}</small>
      </div>
      <button v-if="may('admin')" class="btn" type="button" :disabled="resuming" :aria-busy="resuming" @click="resume">{{ t('packs-paused-resume') }}</button>
    </div>
    <p v-if="stats?.blobs_bad" class="summary">
      <strong class="bad">{{ t('packs-blobs-bad', { count: stats.blobs_bad }) }}</strong>
    </p>

    <section v-if="visibleCollections.length" class="colsec" :aria-label="t('packs-collections')">
      <h2>
        <button type="button" class="col-head" :aria-expanded="!prefs.collectionsFolded" @click="prefs.collectionsFolded = !prefs.collectionsFolded">
          <svg viewBox="0 0 10 10" width="10" height="10" aria-hidden="true"><path d="M3 2l4 3-4 3" fill="none" stroke="currentColor" stroke-width="1.5" /></svg>
          {{ t('packs-collections') }}
          <span v-if="prefs.collectionsFolded" class="n mono">{{ visibleCollections.length }}</span>
        </button>
      </h2>
      <ul v-if="!prefs.collectionsFolded" class="cards cols">
        <li v-for="c in visibleCollections" :key="c.id" class="card">
          <button type="button" class="cover checker" :aria-label="t('packs-browse-named', { name: c.name })" tabindex="-1" @click="$emit('browseCollection', c)">
            <img
              v-for="(id, i) in c.preview"
              :key="id"
              :src="thumbUrl({ id })"
              :class="{ glyphs: c.preview_kinds?.[i] === 'font' }"
              alt=""
              loading="lazy"
            />
            <span v-if="!c.preview.length" class="cover-empty">{{ c.name.slice(0, 1) }}</span>
          </button>
          <div class="body">
            <form v-if="renaming === c.id" class="rename" @submit.prevent="saveRename(c)">
              <label class="visually-hidden" :for="`rename-${c.id}`">{{ t('packs-collection-name') }}</label>
              <input :id="`rename-${c.id}`" v-model="nameDraft" class="field" @keydown.esc="renaming = null" />
              <button class="btn primary" type="submit">{{ t('packs-save') }}</button>
              <button class="btn ghost" type="button" @click="renaming = null">{{ t('packs-cancel') }}</button>
            </form>
            <button v-else type="button" class="name" @click="$emit('browseCollection', c)">{{ c.name }}</button>
            <p class="note" :title="c.description || undefined">{{ c.description }}</p>
            <p class="facts">{{ t('packs-assets', { count: c.asset_count }) }} · {{ humanBytes(c.total_bytes) }}</p>
            <div class="actions">
              <a v-if="c.asset_count" class="btn ghost small" :href="collectionZipUrl(c.id)">{{ t('packs-collection-download') }}</a>
              <a v-if="c.asset_count" class="btn ghost small" :href="collectionCreditsUrl(c.id)" download="CREDITS.md" :title="t('packs-collection-credits-title')">{{ t('packs-collection-credits') }}</a>
              <template v-if="editor">
                <button class="btn ghost small" type="button" @click="startRename(c)">{{ t('packs-rename') }}</button>
                <button class="btn ghost small danger" type="button" @click="removeCollection(c)">{{ t('packs-delete') }}</button>
              </template>
            </div>
          </div>
        </li>
      </ul>
      <h2>{{ t('packs-packs') }}</h2>
    </section>

    <p v-if="visiblePacks.length === 0" class="empty">{{ t('packs-empty') }}</p>
    <div v-else class="finder" :class="{ open: filtersOpen }" role="search">
      <label class="visually-hidden" for="pack-q">{{ t('packs-find') }}</label>
      <input id="pack-q" v-model="query" class="field q" type="search" :placeholder="t('packs-find-placeholder')" />
      <button type="button" class="btn ghost filters-toggle" :aria-expanded="filtersOpen" @click="filtersOpen = !filtersOpen">
        {{ t('app-filters') }}<span v-if="filtersSet" class="count">{{ filtersSet }}</span>
      </button>
      <div class="filters">
        <template v-if="kindsPresent.length > 1">
          <label class="visually-hidden" for="pack-kind">{{ t('packs-with-kind') }}</label>
          <select id="pack-kind" v-model="kind" class="field">
            <option value="">{{ t('packs-kind-any') }}</option>
            <option v-for="k in kindsPresent" :key="k" :value="k">{{ KIND_LABEL[k] }}</option>
          </select>
        </template>
        <label class="visually-hidden" for="pack-state">{{ t('packs-state') }}</label>
        <select id="pack-state" v-model="state" class="field">
          <option value="">{{ t('packs-state-any') }}</option>
          <option value="working">{{ t('packs-state-working') }}</option>
          <option value="failed">{{ t('packs-state-failed') }}</option>
          <option value="untagged">{{ t('packs-state-untagged') }}</option>
          <option value="unlicensed">{{ t('packs-state-unlicensed') }}</option>
        </select>
        <label class="visually-hidden" for="pack-store">{{ t('packs-store') }}</label>
        <select id="pack-store" v-model="store" class="field">
          <option value="">{{ t('packs-store-any') }}</option>
          <option v-for="s in stores" :key="s" :value="s">{{ t('packs-store-from', { store: s }) }}</option>
          <option value="none">{{ t('packs-store-none') }}</option>
        </select>
      </div>
      <div class="order">
        <label class="visually-hidden" for="pack-sort">{{ t('packs-sort') }}</label>
        <select id="pack-sort" v-model="sort" class="field">
          <option value="created">{{ t('app-sort-created') }}</option>
          <option value="updated">{{ t('app-sort-updated') }}</option>
          <option value="name">{{ t('app-sort-name') }}</option>
          <option value="size">{{ t('app-sort-size') }}</option>
          <option value="assets">{{ t('packs-sort-count') }}</option>
        </select>
        <button type="button" class="btn ghost sort-way" :title="sortWay" :aria-label="sortWay" @click="sortUp = !sortUp">
          <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
            <path v-if="sortUp" d="M5 13V3M2.5 5.5 5 3l2.5 2.5M9.5 4h4M9.5 8h3M9.5 12h1.5" />
            <path v-else d="M5 3v10M2.5 10.5 5 13l2.5-2.5M9.5 4h1.5M9.5 8h3M9.5 12h4" />
          </svg>
        </button>
      </div>
    </div>
    <p v-if="visiblePacks.length && shown.length" class="tally">
      <template v-if="filtering"><span>{{ t('packs-shown-of', { shown: shown.length, total: visiblePacks.length }) }}</span> · </template>{{ summary }}
      <button v-if="filtering" type="button" class="linkish" @click="clearFinding">{{ t('packs-clear') }}</button>
    </p>
    <p v-if="visiblePacks.length && !shown.length" class="empty">
      {{ t('packs-no-match') }} <button type="button" class="linkish" @click="clearFinding">{{ t('packs-clear-all') }}</button>
    </p>

    <ul class="cards">
      <li v-for="p in rendered" :key="p.id" class="card" :class="[`st-${p.status}`, { flash: justReady.has(p.id), wide: wide(p) }]">
        <button type="button" class="cover checker" :aria-label="t('packs-browse-named', { name: p.name })" tabindex="-1" @click="$emit('browse', p)">
          <ShowcaseCover v-if="p.showcase?.length" class="whole" :ids="p.showcase" />
          <img
            v-for="(id, i) in p.showcase?.length ? [] : p.preview"
            :key="id"
            :src="thumbUrl({ id })"
            :class="{ glyphs: p.preview_kinds?.[i] === 'font' }"
            alt=""
            loading="lazy"
          />
          <span v-if="!p.preview.length" class="cover-empty">{{ p.name.slice(0, 1) }}</span>
          <span v-if="p.status !== 'ready' || justReady.has(p.id)" class="status">{{ statusText(p.status) }}</span>
          <span
            v-if="working(p)"
            class="bar"
            :class="{ indeterminate: !p.files_total }"
            role="progressbar"
            :aria-valuenow="p.files_total ? progress(p) : undefined"
            aria-valuemin="0"
            aria-valuemax="100"
          ><span :style="{ width: `${progress(p)}%` }" /></span>
        </button>
        <div class="body">
          <form v-if="renamingPack === p.id" class="rename" @submit.prevent="savePackRename(p)">
            <label class="visually-hidden" :for="`prename-${p.id}`">{{ t('packs-pack-name') }}</label>
            <input :id="`prename-${p.id}`" v-model="packName" v-focus class="field" maxlength="200" @keydown.esc="renamingPack = null" />
            <button class="btn primary" type="submit">{{ t('packs-save') }}</button>
            <button class="btn ghost" type="button" @click="renamingPack = null">{{ t('packs-cancel') }}</button>
          </form>
          <div v-else class="head">
            <button type="button" class="name" :title="p.name" @click="$emit('browse', p)">{{ p.name }}</button>
          </div>
          <p class="facts">{{ t('packs-assets', { count: p.asset_count }) }} · {{ humanBytes(p.total_bytes) }}</p>
          <div v-if="kindsOf(p).length" class="kinds" role="img" :aria-label="kindsOf(p).map((k) => k.label).join(', ')">
            <span v-for="k in kindsOf(p)" :key="k.kind" :style="{ flexGrow: k.count, background: `var(--k-${k.kind})` }" :title="k.label" />
          </div>
          <div v-else class="kinds" aria-hidden="true" />
          <!-- One line, always there, so every card is the same size: what went wrong, or what the pack is. -->
          <p class="note" :class="{ error: p.error }" :title="p.error || p.description || undefined">{{ p.error || p.description }}</p>
          <div v-if="thumbRun.packId === p.id" class="thumbrun" role="status">
            <template v-if="thumbRun.running">
              <span>
                {{ thumbRun.total ? t('packs-thumbs-drawing-count', { done: thumbRun.done, total: thumbRun.total }) : t('packs-thumbs-drawing') }}
                <span v-if="thumbRun.current" class="dim">{{ thumbRun.current }}</span>
              </span>
              <button class="btn ghost" type="button" @click="cancelThumbRun">{{ t('packs-cancel') }}</button>
              <div class="bar" :class="{ indeterminate: !thumbRun.total }" role="progressbar" aria-valuemin="0" aria-valuemax="100"
                :aria-valuenow="thumbRun.total ? Math.round((thumbRun.done / thumbRun.total) * 100) : undefined">
                <span :style="{ width: `${thumbRun.total ? (thumbRun.done / thumbRun.total) * 100 : 0}%` }" />
              </div>
            </template>
            <template v-else>
              <span v-if="thumbRun.error" class="bad">{{ t('packs-thumbs-stopped', { error: thumbRun.error }) }}</span>
              <span v-else-if="!thumbRun.total">{{ t('packs-thumbs-none') }}</span>
              <span v-else>{{ thumbSummary() }}</span>
              <button class="btn ghost" type="button" @click="thumbRun.packId = ''">{{ t('packs-dismiss') }}</button>
            </template>
          </div>
          <div class="foot">
            <span class="where">
              <span>{{ licenseText(p) }}</span>
              <span v-if="p.store">
                {{ t('packs-from-before') }} <a v-if="p.store_url" :href="p.store_url" target="_blank" rel="noopener noreferrer">{{ p.store }}</a><template v-else>{{ p.store }}</template>{{ t('packs-from-after') }}
              </span>
              <span v-if="p.unreal_packages || p.unreal_converted">{{ unrealFact(p) }}</span>
            </span>
            <button type="button" class="btn ghost icon" :aria-label="t('packs-about-named', { name: p.name })" :title="t('pack-panel-label')" :aria-pressed="aboutId === p.id" @click="aboutId = aboutId === p.id ? null : p.id">
              <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round">
                <circle cx="8" cy="8" r="6" /><path d="M8 7.2v3.8" /><circle cx="8" cy="5" r="0.5" fill="currentColor" />
              </svg>
            </button>
            <a class="btn ghost icon" :href="packZipUrl(p.id)" :aria-label="t('packs-download')" :title="t('packs-download')">
              <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">
                <path d="M8 2.5v8M4.5 7 8 10.5 11.5 7M3 13.5h10" />
              </svg>
            </a>
            <details class="menu">
              <summary class="btn ghost icon" :aria-label="t('packs-more-named', { name: p.name })" :title="t('packs-more')">
                <svg viewBox="0 0 16 16" width="15" height="15" aria-hidden="true" fill="currentColor"><circle cx="3.5" cy="8" r="1.4" /><circle cx="8" cy="8" r="1.4" /><circle cx="12.5" cy="8" r="1.4" /></svg>
              </summary>
              <div class="menu-items" @click="($event.currentTarget as HTMLElement).closest('details')?.removeAttribute('open')">
                <template v-if="editor">
                  <button type="button" :aria-expanded="editing === p.id" @click="editContext(p)">{{ t('packs-store-details') }}</button>
                  <button type="button" @click="startPackRename(p)">{{ t('packs-rename-more') }}</button>
                  <button type="button" :disabled="p.status !== 'ready' && p.status !== 'failed'" @click="retag(p, false)">
                    {{ t('packs-retag-rules') }}
                  </button>
                  <button v-if="stats?.llm_enabled" type="button" :disabled="p.status !== 'ready'" @click="retag(p, true)">
                    {{ t('packs-retag-llm') }}
                  </button>
                  <button
                    v-if="canDrawThumbs() && (!p.kinds || p.kinds.model || p.kinds.animation || p.kinds.vector || (motionFps() && p.kinds.texture))"
                    type="button"
                    :disabled="thumbRun.running || p.status !== 'ready'"
                    :title="t('packs-make-thumbs-title')"
                    @click="makePackThumbs(p.id, p.name)"
                  >
                    {{ t('packs-make-thumbs') }}
                  </button>
                  <button type="button" :disabled="p.status !== 'ready'" @click="readFiles(p)">
                    {{ t('packs-read-files') }}
                  </button>
                </template>
                <a :href="packCreditsUrl(p.id)" download="CREDITS.md" :title="t('packs-credits-title')">{{ t('packs-credits') }}</a>
                <button v-if="editor && (p.unreal_packages || p.unreal_converted)" type="button" @click="openUnreal(p)">
                  {{ t('packs-unreal-open') }}
                </button>
                <button v-if="editor" type="button" class="danger" @click="archive(p)">{{ t('packs-archive') }}</button>
              </div>
            </details>
          </div>
          <form v-if="unrealOpen === p.id && unrealStatus" class="context unreal" @submit.prevent="convertUnreal(p)">
            <p class="hint">{{ t('packs-unreal-intro') }}</p>
            <ul class="ustats">
              <li><strong>{{ unrealStatus.converted }}</strong> {{ unrealStatus.originals_kept ? t('packs-unreal-converted-kept', { count: unrealStatus.converted, kept: unrealStatus.originals_kept }) : t('packs-unreal-converted', { count: unrealStatus.converted }) }}</li>
              <li v-if="unrealStatus.pending"><strong>{{ unrealStatus.pending }}</strong> {{ t('packs-unreal-pending', { count: unrealStatus.pending }) }}</li>
              <li v-if="unrealStatus.needs_editor"><strong>{{ unrealStatus.needs_editor }}</strong> {{ t('packs-unreal-needs-editor', { count: unrealStatus.needs_editor }) }}</li>
              <li v-if="unrealStatus.unsupported"><strong>{{ unrealStatus.unsupported }}</strong> {{ t('packs-unreal-unsupported', { count: unrealStatus.unsupported }) }}</li>
              <li v-if="unrealStatus.failed" class="bad"><strong>{{ unrealStatus.failed }}</strong> {{ t('packs-unreal-failed', { count: unrealStatus.failed }) }}</li>
            </ul>
            <details v-if="unrealStatus.reasons.length">
              <summary>{{ t('packs-unreal-reasons') }}</summary>
              <ul class="reasons">
                <li v-for="[why, n] in unrealStatus.reasons" :key="why"><span class="mono">{{ n }}×</span> {{ why }}</li>
              </ul>
            </details>
            <p v-if="unrealStatus.needs_editor" class="hint">
              {{ t('packs-unreal-editor-before') }}
              <span class="mono">{{ t('packs-unreal-editor-command') }}</span>{{ t('packs-unreal-editor-after') }}
            </p>
            <label class="check">
              <input v-model="unrealOpts.discard_originals" type="checkbox" />
              <span>{{ t('packs-unreal-discard') }}<small>{{ t('packs-unreal-discard-hint') }}</small></span>
            </label>
            <label class="check">
              <input v-model="unrealOpts.drop_unsupported" type="checkbox" />
              <span>{{ t('packs-unreal-drop') }}<small>{{ t('packs-unreal-drop-hint') }}</small></span>
            </label>
            <div class="actions">
              <button class="btn primary" type="submit" :disabled="unrealBusy">{{ t('packs-unreal-convert') }}</button>
              <button class="btn ghost" type="button" @click="unrealOpen = null">{{ t('packs-cancel') }}</button>
            </div>
          </form>
          <PackContextForm
            v-if="editing === p.id"
            :pack="p"
            :llm="!!stats?.llm_enabled"
            @close="editing = null"
            @changed="emit('changed')"
            @error="(m) => emit('error', m)"
          />
        </div>
      </li>
    </ul>
    <div v-if="rendered.length < shown.length" ref="moreEl" class="loading-more" aria-hidden="true" />
    <Transition name="sheet">
      <div v-if="about" class="sheet" @click.self="aboutId = null">
        <PackPanel :pack="about" kind="" :tags="[]" browsable @close="aboutId = null" @kind="browseFromAbout(about)" @tag="browseFromAbout(about)" @browse="browseFromAbout(about)" />
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.packs { padding: 1.25rem 1.5rem 3rem; }
.paused {
  display: flex; align-items: center; gap: 1rem; margin: 0 0 1rem; padding: 0.7rem 0.9rem;
  border: 1px solid color-mix(in srgb, var(--danger) 55%, var(--line)); border-radius: var(--r-tile);
  background: color-mix(in srgb, var(--danger) 10%, var(--panel)); font-size: var(--step--1);
}
.paused > div { display: flex; flex-direction: column; gap: 0.15rem; flex: 1; min-width: 0; }
.paused strong { color: var(--danger); }
.paused small { color: var(--faint); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.paused .btn { flex: none; }
.summary { margin: 0 0 1.25rem; color: var(--muted); font-size: var(--step--1); max-width: 75ch; }
.bad { color: var(--danger); }
.empty { color: var(--muted); }
ul { list-style: none; margin: 0; padding: 0; }

/* ---- Finding: one row on a wide screen; on a phone the filters wait behind their button. Every control in it is
   the same compact height. */
.finder { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem; margin-bottom: 0.6rem; --row: 2rem; }
.finder .field, .finder .btn { width: auto; height: var(--row); padding-block: 0; font-size: var(--step--1); }
.finder select.field { padding-inline-end: 1.8rem; }
.finder .q { flex: 1 1 16rem; min-width: 0; max-width: 32rem; }
.filters, .order { display: flex; gap: 0.5rem; align-items: center; }
.order { margin-left: auto; }
.filters-toggle { display: none; flex: none; }
.filters-toggle .count {
  display: inline-grid; place-items: center; min-width: 1.2rem; height: 1.2rem; margin-left: 0.4rem; padding: 0 0.3rem;
  border-radius: 999px; background: var(--text); color: var(--bg); font-size: 0.7rem; font-weight: 700;
}
.finder .sort-way { flex: none; width: var(--row); padding: 0; display: inline-grid; place-items: center; color: var(--muted); }
.tally { margin: 0 0 1rem; color: var(--muted); font-size: var(--step--1); }
.tally .linkish { margin-left: 0.4rem; }

/* ---- The cards */
.cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 1.5rem 1.25rem; }
.card { display: flex; flex-direction: column; gap: 0.6rem; min-width: 0; }
.body { display: flex; flex-direction: column; gap: 0.35rem; flex: 1; min-width: 0; }
.cover {
  position: relative; width: 100%; aspect-ratio: 4 / 3; padding: 0; border: 1px solid var(--line); border-radius: var(--r-tile);
  overflow: hidden; cursor: pointer; display: grid; grid-template-columns: 1fr 1fr; grid-auto-rows: 1fr; gap: 1px;
  background-color: var(--line); transition: border-color var(--dur-1), box-shadow var(--dur-2), translate var(--dur-2) var(--ease-out);
}
.cover:hover { border-color: var(--muted); box-shadow: var(--elev-2); translate: 0 -2px; }
.cover img { width: 100%; height: 100%; min-height: 0; object-fit: cover; background: var(--check-a); }
.cover img:only-of-type { grid-column: 1 / -1; grid-row: 1 / -1; object-fit: contain; }
.cover img:first-of-type:nth-last-of-type(2), .cover img:first-of-type:nth-last-of-type(2) ~ img { grid-row: 1 / -1; }
.cover img:first-of-type:nth-last-of-type(3) { grid-row: 1 / -1; }
.cover .whole { grid-column: 1 / -1; grid-row: 1 / -1; }
.cover-empty {
  grid-column: 1 / -1; grid-row: 1 / -1; display: grid; place-items: center; background: var(--panel);
  font-size: 2.5rem; font-weight: 700; color: var(--faint); font-variation-settings: 'CASL' 1;
}
/* Only a pack that isn't ready says where it's at, over its cover. */
.status {
  position: absolute; top: 0.5rem; left: 0.5rem; max-width: calc(100% - 1rem); padding: 0.15rem 0.55rem; border-radius: 999px;
  background: var(--raised); box-shadow: var(--elev-1); font-size: var(--step--1); color: var(--muted);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.st-ready .status { color: var(--ok); }
.st-failed .status { color: var(--danger); }
.cover > .bar { position: absolute; left: 0; right: 0; bottom: 0; border-radius: 0; }
.head { display: flex; align-items: baseline; gap: 0.5rem; min-width: 0; }
.name {
  min-width: 0; border: 0; background: none; padding: 0; cursor: pointer; text-align: left; color: var(--text);
  font-size: var(--step-0); font-weight: 650; font-variation-settings: 'CASL' 0.4; line-height: 1.25;
  max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.name:hover { text-decoration: underline; }
.facts {
  margin: 0; font-size: var(--step--1); color: var(--muted); font-variant-numeric: tabular-nums;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
/* What's in the pack, by kind, as one bar. */
.kinds { display: flex; flex: none; gap: 2px; height: 5px; border-radius: 3px; overflow: hidden; }
.kinds span { flex-basis: 0; min-width: 4px; }
.note {
  margin: 0; min-height: 1lh; color: var(--muted); font-size: var(--step--1);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.note.error { color: var(--danger); }
.foot { display: flex; align-items: center; gap: 0.15rem; margin-top: auto; }
.where {
  flex: 1; min-width: 0; font-size: var(--step--1); color: var(--muted);
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.where > span + span::before { content: ' · '; }
.where a { color: inherit; }
.btn.icon { flex: none; display: inline-grid; place-items: center; width: 2rem; height: 2rem; padding: 0; border-color: transparent; color: var(--muted); }
.btn.icon:hover, .menu[open] > .btn.icon, .btn.icon[aria-pressed='true'] { border-color: var(--line); color: var(--text); }
.btn.small { padding: 0.2rem 0.55rem; font-size: var(--step--1); }

/* A card with something open in it spans the row: its cover beside what's open. */
.card.wide { grid-column: 1 / -1; display: grid; grid-template-columns: minmax(180px, 260px) 1fr; gap: 1.25rem; align-items: start; }

.colsec h2 { margin: 0.25rem 0 0.75rem; font-size: var(--step-0); font-weight: 650; color: var(--muted); }
.colsec h2 + .cols { margin-bottom: 2rem; }
.col-head {
  display: inline-flex; align-items: center; gap: 0.4rem; padding: 0; border: 0; background: none; cursor: pointer;
  font: inherit; color: inherit; text-align: left;
}
.col-head:hover { color: var(--text); }
.col-head svg { transition: rotate 0.12s; }
.col-head[aria-expanded='true'] svg { rotate: 90deg; }
.col-head .n { font-size: var(--step--1); font-weight: 400; }
.cols { grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); }
.actions { display: flex; flex-wrap: wrap; gap: 0.3rem; }
.rename { display: flex; flex-wrap: wrap; gap: 0.4rem; }
.rename .field { flex: 1 1 10rem; min-width: 0; }

.menu { position: relative; flex: none; }
.menu summary { list-style: none; }
.menu summary::-webkit-details-marker { display: none; }
.menu-items {
  position: absolute; top: calc(100% + 4px); right: 0; z-index: 5; min-width: 13rem; padding: 0.3rem;
  display: flex; flex-direction: column; background: var(--raised); border: 1px solid var(--line);
  border-radius: var(--r-tile); box-shadow: var(--elev-3); transform-origin: top right;
}
.menu[open] .menu-items { animation: menu-in var(--dur-3) var(--ease-pop); }
@keyframes menu-in { from { opacity: 0; scale: 0.95; translate: 0 -4px; } }
.menu-items button, .menu-items a {
  border: 0; background: none; text-align: left; padding: 0.45rem 0.6rem; border-radius: var(--r-chip);
  cursor: pointer; font-size: var(--step--1); color: inherit; text-decoration: none; transition: background-color var(--dur-1);
}
.menu-items button:hover:not(:disabled), .menu-items a:hover { background: var(--panel); }
.menu-items button:disabled { opacity: 0.5; cursor: default; }
.menu-items .danger { color: var(--danger); }
.linkish { border: 0; background: none; padding: 0; color: var(--accent); cursor: pointer; text-decoration: underline; font: inherit; }
.loading-more { height: 1px; }
/* A pack's details, over the right edge of the cards. */
.sheet { position: fixed; inset: 0; z-index: 30; display: flex; justify-content: flex-end; background: color-mix(in srgb, black 25%, transparent); }
.sheet > .pack-panel { width: min(26rem, 100%); box-shadow: var(--elev-3); }
.sheet-enter-active, .sheet-leave-active { transition: opacity var(--dur-2); }
.sheet-enter-active > .pack-panel, .sheet-leave-active > .pack-panel { transition: translate var(--dur-2) var(--ease-out); }
.sheet-enter-from, .sheet-leave-to { opacity: 0; }
.sheet-enter-from > .pack-panel, .sheet-leave-to > .pack-panel { translate: 2rem 0; }

.bar { display: block; height: 4px; background: var(--raised); border-radius: 2px; overflow: hidden; }
.bar span {
  position: relative; display: block; height: 100%; background: var(--k-texture); border-radius: inherit; overflow: hidden;
  transition: width 0.5s var(--ease-out);
}
/* A sheen sweeps along the filled part so a slow import still looks alive. */
.bar span::after {
  content: ''; position: absolute; inset: 0; translate: -100% 0;
  background: linear-gradient(90deg, transparent, color-mix(in srgb, white 45%, transparent), transparent);
  animation: sheen 1.6s var(--ease-in-out) infinite;
}
@keyframes sheen { to { translate: 100% 0; } }
/* No file count yet: a segment slides back and forth instead of a bar stuck at zero. */
.bar.indeterminate span { width: 35% !important; animation: indeterminate 1.3s var(--ease-in-out) infinite alternate; }
.bar.indeterminate span::after { display: none; }
@keyframes indeterminate { from { translate: -10% 0; } to { translate: 195% 0; } }
/* A pack that just finished glows once and says Ready for a moment. */
.card.flash .cover { animation: ready-flash 1.6s var(--ease-out); }
.card.flash .status { animation: ready-pop var(--dur-3) var(--ease-pop); }
@keyframes ready-flash { from { box-shadow: 0 0 0 3px color-mix(in srgb, var(--ok) 45%, transparent); } }
@keyframes ready-pop { from { scale: 0.6; opacity: 0; } }

.thumbrun {
  display: flex; flex-wrap: wrap; align-items: center; gap: 0.35rem 0.75rem; padding: 0.45rem 0.6rem;
  border: 1px solid var(--line); border-radius: var(--r-chip); background: var(--raised); font-size: var(--step--1);
}
.thumbrun > span { flex: 1; min-width: 0; }
.thumbrun .dim { display: block; color: var(--faint); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.thumbrun .bar { flex-basis: 100%; }
.thumbrun .bad { color: var(--danger); }
.context {
  display: flex; flex-direction: column; gap: 0.7rem; margin-top: 0.3rem; padding: 0.9rem 1rem;
  border: 1px solid var(--line); border-radius: var(--r-tile); background: var(--raised);
}
.context label { display: flex; flex-direction: column; gap: 0.3rem; font-size: var(--step--1); color: var(--muted); }
.hint { margin: 0; font-size: var(--step--1); color: var(--muted); max-width: 70ch; }
.ustats { display: flex; flex-direction: row; flex-wrap: wrap; gap: 0.3rem 1.25rem; font-size: var(--step--1); color: var(--muted); }
.ustats strong { color: var(--text); font-variant-numeric: tabular-nums; }
.reasons { display: flex; flex-direction: column; gap: 0.2rem; margin-top: 0.4rem; font-size: var(--step--1); color: var(--muted); }
.context .check { flex-direction: row; align-items: flex-start; gap: 0.55rem; color: var(--text); cursor: pointer; }
.check input { margin-top: 0.2rem; }
.check small { display: block; color: var(--muted); }

@media (max-width: 720px) {
  .packs { padding: 1rem 0.75rem 3rem; }
  .finder .q { flex-basis: 100%; max-width: none; }
  .filters-toggle { display: inline-flex; align-items: center; }
  .filters { display: none; flex-basis: 100%; flex-wrap: wrap; order: 1; }
  .finder.open .filters { display: flex; }
  .filters .field { flex: 1 1 9rem; }
  .cards, .cols { grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); gap: 1.25rem 0.75rem; }
  .card.wide { display: flex; }
}
</style>
