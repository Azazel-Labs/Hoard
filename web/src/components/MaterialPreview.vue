<script setup lang="ts">
// The side panel's material preview: the material on a sphere (or a cube or plane) to orbit in place, and the
// expand button (or a double-click) opens the full-screen viewer. The scene itself is MaterialStage, shared with it.
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { thumbUrl, type Asset, type MaterialInfo } from '../api'
import { t } from '../i18n'
import { MaterialStage, SHAPES, type Shape } from '../materialStage'

const props = defineProps<{ asset: Asset; material: MaterialInfo; paused?: boolean }>()
const emit = defineEmits<{ expand: [] }>()

function shapeLabel(s: Shape): string {
  switch (s) {
    case 'sphere': return t('material-shape-sphere')
    case 'cube': return t('material-shape-cube')
    case 'plane': return t('material-shape-plane')
  }
}

const host = ref<HTMLDivElement | null>(null)
const status = ref<'loading' | 'ready' | 'error'>('loading')
const error = ref('')
const shape = ref<Shape>('sphere')
let stage: MaterialStage | null = null
/** The thumbnail, shown until the first map is on the material: before then it's a plain white shape. */
const poster = computed(() => (props.asset.has_thumb ? thumbUrl(props.asset) : ''))
const painted = ref(false)
let paintLate: ReturnType<typeof setTimeout> | undefined

async function setup() {
  teardown()
  status.value = 'loading'
  shape.value = 'sphere'
  painted.value = false
  if (!host.value) return
  const s = new MaterialStage(host.value)
  stage = s
  s.onMaps = (roles) => {
    if (roles.length && stage === s) painted.value = true
  }
  // A material whose maps never arrive still gets its live shape in the end.
  paintLate = setTimeout(() => stage === s && (painted.value = true), 8000)
  try {
    await s.load(props.material, props.asset.pack_id, 1024)
    if (stage !== s) return
    s.setPaused(!!props.paused)
    status.value = 'ready'
  } catch (e) {
    if (stage !== s) return
    status.value = 'error'
    error.value = (e as Error).message
  }
}

function teardown() {
  clearTimeout(paintLate)
  stage?.dispose()
  stage = null
}

watch(shape, (v) => stage?.setShape(v))
watch(() => props.paused, (p) => stage?.setPaused(!!p))
watch(() => props.asset.id, setup)
onMounted(setup)
onBeforeUnmount(teardown)
</script>

<template>
  <div class="mp">
    <div ref="host" class="canvas checker" @dblclick="emit('expand')" />
    <Transition name="poster"><img v-if="poster && (!painted || status === 'error')" :key="poster" class="poster" :src="poster" alt="" /></Transition>
    <p v-if="status === 'loading' || (poster && !painted && status === 'ready')" class="overlay" :class="{ corner: poster }">{{ t('material-loading') }}</p>
    <p v-else-if="status === 'error'" class="overlay err" :class="{ corner: poster }">{{ t('material-preview-failed', { error }) }}</p>
    <button type="button" class="expand" :title="t('model-full-screen')" :aria-label="t('material-open-full-screen')" @click="emit('expand')">
      <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M2.5 6V2.5H6M10 2.5h3.5V6M13.5 10v3.5H10M6 13.5H2.5V10" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" /></svg>
    </button>
    <div v-if="status === 'ready'" class="hud">
      <div class="shapes" role="group" :aria-label="t('material-group-shape')">
        <button v-for="s in SHAPES" :key="s" type="button" :aria-pressed="shape === s" @click="shape = s">{{ shapeLabel(s) }}</button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.mp { position: relative; }
.canvas {
  aspect-ratio: 4 / 3; border-radius: var(--r-tile); border: 1px solid var(--line); overflow: hidden;
  box-shadow: inset 0 3px 0 var(--k-material); cursor: grab; touch-action: none;
}
.canvas:active { cursor: grabbing; }
.canvas :deep(canvas) { display: block; width: 100%; height: 100%; }
.overlay { position: absolute; inset: 0; display: grid; place-items: center; margin: 0; color: var(--muted); font-size: var(--step--1); padding: 1rem; text-align: center; pointer-events: none; }
.err { color: var(--danger); }
/* The asset's thumbnail holds the place until the live view has something to show, then fades into it. */
.poster {
  position: absolute; inset: 1px; width: calc(100% - 2px); height: calc(100% - 2px); object-fit: contain; padding: 6%;
  border-radius: var(--r-tile); pointer-events: none;
}
.poster-leave-active { transition: opacity var(--dur-3) var(--ease-out); }
.poster-leave-to { opacity: 0; }
/* With a picture showing, "Loading" steps down to a quiet note in the corner. */
.overlay.corner {
  inset: 0.5rem auto auto 0.5rem; display: block; padding: 0.15rem 0.5rem; border-radius: var(--r-chip);
  background: color-mix(in srgb, var(--panel) 85%, transparent); font-size: 0.72rem;
}
.expand {
  position: absolute; top: 0.5rem; right: 0.5rem; display: grid; place-items: center; width: 1.9rem; height: 1.9rem;
  border: 1px solid var(--line); border-radius: var(--r-chip); background: var(--panel); color: var(--muted); cursor: pointer;
  box-shadow: var(--elev-1); transition: color var(--dur-1), background-color var(--dur-1), scale var(--dur-1) var(--ease-out);
}
.expand:hover { color: var(--text); background: var(--raised); }
.expand:active { scale: 0.92; }
.hud { display: flex; flex-wrap: wrap; gap: 0.5rem 0.9rem; align-items: center; margin-top: 0.45rem; font-size: 0.78rem; color: var(--muted); }
.shapes { display: inline-flex; gap: 2px; padding: 2px; border: 1px solid var(--line); border-radius: var(--r-chip); }
.shapes button {
  padding: 0.1rem 0.5rem; border: 0; border-radius: 3px; background: none; color: var(--muted); font-size: 0.75rem; cursor: pointer;
  transition: color var(--dur-1), background-color var(--dur-1);
}
.shapes button:hover { color: var(--text); background: var(--raised); }
.shapes button[aria-pressed='true'] { color: var(--text); background: var(--raised); box-shadow: inset 0 0 0 1px var(--line); }
</style>
