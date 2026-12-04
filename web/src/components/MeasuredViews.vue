<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { api, type Asset, type AssetPatch } from '../api'
import { t } from '../i18n'
import { showOk } from '../ui'

// A model's measured views (a 3/4 view, then flat front, right, back, left and top views over a metric grid), and what
// it's made of, what it weighs and which side is its front: each a person's when set here, otherwise what the server
// worked out, said as a guess. The strip is drawn the first time a model is opened, and kept. It's six panels in a row,
// shown as two rows of three so it fits a narrow panel.
const props = defineProps<{
  asset: Asset
  editor: boolean
  save: (patch: AssetPatch) => Promise<boolean>
}>()
const emit = defineEmits<{ updated: [asset: Asset] }>()

/** The materials the server knows the weight of (`MATERIALS` in physical.rs); any other word may be typed. */
const MATERIALS = ['wood', 'metal', 'plastic', 'glass', 'ceramic', 'stone', 'concrete', 'fabric', 'paper', 'rubber', 'leather', 'food']
/** The sides of the file, going round to the right from glTF's front. */
const SIDES = ['+z', '+x', '-z', '-x'] as const
type Side = (typeof SIDES)[number]

interface Valued {
  value: string | number
  source: 'set' | 'guessed' | 'estimated' | 'file'
  how?: string
}
interface Physical {
  front?: Valued
  material?: Valued
  weight_kg?: Valued
}

const loaded = ref(false)
const failed = ref(false)
/** One of the separate pieces the file holds, drawn alone; '' for the whole file. */
const piece = ref('')
watch(() => props.asset.id, () => {
  loaded.value = false
  failed.value = false
  piece.value = ''
})

const physical = computed(() => (props.asset.meta?.physical ?? {}) as Physical)
const front = computed<Side>(() => {
  const v = physical.value.front?.value
  return (SIDES as readonly string[]).includes(String(v)) ? (v as Side) : '+z'
})
// A new front is a new picture: the address changes with it. `c=2`: strips were once sent to be kept for a year, and
// one drawn again since (a fix to the drawing) is now asked for afresh each time; the new address leaves the copies
// browsers kept before behind.
const src = computed(
  () =>
    `/api/assets/${props.asset.id}/measured?c=2&f=${encodeURIComponent(front.value)}`
    + (piece.value ? `&object=${encodeURIComponent(piece.value)}` : ''),
)
watch(src, () => {
  loaded.value = false
  failed.value = false
})

/** Drawing the strip measures the model: its size, volume and material guess arrive with the asset read again. */
async function onLoad() {
  loaded.value = true
  const measured = props.asset.meta?.measured as { front?: string } | undefined
  if (measured?.front === front.value) return
  try {
    emit('updated', await api.asset(props.asset.id))
  } catch {
    // The facts show next time the asset is opened.
  }
}

/** Which side of the file a view shows now: `steps` quarter turns to the right of the current front. */
function sideAt(steps: number): Side {
  return SIDES[(SIDES.indexOf(front.value) + steps) % 4]
}
async function makeFront(steps: number) {
  const was = props.asset.fields?.front ?? ''
  const side = sideAt(steps)
  if (!(await props.save({ fields: { front: side === '+z' ? '' : side } }))) return
  showOk(t('measured-front-saved'), { label: t('asset-undo'), run: () => void props.save({ fields: { front: was } }) })
}

// Material and weight, edited where they're shown.
const editing = ref<'material' | 'weight_kg' | null>(null)
const draft = ref('')
function start(key: 'material' | 'weight_kg') {
  if (!props.editor) return
  editing.value = key
  draft.value = props.asset.fields?.[key] ?? ''
}
async function commit() {
  const key = editing.value
  if (!key) return
  editing.value = null
  const value = draft.value.trim()
  const was = props.asset.fields?.[key] ?? ''
  if (value === was) return
  if (key === 'weight_kg' && value && !(Number(value.replace(/kg$/i, '').trim()) >= 0)) return
  if (!(await props.save({ fields: { [key]: value } }))) return
  const field = key === 'material' ? t('measured-material') : t('measured-weight')
  showOk(value ? t('asset-field-saved', { field }) : t('asset-field-cleared', { field }), {
    label: t('asset-undo'),
    run: () => void props.save({ fields: { [key]: was } }),
  })
}
function onKey(e: KeyboardEvent) {
  if (e.key === 'Enter') {
    e.preventDefault()
    void commit()
  } else if (e.key === 'Escape') {
    e.preventDefault()
    e.stopPropagation()
    editing.value = null
  }
}

function shown(v: Valued | undefined, unit = ''): string {
  if (!v) return ''
  const value = typeof v.value === 'number' ? `${v.source === 'estimated' ? '≈ ' : ''}${v.value}${unit}` : String(v.value)
  return value
}
function note(v: Valued | undefined): string {
  if (!v || v.source === 'set') return ''
  if (v.source === 'guessed') return t('measured-guessed', { how: v.how ?? '' })
  if (v.source === 'estimated') return t('measured-estimated', { how: v.how ?? '' })
  return ''
}
interface Piece {
  name: string
  size_m: [number, number, number]
}
const pieces = computed(() => (props.asset.meta?.measured as { objects?: Piece[] } | undefined)?.objects ?? [])
const cm = (m: number) => Math.round(m * 100)
const sizeOf = (p: Piece) => `${cm(p.size_m[0])} × ${cm(p.size_m[1])} × ${cm(p.size_m[2])} cm`
</script>

<template>
  <section class="measured">
    <h3>{{ t('measured-heading') }}</h3>
    <dl>
      <dt>{{ t('measured-material') }}</dt>
      <dd>
        <template v-if="editing === 'material'">
          <input v-model="draft" class="field inline" list="measured-materials" :aria-label="t('measured-material')" :placeholder="shown(physical.material)" maxlength="60" autocomplete="off" @keydown="onKey" @blur="commit" />
          <datalist id="measured-materials"><option v-for="m in MATERIALS" :key="m" :value="m" /></datalist>
        </template>
        <button v-else type="button" class="show" :class="{ empty: !physical.material, guess: physical.material && physical.material.source !== 'set' }" :disabled="!editor" @click="start('material')">
          {{ shown(physical.material) || (editor ? t('asset-field-add') : t('measured-unknown')) }}
        </button>
        <small v-if="note(physical.material)" class="how">{{ note(physical.material) }}</small>
      </dd>
      <dt>{{ t('measured-weight') }}</dt>
      <dd>
        <template v-if="editing === 'weight_kg'">
          <input v-model="draft" class="field inline" inputmode="decimal" :aria-label="t('measured-weight')" placeholder="kg" maxlength="20" autocomplete="off" @keydown="onKey" @blur="commit" />
        </template>
        <button v-else type="button" class="show" :class="{ empty: !physical.weight_kg, guess: physical.weight_kg && physical.weight_kg.source !== 'set' }" :disabled="!editor" @click="start('weight_kg')">
          {{ shown(physical.weight_kg, ' kg') || (editor ? t('asset-field-add') : t('measured-unknown')) }}
        </button>
        <small v-if="note(physical.weight_kg)" class="how">{{ note(physical.weight_kg) }}</small>
        <small v-else-if="!physical.weight_kg && !asset.meta?.measured" class="how">{{ t('measured-weight-after-views') }}</small>
      </dd>
      <dt>{{ t('measured-front') }}</dt>
      <dd>
        <span class="value">{{ physical.front?.source === 'set' ? t('measured-front-set', { side: front }) : t('measured-front-file') }}</span>
      </dd>
    </dl>

      <label v-if="pieces.length" class="piece">
        {{ t('measured-piece') }}
        <select v-model="piece" class="field">
          <option value="">{{ t('measured-whole-file') }}</option>
          <option v-for="p in pieces" :key="p.name" :value="p.name">{{ p.name }} ({{ sizeOf(p) }})</option>
        </select>
      </label>
      <div class="strip">
        <!-- The one picture twice, each showing half: 3/4, front, right, then back, left, top. -->
        <div class="row">
          <img :src="src" :alt="t('measured-alt')" @load="onLoad" @error="failed = true" />
        </div>
        <div v-if="editor && loaded && !failed" class="fronts" role="group" :aria-label="t('measured-front')">
          <span />
          <span class="current">{{ t('measured-is-front') }}</span>
          <button type="button" class="linkish small" @click="makeFront(1)">{{ t('measured-make-front') }}</button>
        </div>
        <div class="row second" aria-hidden="true">
          <img :src="src" alt="" @error="failed = true" />
        </div>
        <div v-if="editor && loaded && !failed" class="fronts" role="group" :aria-label="t('measured-front')">
          <button type="button" class="linkish small" @click="makeFront(2)">{{ t('measured-make-front') }}</button>
          <button type="button" class="linkish small" @click="makeFront(3)">{{ t('measured-make-front') }}</button>
          <span />
        </div>
      </div>
      <p v-if="failed" class="how">{{ t('measured-failed') }}</p>
  </section>
</template>

<style scoped>
.measured dl { align-items: center; row-gap: 0.15rem; }
.measured dd { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0.2rem 0.5rem; min-width: 0; }
.show {
  min-width: 0; padding: 0.2rem 0.4rem; margin-left: -0.4rem; border: 0; border-radius: 4px; background: none;
  color: var(--text); font: inherit; text-align: left; cursor: text;
}
.show:disabled { cursor: auto; }
.show:not(:disabled):hover { background: color-mix(in srgb, var(--text) 6%, transparent); box-shadow: inset 0 0 0 1px var(--line); }
.show:focus-visible { outline: 2px solid var(--accent); outline-offset: 0; }
.show.empty { color: var(--faint); }
.show.guess { font-style: italic; }
.how { color: var(--muted); font-size: 0.75rem; }
input.inline { padding: 0.2rem 0.4rem; margin-left: -0.4rem; font-size: inherit; }
.strip { margin-top: 0.6rem; }
/* Each row is half the strip: the picture at twice the row's width, the second row shifted to its right half. */
.row { overflow: hidden; border-radius: 6px; }
.row + .row, .fronts + .row { margin-top: 0.4rem; }
.row img { display: block; width: 200%; max-width: none; height: auto; }
.row.second img { margin-left: -100%; }
/* One cell under each panel of the row above. */
.fronts { display: grid; grid-template-columns: repeat(3, 1fr); text-align: center; font-size: 0.75rem; margin-top: 0.2rem; }
.fronts .current { color: var(--muted); }
.piece { display: flex; align-items: center; gap: 0.5rem; margin-top: 0.6rem; font-size: 0.85rem; }
.piece select { min-width: 0; max-width: 100%; }
</style>
<style scoped src="./detailSection.css"></style>
