<script setup lang="ts">
// A sound in the detail panel: its waveform, which is also the scrubber, and a play button.
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import type { Asset } from '../api'
import { clock } from '../format'
import { t } from '../i18n'
import { playableUrl, player, stop as stopPreview } from '../player'
import WaveScrubber from './WaveScrubber.vue'

const props = defineProps<{ asset: Asset }>()
const emit = defineEmits<{ error: [message: string] }>()
const audioUrl = computed(() => playableUrl(props.asset))

// The grid's quick preview and this panel's player shouldn't talk over each other.
const audioEl = ref<HTMLAudioElement | null>(null)
watch(() => player.playing, (on) => {
  if (on) audioEl.value?.pause()
})
const waveState = ref('idle')

// The player: a hidden <audio> driven by a play button and the waveform, which doubles as the scrubber.
const playing = ref(false)
const current = ref(0)
const duration = ref(0)
const waves = computed(() => [{ key: 'it', url: audioUrl.value, size: props.asset.size, secs: duration.value }])
let frame = 0
watch(() => props.asset.id, () => {
  playing.value = false
  current.value = 0
  const d = props.asset.meta.duration_secs
  duration.value = typeof d === 'number' ? d : 0
}, { immediate: true })

// timeupdate only fires a few times a second; follow the playhead every frame while it moves.
function follow() {
  cancelAnimationFrame(frame)
  const tick = () => {
    const el = audioEl.value
    if (!el || el.paused) return
    current.value = el.currentTime
    frame = requestAnimationFrame(tick)
  }
  frame = requestAnimationFrame(tick)
}
function onPlay() {
  playing.value = true
  stopPreview()
  follow()
}
function onPause() {
  playing.value = false
  cancelAnimationFrame(frame)
  if (audioEl.value) current.value = audioEl.value.currentTime
}
function onMeta() {
  const d = audioEl.value?.duration
  if (d && Number.isFinite(d)) duration.value = d
}
function togglePlay() {
  const el = audioEl.value
  if (!el) return
  if (el.paused) {
    if (el.ended || (duration.value && current.value >= duration.value)) el.currentTime = 0
    void el.play().catch((e) => emit('error', t('asset-play-error', { error: (e as Error).message })))
  } else el.pause()
}
function seek(secs: number) {
  const el = audioEl.value
  if (!el) return
  el.currentTime = secs
  current.value = secs
}
function seeked() {
  if (audioEl.value?.paused) togglePlay()
}
onBeforeUnmount(() => cancelAnimationFrame(frame))
</script>

<template>
  <div class="preview audio">
    <WaveScrubber
      :waves="waves"
      :current="current"
      @seek="seek"
      @seeked="seeked"
      @toggle="togglePlay"
      @length="(d) => (duration ||= d)"
      @wave="(s) => (waveState = s)"
    />
    <div class="transport">
      <button type="button" class="play" :aria-label="playing ? t('asset-pause') : t('asset-play')" @click="togglePlay">
        <svg v-if="playing" viewBox="0 0 16 16" width="14" height="14" fill="currentColor" aria-hidden="true"><rect x="3.5" y="2.5" width="3" height="11" rx="1" /><rect x="9.5" y="2.5" width="3" height="11" rx="1" /></svg>
        <svg v-else viewBox="0 0 16 16" width="14" height="14" fill="currentColor" aria-hidden="true"><path d="M4.5 2.8v10.4a.8.8 0 0 0 1.2.7l8.3-5.2a.8.8 0 0 0 0-1.4L5.7 2.1a.8.8 0 0 0-1.2.7Z" /></svg>
      </button>
      <span class="mono time">{{ clock(current, duration) }} <span class="of">/ {{ clock(duration, duration) }}</span></span>
      <span v-if="waveState === 'loading'" class="wavenote">{{ t('asset-waveform-drawing') }}</span>
      <span v-else-if="waveState === 'skipped'" class="wavenote">{{ t('asset-waveform-skipped') }}</span>
    </div>
    <audio
      ref="audioEl"
      :src="audioUrl ?? undefined"
      preload="none"
      @play="onPlay"
      @pause="onPause"
      @ended="onPause"
      @loadedmetadata="onMeta"
      @durationchange="onMeta"
    />
  </div>
</template>

<style scoped src="./transport.css"></style>
