<script setup lang="ts">
// A song's parts, on the song and on each of them: what each is, playable one by one, and (for editors) put right here:
// what a part is, which files belong, and the files that may.
import { computed, ref, watch } from 'vue'
import { api, type Asset, type SongInfo, type SongPart, type SongSection } from '../api'
import { formatDuration } from '../format'
import { t } from '../i18n'
import { partPlayable as playable, player, toggle } from '../player'
import { isSongAsset, partLabel, SONG_SECTIONS, sectionName } from '../songs'
import { showOk } from '../ui'

const props = defineProps<{ asset: Asset; editor: boolean }>()
const emit = defineEmits<{
  open: [id: string]
  error: [message: string]
  /** Its song, or the one it was in, changed: show this asset now. */
  changed: [id: string]
}>()

const song = computed(() => props.asset.song ?? null)
const maybe = computed(() => props.asset.song_suggestions ?? [])
const maybeWith = computed(() => props.asset.song_suggested_with ?? null)
/** Room for the parts of a song whose full record is still on its way, so what's below doesn't jump. */
const awaited = computed(() => (!song.value && isSongAsset(props.asset) ? Number(props.asset.meta.song_parts) : 0))

const playing = (p: SongPart) => player.id === p.id && player.playing

// ------------------------------------------------------------------ changes

const busy = ref(false)
async function change(run: () => Promise<string>, done?: () => void) {
  if (busy.value) return
  busy.value = true
  try {
    const open = await run()
    done?.()
    emit('changed', open)
  } catch (e) {
    emit('error', t('song-change-failed', { error: (e as Error).message }))
  } finally {
    busy.value = false
  }
}

/** Put parts taken out back as they were; a song that's gone is made again. */
async function putBack(was: SongInfo, parts: SongPart[]): Promise<string> {
  const gone = was.parts.length - parts.length < 2
  const back = gone ? was.parts : parts
  const s = await api.groupSong(gone ? back.map((p) => p.id) : [was.id, ...back.map((p) => p.id)], gone ? was.name : undefined)
  return (await api.songParts(s.id, back)).id
}
function takeOut(p: SongPart) {
  const was = song.value!
  // The song itself goes with its last but one part.
  const stays = isSongAsset(props.asset) && was.parts.length < 3 ? was.parts.find((x) => x.id !== p.id)!.id : props.asset.id
  void change(
    async () => {
      await api.songApart([p.id])
      return stays
    },
    () => showOk(t('song-taken-out', { name: p.name }), { label: t('asset-undo'), run: () => void change(() => putBack(was, [p])) }),
  )
}
function ungroup() {
  const was = song.value!
  void change(
    async () => {
      await api.songApart([was.id])
      return isSongAsset(props.asset) ? was.parts[0].id : props.asset.id
    },
    () => showOk(t('song-ungrouped', { name: was.name }), { label: t('asset-undo'), run: () => void change(() => putBack(was, was.parts)) }),
  )
}
/** Take up a suggestion: `p` and this asset's song, or the two of them, are one. */
function add(p: SongPart) {
  void change(async () => {
    const s = await api.groupSong([song.value?.id ?? props.asset.id, p.id])
    showOk(t('song-made', { name: s.name }))
    return s.id
  })
}
/** Turn one down: `id`, the file in doubt, stays on its own. */
function turnDown(id: string) {
  void change(async () => {
    await api.songApart([id])
    return props.asset.id
  })
}

// ------------------------------------------------------------------ saying what each part is

interface Draft { id: string; name: string; section: SongSection | ''; number: number | ''; version: string; layer: string }
const drafts = ref<Draft[] | null>(null)
watch(() => props.asset.id, () => (drafts.value = null))
const draftOf = (p: SongPart): Draft => ({
  id: p.id, name: p.name, section: p.section ?? '', number: p.number ?? '', version: p.version ?? '', layer: p.layer ?? '',
})
function edit() {
  drafts.value = song.value!.parts.map(draftOf)
}
function save() {
  const was = new Map(song.value!.parts.map((p) => [p.id, JSON.stringify(draftOf(p))]))
  const parts = drafts.value!
    .filter((d) => was.get(d.id) !== JSON.stringify(d))
    .map((d) => ({
      id: d.id,
      section: d.section || null,
      number: d.number === '' ? null : d.number,
      version: d.version.trim() || null,
      layer: d.layer.trim() || null,
    }))
  if (!parts.length) {
    drafts.value = null
    return
  }
  void change(async () => {
    await api.songParts(song.value!.id, parts)
    return props.asset.id
  }, () => (drafts.value = null))
}
</script>

<template>
  <section v-if="song || awaited" class="song" data-testid="song" :style="awaited ? { minHeight: `${awaited * 2.35 + 1.8}rem` } : undefined">
    <template v-if="song">
      <div class="head">
        <h3 v-if="song.id === asset.id">{{ t('song-parts') }}</h3>
        <h3 v-else>
          {{ t('song-part-of') }}
          <button type="button" class="linkish" @click="emit('open', song.id)">{{ song.name }}</button>
        </h3>
        <span v-if="editor && !drafts" class="acts">
          <button type="button" class="linkish small" @click="edit">{{ t('song-edit') }}</button>
          <button type="button" class="linkish small" :disabled="busy" @click="ungroup">{{ t('song-ungroup') }}</button>
        </span>
      </div>

      <form v-if="drafts" class="edit" @submit.prevent="save">
        <fieldset v-for="d in drafts" :key="d.id">
          <legend :title="d.name">{{ d.name }}</legend>
          <label>
            <span>{{ t('song-field-section') }}</span>
            <select v-model="d.section" class="field">
              <option value="">{{ sectionName(null) }}</option>
              <option v-for="s in SONG_SECTIONS" :key="s" :value="s">{{ sectionName(s) }}</option>
            </select>
          </label>
          <label>
            <span>{{ t('song-field-number') }}</span>
            <input v-model.number="d.number" class="field" type="number" min="0" max="999" step="1" />
          </label>
          <label>
            <span>{{ t('song-field-version') }}</span>
            <input v-model="d.version" class="field" maxlength="60" autocomplete="off" :placeholder="t('song-version-placeholder')" />
          </label>
          <label>
            <span>{{ t('song-field-layer') }}</span>
            <input v-model="d.layer" class="field" maxlength="60" autocomplete="off" :placeholder="t('song-layer-placeholder')" />
          </label>
        </fieldset>
        <div class="row">
          <button type="submit" class="btn primary" :disabled="busy">{{ t('asset-save') }}</button>
          <button type="button" class="btn" @click="drafts = null">{{ t('asset-cancel') }}</button>
        </div>
      </form>

      <ul v-else class="parts">
        <li v-for="p in song.parts" :key="p.id" :class="{ here: p.id === asset.id }" :style="{ '--p': player.id === p.id ? player.progress : 0 }">
          <button type="button" class="play" :aria-label="playing(p) ? t('tile-pause', { name: p.name }) : t('tile-play', { name: p.name })" @click="toggle(playable(p))">
            <svg v-if="playing(p)" viewBox="0 0 16 16" width="12" height="12" fill="currentColor" aria-hidden="true"><rect x="3.5" y="3" width="3" height="10" rx="0.5" /><rect x="9.5" y="3" width="3" height="10" rx="0.5" /></svg>
            <svg v-else viewBox="0 0 16 16" width="12" height="12" fill="currentColor" aria-hidden="true"><path d="M5 3.2v9.6a.5.5 0 0 0 .77.42l7.4-4.8a.5.5 0 0 0 0-.84l-7.4-4.8A.5.5 0 0 0 5 3.2Z" /></svg>
          </button>
          <button type="button" class="what" :title="p.path" :aria-current="p.id === asset.id || undefined" @click="emit('open', p.id)">
            <span class="label">{{ partLabel(p) }}</span>
            <span class="file">{{ p.name }}</span>
          </button>
          <span v-if="p.secs" class="mono secs">{{ formatDuration(p.secs) }}</span>
          <button v-if="editor" type="button" class="x" :disabled="busy" :aria-label="t('song-take-out', { name: p.name })" :title="t('song-take-out', { name: p.name })" @click="takeOut(p)">×</button>
        </li>
      </ul>
    </template>
  </section>

  <section v-if="maybe.length || maybeWith" class="song" data-testid="song-maybe">
    <h3>{{ song ? t('song-maybe') : t('song-maybe-with') }}</h3>
    <ul class="parts">
      <li v-for="p in maybeWith ? [...maybe, maybeWith] : maybe" :key="p.id" :style="{ '--p': player.id === p.id ? player.progress : 0 }">
        <button type="button" class="play" :aria-label="playing(p) ? t('tile-pause', { name: p.name }) : t('tile-play', { name: p.name })" @click="toggle(playable(p))">
          <svg v-if="playing(p)" viewBox="0 0 16 16" width="12" height="12" fill="currentColor" aria-hidden="true"><rect x="3.5" y="3" width="3" height="10" rx="0.5" /><rect x="9.5" y="3" width="3" height="10" rx="0.5" /></svg>
          <svg v-else viewBox="0 0 16 16" width="12" height="12" fill="currentColor" aria-hidden="true"><path d="M5 3.2v9.6a.5.5 0 0 0 .77.42l7.4-4.8a.5.5 0 0 0 0-.84l-7.4-4.8A.5.5 0 0 0 5 3.2Z" /></svg>
        </button>
        <button type="button" class="what" :title="p.path" @click="emit('open', p.id)"><span class="label">{{ p.name }}</span></button>
        <span v-if="p.secs" class="mono secs">{{ formatDuration(p.secs) }}</span>
        <span v-if="editor" class="acts">
          <button type="button" class="btn" :disabled="busy" @click="add(p)">{{ t('song-add') }}</button>
          <button type="button" class="btn ghost" :disabled="busy" @click="turnDown(p === maybeWith ? asset.id : p.id)">{{ t('song-turn-down') }}</button>
        </span>
      </li>
    </ul>
    <p class="legend">{{ t('song-maybe-note') }}</p>
  </section>
</template>

<style scoped>
.head { display: flex; align-items: baseline; justify-content: space-between; gap: 0.75rem; }
.acts { display: flex; align-items: center; gap: 0.7rem; flex: none; }
.acts .linkish { color: var(--muted); }
.acts .linkish:hover { color: var(--text); }
.parts { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 0.2rem; }
.parts li {
  position: relative; display: flex; align-items: center; gap: 0.55rem; min-height: 2.15rem; padding: 0.15rem 0.35rem;
  border-radius: var(--r-chip); overflow: hidden;
}
.parts li:hover, .parts li.here { background: var(--raised); }
/* How far it has played, along the row's foot. */
.parts li::after {
  content: ''; position: absolute; left: 0; bottom: 0; height: 2px; width: calc(var(--p) * 100%); background: var(--k-audio);
}
.play {
  display: grid; place-items: center; flex: none; width: 1.6rem; height: 1.6rem; border: 0; border-radius: 50%; cursor: pointer;
  background: color-mix(in srgb, var(--k-audio) 20%, transparent); color: var(--text);
}
.play:hover { background: var(--k-audio); color: var(--bg); }
.what {
  flex: 1; min-width: 0; display: flex; align-items: baseline; gap: 0.6rem; padding: 0.2rem 0; border: 0; background: none;
  color: inherit; cursor: pointer; text-align: left; font-size: var(--step--1);
}
.label { flex: 0 1 auto; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.file { flex: 1 1 0; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; color: var(--faint); font-size: 0.75rem; }
.secs { flex: none; color: var(--faint); font-size: 0.75rem; }
.x { flex: none; width: 1.5rem; height: 1.5rem; border: 0; border-radius: 50%; background: none; color: var(--faint); cursor: pointer; }
.x:hover { color: var(--danger); }
.parts .btn { padding: 0.2em 0.6em; font-size: 0.75rem; }
.parts .acts { gap: 0.25rem; }
.edit { display: flex; flex-direction: column; gap: 0.7rem; }
fieldset {
  display: grid; grid-template-columns: minmax(0, 1.4fr) minmax(0, 0.8fr); gap: 0.4rem 0.6rem; min-width: 0; margin: 0;
  padding: 0.3rem 0.7rem 0.7rem; border: 1px solid var(--line); border-radius: var(--r-chip);
}
legend { max-width: 100%; padding: 0 0.3rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 0.8rem; }
label { display: flex; flex-direction: column; gap: 0.15rem; min-width: 0; font-size: 0.75rem; color: var(--muted); }
label .field { width: 100%; min-width: 0; padding: 0.3em 0.5em; }
.row { display: flex; gap: 0.5rem; }
</style>
<style scoped src="./detailSection.css"></style>
