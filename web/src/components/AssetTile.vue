<script setup lang="ts">
import { canStar, mine, toggleFavorite } from '../mine'
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { motionUrl, thumbUrl, type Asset } from '../api'
import { formatDuration } from '../format'
import { kindColor, looksAlike } from '../kinds'
import { trying } from '../experiments'
import { canPreview, player, toggle } from '../player'
import KindGlyph from './KindGlyph.vue'
import { noteTileClick } from '../viewers'
import { materialSummary } from '../materials'
import { isSongAsset, songSummary } from '../songs'
import { animatedSrc, PLAY_ON_TILE } from '../sprites'
import { t } from '../i18n'
import { prefs, shows } from '../prefs'
import { standsForTakes, takeFile } from '../takes'

const props = defineProps<{ asset: Asset; selected: boolean; checked: boolean; selecting: boolean }>()
const emit = defineEmits<{ open: [MouseEvent | KeyboardEvent]; check: [MouseEvent]; similar: [] }>()

/** A take standing for its file's others: named for the file, with how many there are. */
const stack = computed(() => standsForTakes(props.asset))
const shownName = computed(() => (stack.value ? takeFile(props.asset)! : props.asset.name))
const detail = computed(() => {
  if (stack.value) return t('tile-takes', { count: props.asset.takes! })
  if (isSongAsset(props.asset)) return songSummary(props.asset)
  const m = props.asset.meta
  if (typeof m.width === 'number' && typeof m.height === 'number') return `${m.width}×${m.height}`
  if (typeof m.duration_secs === 'number') return formatDuration(m.duration_secs)
  if (props.asset.clip_secs) return formatDuration(props.asset.clip_secs)
  if (typeof m.triangles === 'number') return t('tile-triangles', { count: m.triangles })
  if (typeof m.material_maps === 'number') return materialSummary(props.asset)
  return ''
})
const pixelated = computed(() => props.asset.tags.some((t) => t.tag === 'style:pixel-art'))
const playable = computed(() => canPreview(props.asset))
const alikeable = computed(() => looksAlike(props.asset))
const isCurrent = computed(() => player.id === props.asset.id)
// Thumbnails fade in once decoded instead of popping in line by line.
const loaded = ref(false)
// A model seen from its front, when the grid shows them so (one turned the wrong way stands out). Asked for again when
// the asset changes, since setting its front changes the picture.
const frontFailed = ref(false)
const frontView = computed(() =>
  prefs.modelFronts && props.asset.kind === 'model' && !frontFailed.value
    ? `/api/assets/${props.asset.id}/front?v=${encodeURIComponent(props.asset.updated_at)}`
    : null,
)
// A model the server can't draw (no renderer, nothing to draw) shows its thumbnail, or its kind, instead.
watch(() => [props.asset.id, props.asset.updated_at], () => (frontFailed.value = false))
const still = computed(() => frontView.value ?? thumbUrl(props.asset))
watch(still, () => (loaded.value = false))
const playing = computed(() => isCurrent.value && player.playing)
const starred = computed(() => mine.favorites.has(props.asset.id))
// Animated pictures, and animations with a movie of them playing, move while the pointer is over them, or all the
// time when Settings → Appearance says so (unless motion is unwelcome, or turned off there).
const hovering = ref(false)
const stillPlease = matchMedia('(prefers-reduced-motion: reduce)').matches
const moving = computed(() =>
  hovering.value || (prefs.tilesAlwaysMove && !stillPlease) ? (animatedSrc(props.asset, PLAY_ON_TILE) ?? motionUrl(props.asset)) : null,
)
function hoverPlay(on: boolean, e: PointerEvent) {
  if (on && (e.pointerType !== 'mouse' || !shows('tile-motion') || stillPlease)) return
  hovering.value = on
}

// While the tile-spin experiment is on (Settings → Experimental), a model's tile turns it as the pointer moves across it (a material's, its sphere): a
// tile's width of travel is one turn, starting from the view its thumbnail has, the model turning the way the pointer goes. No button is held, so a click still opens it. Its
// frames (see `/api/assets/{id}/turntable`: 24 of them, 6 to a row) are asked for once the pointer moves a little,
// so passing over tiles fetches nothing. It waits for the pointer to rest on the tile for a moment first, so sweeping
// across the grid doesn't set every tile it crosses jittering; the turn counts from where the pointer is then.
const TURN_FRAMES = 24
const TURN_ACROSS = 6
const TURN_ROWS = TURN_FRAMES / TURN_ACROSS
const TURN_AFTER_MS = 500
const spinnable = computed(
  () =>
    trying('tile-spin') && (props.asset.kind === 'model' || props.asset.kind === 'material') && props.asset.has_thumb && !props.asset.has_motion,
)
const turnSheet = ref<string | null>(null)
const turnFrame = ref(0)
let turnFrom: { x: number; width: number } | null = null
let turnAsked = false
let turnWait: ReturnType<typeof setTimeout> | undefined
let turnLastX = 0
function turnStart(e: PointerEvent) {
  if (!spinnable.value || e.pointerType !== 'mouse') return
  const art = (e.currentTarget as HTMLElement).querySelector('.art')
  turnLastX = e.clientX
  clearTimeout(turnWait)
  turnWait = setTimeout(() => {
    turnFrom = { x: turnLastX, width: art?.getBoundingClientRect().width || 1 }
  }, TURN_AFTER_MS)
}
function turnMove(e: PointerEvent) {
  turnLastX = e.clientX
  if (!turnFrom) return
  const dx = e.clientX - turnFrom.x
  if (!turnAsked) {
    if (Math.abs(dx) < 6) return
    turnAsked = true
    const url = `/api/assets/${props.asset.id}/turntable?v=${encodeURIComponent(props.asset.updated_at)}`
    const img = new Image()
    img.onload = () => {
      if (turnFrom) turnSheet.value = url
    }
    img.src = url
  }
  // Each frame is the camera a step further round to the model's right: moving left turns its front that way.
  const step = Math.round((-dx / turnFrom.width) * TURN_FRAMES)
  turnFrame.value = ((step % TURN_FRAMES) + TURN_FRAMES) % TURN_FRAMES
}
function turnEnd() {
  clearTimeout(turnWait)
  turnFrom = null
  turnAsked = false
  turnSheet.value = null
  turnFrame.value = 0
}
onBeforeUnmount(turnEnd)
const turnStyle = computed(() => {
  const col = turnFrame.value % TURN_ACROSS
  const row = Math.floor(turnFrame.value / TURN_ACROSS)
  return {
    backgroundImage: `url("${turnSheet.value}")`,
    backgroundPosition: `${(col * 100) / (TURN_ACROSS - 1)}% ${(row * 100) / (TURN_ROWS - 1)}%`,
  }
})

// Touch screens have no Ctrl-click: a long press (which fires contextmenu) selects instead.
function onLongPress(e: MouseEvent) {
  if (!matchMedia('(hover: none)').matches) return
  e.preventDefault()
  navigator.vibrate?.(12)
  emit('check', e)
}

function onClick(e: MouseEvent) {
  // Remembered so a second click here opens the full-screen viewer (see viewers.ts for why it isn't a dblclick).
  if (!props.selecting) noteTileClick(props.asset.id, e)
  emit('open', e)
}
</script>

<template>
  <div
    class="tile"
    :class="{ selected, checked, selecting, playing, stack }"
    :style="{ '--kind': kindColor(asset), '--progress': isCurrent ? player.progress : 0 }"
    @pointerenter="hoverPlay(true, $event); turnStart($event)"
    @pointermove="turnMove"
    @pointerleave="hoverPlay(false, $event); turnEnd()"
  >
    <button
      type="button"
      class="hit"
      :data-id="asset.id"
      :aria-pressed="selected"
      :title="shows('tile-names') ? undefined : shownName"
      :aria-label="detail ? t('tile-label-detail', { name: shownName, category: asset.category ?? asset.kind, detail }) : t('tile-label', { name: shownName, category: asset.category ?? asset.kind })"
      @click="onClick"
      @contextmenu="onLongPress"
    >
      <span class="art checker">
        <img
          v-if="asset.has_thumb || frontView"
          :src="(frontView ? null : moving) ?? still"
          alt=""
          loading="lazy"
          decoding="async"
          :class="{ pixelated, glyphs: asset.kind === 'font', loaded, turning: turnSheet }"
          @load="loaded = true"
          @error="frontView && (frontFailed = true)"
        />
        <KindGlyph v-else :kind="asset.kind" :size="44" />
        <span v-if="turnSheet" class="turn" :style="turnStyle" aria-hidden="true" />
        <span v-if="isCurrent" class="playhead" aria-hidden="true" />
        <span v-if="shows('tile-badges')" class="ext mono">.{{ asset.ext || '?' }}</span>
      </span>
      <span v-if="shows('tile-names')" class="name">{{ shownName }}</span>
      <span v-if="shows('tile-details')" class="sub">
        <span>{{ asset.category ?? asset.kind }}</span>
        <span v-if="detail" class="mono">{{ detail }}</span>
      </span>
    </button>
    <span class="overlay">
      <button
        v-if="playable"
        type="button"
        class="play"
        :aria-label="playing ? t('tile-pause', { name: asset.name }) : t('tile-play', { name: asset.name })"
        tabindex="-1"
        @click.stop="toggle(asset)"
      >
        <svg v-if="playing" viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
          <rect x="3.5" y="3" width="3" height="10" rx="0.5" fill="currentColor" />
          <rect x="9.5" y="3" width="3" height="10" rx="0.5" fill="currentColor" />
        </svg>
        <svg v-else viewBox="0 0 16 16" width="14" height="14" aria-hidden="true">
          <path d="M5 3.2v9.6a.5.5 0 0 0 .77.42l7.4-4.8a.5.5 0 0 0 0-.84l-7.4-4.8A.5.5 0 0 0 5 3.2Z" fill="currentColor" />
        </svg>
      </button>
      <button
        v-if="canStar() && (starred || !selecting)"
        type="button"
        class="fav"
        :class="{ on: starred }"
        :aria-pressed="starred"
        :aria-label="t('tile-favorite', { name: asset.name })"
        :title="starred ? t('tile-in-favorites') : t('tile-add-favorite')"
        tabindex="-1"
        @click.stop="toggleFavorite(asset.id)"
      >
        <svg viewBox="0 0 16 16" width="13" height="13" aria-hidden="true"><path d="M8 1.9l1.8 3.7 4.1.6-3 2.9.7 4.1L8 11.3l-3.6 1.9.7-4.1-3-2.9 4.1-.6z" :fill="starred ? 'currentColor' : 'none'" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round" /></svg>
      </button>
      <button
        v-if="alikeable && !selecting"
        type="button"
        class="alike"
        :aria-label="t('tile-more-like', { name: asset.name })"
        :title="t('tile-more-like-this')"
        tabindex="-1"
        @click.stop="emit('similar')"
      >
        <svg viewBox="0 0 16 16" width="13" height="13" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round">
          <rect x="1.8" y="5.5" width="7.5" height="7.5" rx="1.6" />
          <rect x="6.7" y="2.5" width="7.5" height="7.5" rx="1.6" fill="var(--panel)" />
        </svg>
      </button>
      <button
        type="button"
        class="check"
        role="checkbox"
        :aria-checked="checked"
        :aria-label="t('tile-select', { name: asset.name })"
        tabindex="-1"
        @click.stop="emit('check', $event)"
      >
        <svg viewBox="0 0 16 16" width="12" height="12" aria-hidden="true">
          <path d="M3.5 8.5 6.5 11.5 12.5 4.5" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
      </button>
    </span>
  </div>
</template>

<style scoped>
.tile {
  position: relative; min-width: 0;
  /* Tiles rise in, staggered by their place in the page (App.vue sets --i). */
  animation: tile-in var(--dur-3) var(--ease-out) backwards;
  animation-delay: calc(min(var(--i, 0), 24) * 16ms);
}
@keyframes tile-in { from { opacity: 0; translate: 0 10px; scale: 0.97; } }
.hit {
  display: flex; flex-direction: column; gap: 0.15rem; width: 100%;
  padding: 0; border: 0; background: none; text-align: left; cursor: pointer;
  border-radius: var(--r-tile);
}
.hit:focus-visible { outline: none; }
.hit:focus-visible .art { outline: 2px solid var(--accent); outline-offset: 2px; }
.art {
  --ring: 0 0 #0000;
  --lift: 0 0 #0000;
  position: relative; display: grid; place-items: center;
  aspect-ratio: 1; width: 100%; border-radius: var(--r-tile); overflow: hidden;
  border: 1px solid var(--line);
  box-shadow: inset 0 3px 0 var(--stripe, var(--kind)), var(--ring), var(--lift), var(--stack, 0 0 #0000);
  transition:
    border-color var(--dur-1), box-shadow var(--dur-2) var(--ease-out),
    translate var(--dur-2) var(--ease-out), scale var(--dur-2) var(--ease-pop);
}
/* Hover lifts the tile off the shelf; pressing pushes it back down. */
.tile:hover .art { border-color: var(--muted); translate: 0 -3px; --lift: var(--elev-2); }
/* A model turning under the pointer: one frame of its turntable sheet at a time, over its hidden thumbnail. */
.turn { position: absolute; inset: 0; background-repeat: no-repeat; background-size: 600% 400%; pointer-events: none; }
img.turning { visibility: hidden; }
.hit:active .art { translate: 0 0; scale: 0.97; --lift: 0 0 #0000; transition-duration: 70ms; }
.selected .art { border-color: var(--kind); outline: 2px solid var(--kind); outline-offset: 1px; }
.checked .art { border-color: var(--text); --ring: inset 0 0 0 2px var(--text); scale: 0.94; }
.checked:hover .art { scale: 0.94; }
img {
  width: 100%; height: 100%; object-fit: contain;
  opacity: 0; scale: 1.03; transition: opacity var(--dur-3) var(--ease-out), scale 0.45s var(--ease-out);
}
img.loaded { opacity: 1; scale: 1; }
.tile:hover img.loaded { scale: 1.05; }
img.pixelated { image-rendering: pixelated; }

/* Played portion of the waveform, like a scrubbed region in an audio editor. */
.playhead {
  position: absolute; inset: 0 auto 0 0; width: calc(var(--progress) * 100%);
  background: color-mix(in srgb, var(--kind) 22%, transparent);
  border-right: 2px solid var(--kind);
  pointer-events: none;
}
.ext {
  position: absolute; left: 0.4rem; bottom: 0.4rem;
  padding: 0 0.35rem; border-radius: 3px;
  background: var(--kind); color: var(--bg); font-weight: 650; font-size: 0.72rem; line-height: 1.5;
}
/* After filtering by kind, keep its color in the extension and leave the picture clear. */
.kind-filtered .art { --stripe: transparent; }
.kind-filtered .ext { background: var(--panel); color: color-mix(in srgb, var(--kind) 65%, var(--text)); }
/* A take standing for its file's others sits on a small pile of them. */
.stack .art {
  --stack: 3px 3px 0 -1px var(--bg), 3px 3px 0 0 var(--line), 6px 6px 0 -1px var(--bg), 6px 6px 0 0 var(--line);
}
.name {
  margin-top: 0.35rem; font-size: var(--step--1); font-weight: 550;
  overflow: hidden; text-overflow: ellipsis; white-space: nowrap;
}
.sub {
  display: flex; justify-content: space-between; gap: 0.5rem;
  font-size: 0.75rem; color: var(--muted);
  overflow: hidden; white-space: nowrap;
}
.sub > span:first-child { overflow: hidden; text-overflow: ellipsis; }
:root[data-density='compact'] .hit { gap: 0; }
:root[data-density='compact'] .name { margin-top: 0.2rem; }

/* Overlay controls sit on the artwork's corners. */
.overlay {
  position: absolute; inset: 0 0 auto 0; aspect-ratio: 1; pointer-events: none;
  transition: translate var(--dur-2) var(--ease-out);
}
.tile:hover .overlay { translate: 0 -3px; }
.play, .check, .alike, .fav {
  position: absolute; pointer-events: auto; display: grid; place-items: center;
  border: 1px solid var(--line); background: var(--panel); color: var(--text); cursor: pointer;
  box-shadow: var(--elev-1);
  transition:
    opacity var(--dur-1), translate var(--dur-2) var(--ease-out), scale var(--dur-2) var(--ease-pop),
    background-color var(--dur-1), border-color var(--dur-1), color var(--dur-1);
}
.play {
  right: 0.45rem; bottom: 0.45rem; width: 2rem; height: 2rem; border-radius: 50%;
  opacity: 0; translate: 0 6px;
}
.check {
  left: 0.45rem; top: 0.55rem; width: 1.35rem; height: 1.35rem; border-radius: 4px;
  color: transparent; opacity: 0; scale: 0.8;
}
.fav {
  right: 0.45rem; top: 0.55rem; width: 1.6rem; height: 1.6rem; border-radius: 6px;
  opacity: 0; translate: 0 -4px;
}
.fav.on { opacity: 1; translate: 0 0; color: var(--star); }
.alike {
  right: 0.45rem; top: 2.45rem; width: 1.6rem; height: 1.6rem; border-radius: 6px;
  opacity: 0; translate: 0 -4px;
}
.tile:hover .play, .tile:focus-within .play, .playing .play { opacity: 1; translate: 0 0; }
.tile:hover .alike, .tile:hover .fav { opacity: 1; translate: 0 0; }
.tile:hover .check, .selecting .check { opacity: 1; scale: 1; }
.checked .check { opacity: 1; scale: 1; background: var(--text); border-color: var(--text); color: var(--bg); animation: pop var(--dur-3) var(--ease-pop); }
/* The tick draws itself in. */
.check path { stroke-dasharray: 14; stroke-dashoffset: 14; transition: stroke-dashoffset var(--dur-2) var(--ease-out) 60ms; }
.checked .check path { stroke-dashoffset: 0; }
@keyframes pop { from { scale: 0.5; } }
.play:hover, .check:hover, .alike:hover, .fav:hover { border-color: var(--muted); scale: 1.1; }
.play:active, .check:active, .alike:active, .fav:active { scale: 0.92; transition-duration: 60ms; }
.playing .play { background: var(--kind); border-color: var(--kind); color: var(--bg); }

/* Turning off transitions alone leaves an instant jump on hover. */
@media (prefers-reduced-motion: reduce) {
  .tile:hover .art, .tile:hover .overlay { translate: none; }
  .tile:hover img.loaded { scale: 1; }
}

/* Touch screens have no hover: keep the play button visible. */
@media (hover: none) {
  .play { opacity: 1; }
}
</style>
