<script lang="ts">
/** A file in the waveform, and how long it plays. */
export interface Wave {
  key: string
  url: string | null
  /** The file's bytes: big ones aren't drawn. */
  size: number
  /** The server's picture of its waveform, for when it isn't. */
  picture?: string | null
  secs: number
  name?: string
}
</script>

<script setup lang="ts">
// A sound's waveform, or those of several that play one after another, which is also the scrubber: drag it, or use the
// arrow keys. Whoever shows it does the playing.
import { computed, reactive, ref, watch } from 'vue'
import { clock } from '../format'
import { t } from '../i18n'
import WavePiece from './WavePiece.vue'

const props = withDefaults(defineProps<{
  waves: Wave[]
  /** How wide each is, as grid columns. */
  columns?: string
  /** Which of them is at the playhead, and how many seconds into it. */
  on?: number
  current: number
}>(), { on: 0 })
const emit = defineEmits<{
  /** To `secs` into one of them. */
  seek: [secs: number, wave: number]
  /** Let go after dragging. */
  seeked: []
  toggle: []
  /** One's length, once decoded. */
  length: [secs: number, wave: number]
  /** How the drawing is going. */
  wave: [state: 'loading' | 'done' | 'skipped']
}>()

/** Most that's decoded just to be drawn, to keep the tab responsive. */
const DRAWN_BYTES = 25 * 1024 * 1024
const big = computed(() => props.waves.reduce((n, w) => n + w.size, 0) > DRAWN_BYTES)

const states = reactive<Record<string, 'loading' | 'done' | 'skipped'>>({})
const overall = computed(() => {
  const all = props.waves.map((w) => states[w.key])
  return all.includes('loading') ? 'loading' : all.includes('skipped') ? 'skipped' : 'done'
})
watch(overall, (s) => emit('wave', s), { immediate: true })

const starts = computed(() => {
  let at = 0
  return props.waves.map((w) => (at += w.secs) - w.secs)
})
const total = computed(() => props.waves.reduce((n, w) => n + w.secs, 0))
const now = computed(() => Math.min(total.value, (starts.value[props.on] ?? 0) + props.current))
const at = (secs: number) => clock(secs, total.value)
const played = (i: number) => {
  if (i !== props.on) return i < props.on ? 1 : 0
  const { secs } = props.waves[i]
  return secs ? Math.min(1, props.current / secs) : 0
}

/** Where the pointer is: over which, and how far across it, 0..1. */
const hover = ref<{ i: number; f: number } | null>(null)
let scrubbing = false

function seekTo(secs: number) {
  if (!total.value) return
  secs = Math.min(total.value, Math.max(0, secs))
  const i = Math.max(0, starts.value.filter((s) => s <= secs).length - 1)
  emit('seek', secs - starts.value[i], i)
}
function under(e: PointerEvent) {
  const pieces = [...(e.currentTarget as HTMLElement).querySelectorAll('.piece')].map((p) => p.getBoundingClientRect())
  const i = Math.max(0, pieces.filter((r) => r.left <= e.clientX).length - 1)
  const r = pieces[i]
  return { i, f: Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)) }
}
function seekUnder(h: { i: number; f: number }) {
  const { secs } = props.waves[h.i]
  if (secs) emit('seek', h.f * secs, h.i)
}
function scrubDown(e: PointerEvent) {
  if (e.button !== 0) return
  ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
  scrubbing = true
  seekUnder(under(e))
}
function scrubMove(e: PointerEvent) {
  hover.value = under(e)
  if (scrubbing) seekUnder(hover.value)
}
function scrubUp() {
  if (!scrubbing) return
  scrubbing = false
  emit('seeked')
}
function scrubKey(e: KeyboardEvent) {
  const nudge = Math.max(1, total.value / 20)
  const by = (secs: number) => () => seekTo(now.value + secs)
  const map: Record<string, () => void> = {
    ArrowLeft: by(-nudge),
    ArrowDown: by(-nudge),
    ArrowRight: by(nudge),
    ArrowUp: by(nudge),
    Home: () => seekTo(0),
    End: () => seekTo(total.value),
    ' ': () => emit('toggle'),
    Enter: () => emit('toggle'),
  }
  const f = map[e.key]
  if (!f) return
  e.preventDefault()
  e.stopPropagation()
  f()
}
</script>

<template>
  <div
    class="scrub"
    :class="{ several: waves.length > 1 }"
    :style="{ gridTemplateColumns: columns }"
    role="slider"
    tabindex="0"
    :aria-label="t('asset-playback-position')"
    :aria-valuemin="0"
    :aria-valuemax="Math.round(total)"
    :aria-valuenow="Math.round(now)"
    :aria-valuetext="t('asset-playback-value', { current: at(now), duration: at(total) })"
    @pointerdown="scrubDown"
    @pointermove="scrubMove"
    @pointerup="scrubUp"
    @pointercancel="scrubUp"
    @pointerleave="hover = null"
    @keydown="scrubKey"
  >
    <div v-for="(w, i) in waves" :key="w.key" class="one">
      <span v-if="w.name" class="name" :class="{ on: i === on }">{{ w.name }}</span>
      <WavePiece
        class="drawn"
        :url="w.url"
        :big="big"
        :picture="w.picture"
        :played="played(i)"
        @length="(d) => emit('length', d, i)"
        @wave="(s) => (states[w.key] = s)"
      >
        <span v-if="i === on" class="head" :style="{ left: `${played(i) * 100}%` }" aria-hidden="true" />
        <span v-if="hover?.i === i && w.secs" class="hover" :style="{ left: `${hover.f * 100}%` }" aria-hidden="true">
          <span class="mono">{{ at(starts[i] + hover.f * w.secs) }}</span>
        </span>
      </WavePiece>
    </div>
  </div>
</template>

<style scoped>
/* The waveform is the scrubber. Its pieces are as wide as the buttons a song has under them (see SongPreview). */
.scrub { display: grid; gap: 3px; cursor: pointer; touch-action: none; border-radius: 3px; }
.scrub:focus-visible { outline-offset: 4px; }
.one { min-width: 0; display: flex; flex-direction: column; }
.drawn { flex: none; height: 8.5rem; }
.several .drawn { background: color-mix(in srgb, var(--kind) 9%, transparent); }
.name { margin-bottom: 0.3rem; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 0.75rem; color: var(--muted); }
.name.on { color: var(--text); font-weight: 600; }
.head {
  position: absolute; top: -4px; bottom: -4px; width: 2px; margin-left: -1px;
  background: var(--text); border-radius: 1px; pointer-events: none;
}
.hover {
  position: absolute; top: 0; bottom: 0; width: 1px; z-index: 1;
  background: color-mix(in srgb, var(--text) 45%, transparent); pointer-events: none;
}
.hover span {
  position: absolute; bottom: calc(100% + 2px); left: 50%; translate: -50% 0; padding: 0 0.3rem; border-radius: 3px;
  background: var(--raised); box-shadow: var(--elev-1); font-size: 0.7rem; white-space: nowrap;
}
</style>
