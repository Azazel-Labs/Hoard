<script setup lang="ts">
// A song in the detail panel, played from its parts: the waveforms of the sections that play back to back in one
// graph, a button for each section under its own, and its versions to switch between mid-song.
import { computed, onBeforeUnmount, reactive, ref, shallowRef, watch } from 'vue'
import { thumbUrl, type Asset, type SongPart } from '../api'
import { clock, formatDuration } from '../format'
import { t } from '../i18n'
import { partUrl, player, stop as stopPreview } from '../player'
import { flavorOf, SongPlayback, type Section } from '../songPlayback'
import { capital, sectionName } from '../songs'
import WaveScrubber, { type Wave } from './WaveScrubber.vue'

const props = defineProps<{ asset: Asset }>()
const emit = defineEmits<{ error: [message: string] }>()

const playback = shallowRef<SongPlayback | null>(null)
// Made again when what its parts are changes, and not when the rest of its record does.
watch(() => JSON.stringify(props.asset.song?.parts ?? []), () => {
  const keep = playback.value?.state.keep
  playback.value?.dispose()
  const parts = props.asset.song?.parts
  playback.value = parts
    ? new SongPlayback(parts, partUrl, (e) => emit('error', t('asset-play-error', { error: e.message })), keep)
    : null
}, { immediate: true })
onBeforeUnmount(() => playback.value?.dispose())

const state = computed(() => playback.value?.state)
// The grid's quick preview and this player shouldn't talk over each other.
watch(() => player.playing, (on) => {
  if (on && state.value?.playing) playback.value?.pause()
})
watch(() => state.value?.playing, (on) => {
  if (on) stopPreview()
})

const part = computed(() => playback.value?.part)
const section = computed(() => playback.value?.section)
const next = computed(() => (section.value?.section === 'loop' ? playback.value?.next : undefined))
const sections = computed(() => playback.value?.sections ?? [])
const loops = computed(() => sections.value.some((s) => s.section === 'loop'))
const versions = computed(() => (section.value && section.value.parts.length > 1 ? section.value.parts : []))
const waveState = ref('idle')

const label = (s: Section) => (s.number == null ? sectionName(s.section) : `${sectionName(s.section)} ${s.number}`)
function versionName(p: SongPart) {
  const s = section.value!
  const name = (o: SongPart) => flavorOf(s, o).map(capital).join(' · ') || t('song-original')
  // Two that say the same of themselves go by their files.
  return s.parts.some((o) => o !== p && name(o) === name(p)) ? p.name : name(p)
}
/** Lengths the server didn't know, once decoded. */
const decoded = reactive<Record<string, number>>({})
const secsOf = (s: Section) => {
  const p = playback.value!.partOf(s)
  return p.secs ?? decoded[p.id] ?? 0
}

// The graph: the run of sections being listened to, each as wide as it's long, but wide enough for its name.
const runs = computed(() => playback.value?.runs ?? [])
const run = computed(() => playback.value?.run ?? [])
const on = computed(() => (section.value ? run.value.indexOf(section.value) : 0))
function columnsOf(r: Section[]): string {
  const least = Math.min(0.28, 0.84 / r.length)
  const secs = r.map(secsOf)
  const all = secs.reduce((a, b) => a + b, 0)
  return secs.map((s) => `minmax(0, ${Math.max(least, all ? s / all : 1 / r.length)}fr)`).join(' ')
}
const waves = computed<Wave[]>(() => {
  const sizes = props.asset.meta.song_files as Record<string, number> | undefined
  return run.value.map((s) => {
    const p = playback.value!.partOf(s)
    return {
      key: s.key,
      url: partUrl(p),
      size: sizes?.[p.id] ?? 0,
      picture: p.has_thumb ? thumbUrl(p) : null,
      secs: secsOf(s),
      // Which of the rows of buttons it is.
      name: runs.value.length > 1 ? label(s) : undefined,
    }
  })
})
const total = computed(() => run.value.reduce((n, s) => n + secsOf(s), 0))
const now = computed(() => run.value.slice(0, on.value).reduce((n, s) => n + secsOf(s), 0) + (state.value?.pos ?? 0))
/** How much of a section has played. */
const played = (s: Section) => {
  const i = run.value.indexOf(s)
  if (i !== on.value) return i >= 0 && i < on.value ? 1 : 0
  return secsOf(s) ? Math.min(1, state.value!.pos / secsOf(s)) : 0
}
const up = (s: Section) => !!state.value?.playing && s === next.value && (state.value.leaving || !state.value.keep)
</script>

<template>
  <div class="preview audio" data-testid="song-player">
    <WaveScrubber
      :waves="waves"
      :columns="columnsOf(run)"
      :on="on"
      :current="state?.pos ?? 0"
      @seek="(secs, i) => playback?.seek(secs, run[i])"
      @seeked="state?.playing || playback?.toggle()"
      @toggle="playback?.toggle()"
      @length="(d, i) => (decoded[playback!.partOf(run[i]).id] = d)"
      @wave="(s) => (waveState = s)"
    />
    <div v-if="sections.length > 1" class="sections" role="group" :aria-label="t('song-field-section')">
      <div v-for="r in runs" :key="r[0].key" class="run" :style="{ gridTemplateColumns: columnsOf(r) }">
        <button
          v-for="s in r"
          :key="s.key"
          type="button"
          :class="{ on: s === section, up: up(s) }"
          :aria-current="s === section || undefined"
          :style="{ '--p': played(s) }"
          @click="playback?.play(s)"
        >
          <span class="name">
            <svg v-if="s.section === 'loop'" viewBox="0 0 16 16" width="11" height="11" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M2.5 8a4 4 0 0 1 4-4h6M10.5 1.8 12.8 4l-2.3 2.2M13.5 8a4 4 0 0 1-4 4h-6M5.5 14.2 3.2 12l2.3-2.2" /></svg>
            {{ label(s) }}
          </span>
          <span v-if="secsOf(s)" class="mono secs">{{ formatDuration(secsOf(s)) }}</span>
        </button>
      </div>
    </div>
    <div class="transport">
      <button type="button" class="play" :disabled="!part" :aria-busy="!!state?.loading" :aria-label="state?.playing ? t('asset-pause') : t('asset-play')" @click="playback?.toggle()">
        <svg v-if="state?.playing" viewBox="0 0 16 16" width="14" height="14" fill="currentColor" aria-hidden="true"><rect x="3.5" y="2.5" width="3" height="11" rx="1" /><rect x="9.5" y="2.5" width="3" height="11" rx="1" /></svg>
        <svg v-else viewBox="0 0 16 16" width="14" height="14" fill="currentColor" aria-hidden="true"><path d="M4.5 2.8v10.4a.8.8 0 0 0 1.2.7l8.3-5.2a.8.8 0 0 0 0-1.4L5.7 2.1a.8.8 0 0 0-1.2.7Z" /></svg>
      </button>
      <span class="mono time">{{ clock(now, total) }} <span class="of">/ {{ clock(total < 10 ? total : Math.round(total), total) }}</span></span>
      <span v-if="waveState === 'loading'" class="wavenote">{{ t('asset-waveform-drawing') }}</span>
      <span v-else-if="waveState === 'skipped'" class="wavenote">{{ t('asset-waveform-skipped') }}</span>
    </div>
    <div v-if="versions.length || loops" class="choices">
      <div v-if="versions.length" class="versions" role="group" :aria-label="t('song-field-version')">
        <button v-for="p in versions" :key="p.id" type="button" :title="p.name" :aria-pressed="p.id === (state!.loading || state!.part)" @click="playback!.choose(p)">
          {{ versionName(p) }}
        </button>
      </div>
      <label v-if="loops" class="keep">
        <input type="checkbox" :checked="state!.keep" @change="playback!.setKeep(($event.target as HTMLInputElement).checked)" />
        {{ t('song-keep-looping') }}
      </label>
      <button
        v-if="next && state!.keep"
        type="button"
        class="btn next"
        :disabled="!state!.playing"
        :aria-pressed="state!.leaving"
        :title="t('song-next-title')"
        @click="playback!.setLeaving(!state!.leaving)"
      >
        {{ t('song-next', { part: label(next) }) }}
      </button>
    </div>
  </div>
</template>

<style scoped>
/* A row for each run of sections, the whole song first, each button as wide as its part of the graph. */
.sections { display: grid; gap: 3px; }
.run { display: grid; gap: 3px; }
.sections button {
  position: relative; display: flex; flex-wrap: wrap; align-items: baseline; justify-content: space-between; gap: 0 0.5rem; min-width: 0;
  padding: 0.35rem 0.4rem; overflow: hidden; border: 0; border-radius: var(--r-chip); cursor: pointer;
  background: color-mix(in srgb, var(--kind) 14%, transparent); color: var(--text); font-size: 0.78rem; text-align: left;
}
.sections button::before {
  content: ''; position: absolute; inset: 0 auto 0 0; width: calc(var(--p) * 100%); pointer-events: none;
  background: color-mix(in srgb, var(--kind) 30%, transparent);
}
.sections button:hover { background: color-mix(in srgb, var(--kind) 24%, transparent); }
.sections button.on { box-shadow: inset 0 0 0 1.5px var(--kind); font-weight: 600; }
.sections button.up { outline: 1.5px dashed var(--kind); outline-offset: -1.5px; }
.sections button:focus-visible { outline: 2px solid var(--text); outline-offset: 1px; }
.name { position: relative; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.name svg { vertical-align: -1px; }
.secs { position: relative; font-size: 0.7rem; font-weight: 400; color: var(--muted); }
.choices { display: flex; flex-wrap: wrap; align-items: center; gap: 0.5rem 0.9rem; font-size: 0.78rem; }
.versions { display: flex; flex-wrap: wrap; gap: 2px; padding: 2px; border: 1px solid var(--line); border-radius: var(--r-chip); }
.versions button {
  padding: 0.2rem 0.6rem; border: 0; border-radius: 3px; background: none; color: var(--muted); cursor: pointer; font-size: inherit;
}
.versions button:hover { color: var(--text); }
.versions button[aria-pressed='true'] { background: var(--kind); color: var(--bg); font-weight: 600; }
.keep { display: inline-flex; align-items: center; gap: 0.35rem; cursor: pointer; }
.next { padding: 0.25em 0.7em; font-size: inherit; }
.next[aria-pressed='true'] { border-color: var(--kind); box-shadow: inset 0 0 0 1px var(--kind); }
</style>
<style scoped src="./transport.css"></style>
