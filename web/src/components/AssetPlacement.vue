<script setup lang="ts">
// Where a model stands and what can stand on it (see api/placement.rs): its footprint, and its support surfaces with
// their height, usable size and the room above them, and the room it needs around it as agents and people wrote it
// down. Worked out on the server the first time it's asked for, so it's only asked for when this is opened.
import { computed, ref, watch } from 'vue'
import { api, type Asset, type Placement, type PlacementSurface } from '../api'
import { formatNumber, t } from '../i18n'

const props = defineProps<{ asset: Asset }>()

const open = ref(false)
const placement = ref<Placement | null>(null)
const error = ref('')
const busy = ref(false)

async function load() {
  const id = props.asset.id
  busy.value = true
  error.value = ''
  try {
    const got = await api.placement(id)
    if (props.asset.id === id) placement.value = got
  } catch (e) {
    if (props.asset.id === id) error.value = (e as Error).message
  } finally {
    busy.value = false
  }
}
watch(
  () => props.asset.id,
  () => {
    placement.value = null
    error.value = ''
    if (open.value) void load()
  },
)
function toggled(e: Event) {
  open.value = (e.target as HTMLDetailsElement).open
  if (open.value && !placement.value && !busy.value) void load()
}

const meters = (m: number) => formatNumber(m, { style: 'unit', unit: 'meter', maximumFractionDigits: 2 })
const SIDE_NAMES: Record<string, () => string> = {
  front: () => t('placement-side-front'),
  back: () => t('placement-side-back'),
  left: () => t('placement-side-left'),
  right: () => t('placement-side-right'),
  top: () => t('placement-side-top'),
}
const clearance = computed(() =>
  Object.entries(placement.value?.clearance ?? {}).map(([side, c]) => ({
    side: SIDE_NAMES[side]?.() ?? side,
    value: meters(c.value_m),
    corrected: true,
  })),
)
const footprint = computed(() => {
  const f = placement.value?.footprint
  return f ? t('placement-surface-size', { width: meters(f.width_m), depth: meters(f.depth_m) }) : ''
})
const pivot = computed(() => placement.value?.pivot_above_floor_m ?? 0)
const corrected = (s: PlacementSurface) => s.source !== 'computed'
</script>

<template>
  <details class="placement" @toggle="toggled">
    <summary><h3>{{ t('placement-heading') }}</h3></summary>
    <p class="note">{{ t('placement-what') }}</p>
    <p v-if="busy" class="note">{{ t('placement-working') }}</p>
    <p v-else-if="error" class="note">{{ t('placement-failed', { error }) }}</p>
    <template v-else-if="placement">
      <dl class="facts">
        <dt>{{ t('placement-footprint') }}</dt>
        <dd>
          {{ footprint }}
          <span v-if="placement.footprint.contact.length" class="faint">
            · {{ t('placement-contact', { count: placement.footprint.contact.length }) }}
          </span>
          <span v-if="Math.abs(pivot) >= 0.005" class="faint">
            · {{ t('placement-pivot', { height: meters(pivot) }) }}
          </span>
        </dd>
        <template v-if="clearance.length">
          <dt>{{ t('placement-clearance') }}</dt>
          <dd>
            <span v-for="c in clearance" :key="c.side" class="side">{{ c.side }} {{ c.value }}</span>
          </dd>
        </template>
      </dl>
      <h4>{{ t('placement-surfaces') }}</h4>
      <p v-if="!placement.surfaces.length" class="note">{{ t('placement-none') }}</p>
      <ol v-else class="surfaces">
        <li v-for="s in placement.surfaces" :key="s.id" :class="{ unusable: s.usable === false }">
          <span class="size">{{ t('placement-surface-size', { width: meters(s.width_m), depth: meters(s.depth_m) }) }}</span>
          <span>{{ t('placement-surface-height', { height: meters(s.height_m) }) }}</span>
          <span class="faint">{{
            s.clear_m == null ? t('placement-open-above') : t('placement-clear-above', { height: meters(s.clear_m) })
          }}</span>
          <span v-if="s.usable === false" class="tag">{{ t('placement-not-usable') }}</span>
          <span v-else-if="corrected(s)" class="tag">{{ t('placement-corrected') }}</span>
          <span class="mono faint">{{ s.id }}</span>
        </li>
      </ol>
    </template>
  </details>
</template>

<style scoped src="./detailSection.css"></style>
<style scoped>
summary { cursor: pointer; }
summary h3 { display: inline; }
h4 { margin: 0.5rem 0 0.25rem; font-size: var(--step--1); }
.note { margin: 0 0 0.5rem; color: var(--faint); font-size: var(--step--1); }
.facts { display: grid; grid-template-columns: max-content 1fr; gap: 0.3rem 0.8rem; margin: 0; font-size: var(--step--1); }
.facts dd { margin: 0; }
.side + .side::before { content: ' · '; color: var(--faint); }
.surfaces { display: grid; gap: 0.25rem; margin: 0; padding: 0; list-style: none; font-size: var(--step--1); }
.surfaces li { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0.2rem 0.7rem; }
.size { font-weight: 600; }
.faint, .tag { color: var(--faint); }
.unusable .size { text-decoration: line-through; color: var(--faint); }
.mono { font-family: var(--mono, monospace); font-size: 0.9em; }
</style>
