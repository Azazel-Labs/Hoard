<script setup lang="ts">
// One file's waveform in a WaveScrubber: dim bars, full-color ones up to the playhead.
import { nextTick, ref, watch } from 'vue'

const props = defineProps<{
  url: string | null
  /** Too big to decode just for this. */
  big: boolean
  /** The server's picture of it, for when it isn't drawn. */
  picture?: string | null
  /** How much of it has played, 0..1. */
  played: number
}>()
const emit = defineEmits<{
  length: [secs: number]
  wave: [state: 'loading' | 'done' | 'skipped']
}>()

const canvas = ref<HTMLCanvasElement | null>(null)
const canvasTop = ref<HTMLCanvasElement | null>(null)
const shown = ref<'' | 'bars' | 'picture'>('')

function without() {
  shown.value = props.picture ? 'picture' : ''
  emit('wave', props.picture ? 'done' : 'skipped')
}
/** Draw a min/max waveform from the decoded audio. */
async function draw() {
  shown.value = ''
  for (const c of [canvas.value, canvasTop.value]) if (c) c.width = 0 // the last one's
  const { url, big } = props
  if (!url || big) return without()
  emit('wave', 'loading')
  const stale = () => url !== props.url || big !== props.big
  try {
    const buf = await (await fetch(url)).arrayBuffer()
    const ctx = new OfflineAudioContext(1, 1, 44100)
    const audio = await ctx.decodeAudioData(buf)
    if (stale()) return
    emit('length', audio.duration)
    await nextTick()
    const base = canvas.value
    const top = canvasTop.value
    if (!base || !top) return
    // Bars two device pixels wide with a one-pixel gap: reads as a waveform rather than a smear.
    const w = (base.width = top.width = Math.round(base.clientWidth * devicePixelRatio))
    const h = (base.height = top.height = Math.round(base.clientHeight * devicePixelRatio))
    const data = audio.getChannelData(0)
    const bar = Math.max(2, Math.round(2 * devicePixelRatio))
    const gap = Math.max(1, Math.round(devicePixelRatio))
    const bars = Math.max(1, Math.floor(w / (bar + gap)))
    const step = Math.max(1, Math.floor(data.length / bars))
    // Canvas can't resolve light-dark() or variables; the computed `color` comes back as plain rgb().
    const color = getComputedStyle(top).color
    const paint = (g: CanvasRenderingContext2D) => {
      g.fillStyle = color
      for (let b = 0; b < bars; b++) {
        let peak = 0
        for (let i = b * step; i < (b + 1) * step && i < data.length; i++) peak = Math.max(peak, Math.abs(data[i]))
        const bh = Math.max(gap, peak * h * 0.95)
        g.fillRect(b * (bar + gap), (h - bh) / 2, bar, bh)
      }
    }
    paint(base.getContext('2d')!)
    paint(top.getContext('2d')!)
    shown.value = 'bars'
    emit('wave', 'done')
  } catch {
    if (!stale()) without()
  }
}
watch(() => [props.url, props.big], draw, { immediate: true })
</script>

<template>
  <div class="piece" :class="{ flat: !shown }" :style="{ '--p': played }">
    <canvas ref="canvas" class="wave" />
    <canvas ref="canvasTop" class="wave top" />
    <template v-if="shown === 'picture'">
      <span class="wave picture" :style="{ maskImage: `url('${picture}')` }" />
      <span class="wave top picture" :style="{ maskImage: `url('${picture}')` }" />
    </template>
    <slot />
  </div>
</template>

<style scoped>
.piece { position: relative; min-width: 0; height: 100%; border-radius: 3px; }
.wave { position: absolute; inset: 0; width: 100%; height: 100%; color: var(--kind); opacity: 0.32; }
.wave.top { opacity: 1; clip-path: inset(0 calc((1 - var(--p)) * 100%) 0 0); }
/* A square picture with the waveform across its middle half. */
.picture { background: currentColor; mask-size: 100% 180%; mask-position: center; mask-repeat: no-repeat; }
.flat::before, .flat::after {
  content: ''; position: absolute; left: 0; top: calc(50% - 2px); height: 4px; border-radius: 2px; background: var(--kind);
}
.flat::before { right: 0; opacity: 0.25; }
.flat::after { width: calc(var(--p) * 100%); }
</style>
