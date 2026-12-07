<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { api, type Asset, type AssetPatch } from '../api'
import { t } from '../i18n'
import { showError, showOk } from '../ui'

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

/** The materials the server knows the weight of (`MATERIALS` in physical.rs), saved by these names and shown in the
 *  page's language; any other word may be typed (one that names one of these, like "oak", is weighed as it). */
const MATERIAL_NAMES: Record<string, () => string> = {
  wood: () => t('measured-material-wood'),
  metal: () => t('measured-material-metal'),
  plastic: () => t('measured-material-plastic'),
  glass: () => t('measured-material-glass'),
  ceramic: () => t('measured-material-ceramic'),
  stone: () => t('measured-material-stone'),
  concrete: () => t('measured-material-concrete'),
  fabric: () => t('measured-material-fabric'),
  paper: () => t('measured-material-paper'),
  plant: () => t('measured-material-plant'),
  produce: () => t('measured-material-produce'),
  rubber: () => t('measured-material-rubber'),
  leather: () => t('measured-material-leather'),
}
const MATERIALS = Object.keys(MATERIAL_NAMES)
const materialName = (m: string) => MATERIAL_NAMES[m]?.() ?? m
/** A typed material: one of MATERIALS when it's that one's name in the page's language. */
function materialKey(typed: string): string {
  const lower = typed.toLocaleLowerCase()
  return MATERIALS.find((m) => m === lower || materialName(m).toLocaleLowerCase() === lower) ?? typed
}
/** The sides of the file, going round to the right from glTF's front. */
const SIDES = ['+z', '+x', '-z', '-x'] as const
type Side = (typeof SIDES)[number]

interface Valued {
  value: string | number
  source: 'set' | 'guessed' | 'estimated' | 'file'
  /** A guessed material: the word it was guessed from. */
  word?: string
  /** An estimated weight: what it was worked out from (see `estimate` in physical.rs). */
  basis?: 'solid' | 'walls'
  material?: string
  density_kg_m3?: number
  volume_m3?: number
  area_m2?: number
  wall_mm?: number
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
// A new front is a new picture: the address changes with it.
const src = computed(
  () =>
    `/api/assets/${props.asset.id}/measured?f=${encodeURIComponent(front.value)}`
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
  const was = props.asset.fields?.[key] ?? ''
  draft.value = key === 'material' ? materialName(was) : was
}
/** A typed weight in kilograms, as the server reads it (`parse_kg` in physical.rs): `25`, `25 kg`, `1,5`. */
function kilograms(typed: string): number | null {
  const n = Number(typed.trim().toLowerCase().replace(/kg$/, '').trim().replace(',', '.'))
  return typed.trim() && Number.isFinite(n) && n >= 0 ? n : null
}
async function commit() {
  const key = editing.value
  if (!key) return
  editing.value = null
  const typed = draft.value.trim()
  const value = key === 'material' && typed ? materialKey(typed) : typed
  const was = props.asset.fields?.[key] ?? ''
  if (value === was) return
  if (key === 'weight_kg' && value && kilograms(value) === null) {
    showError(t('measured-weight-invalid'))
    return
  }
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
  if (typeof v.value === 'number') return `${v.source === 'estimated' ? '≈ ' : ''}${v.value.toLocaleString()}${unit}`
  return materialName(String(v.value))
}
/** Three significant figures: what a guess was worked out from, said no finer than it's worth. */
const figure = (n: number | undefined) => Number((n ?? 0).toPrecision(3))
function note(v: Valued | undefined): string {
  if (!v || v.source === 'set') return ''
  if (v.source === 'guessed' && v.word) return t('measured-guessed-word', { word: v.word })
  if (v.source === 'estimated') {
    const material = materialName(v.material ?? '')
    const density = v.density_kg_m3 ?? 0
    if (v.basis === 'solid') return t('measured-estimated-solid', { volume: figure(v.volume_m3), density: density, material: material })
    if (v.basis === 'walls') {
      return t('measured-estimated-walls', { area: figure(v.area_m2), wall: v.wall_mm ?? 0, density: density, material: material })
    }
  }
  return ''
}
/** The views with a "This is the front" button under them, by quarter turns to the right from the front. */
const VIEWS = [() => t('measured-view-right'), () => t('measured-view-back'), () => t('measured-view-left')]
const viewLabel = (steps: number) => t('measured-make-front-view', { view: VIEWS[steps - 1]() })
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
          <datalist id="measured-materials"><option v-for="m in MATERIALS" :key="m" :value="materialName(m)" /></datalist>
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
          <button type="button" class="linkish small" :aria-label="viewLabel(1)" @click="makeFront(1)">{{ t('measured-make-front') }}</button>
        </div>
        <div class="row second" aria-hidden="true">
          <img :src="src" alt="" @error="failed = true" />
        </div>
        <div v-if="editor && loaded && !failed" class="fronts" role="group" :aria-label="t('measured-front')">
          <button type="button" class="linkish small" :aria-label="viewLabel(2)" @click="makeFront(2)">{{ t('measured-make-front') }}</button>
          <button type="button" class="linkish small" :aria-label="viewLabel(3)" @click="makeFront(3)">{{ t('measured-make-front') }}</button>
          <span />
        </div>
      </div>
      <p v-if="failed" class="how">{{ t('measured-failed') }}</p>
  </section>
</template>

<style scoped>
.measured dl { align-items: first baseline; row-gap: 0.15rem; }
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
