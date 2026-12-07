// A loaded model's materials made fit to show: the texture slots a material carries, old Phong and Lambert
// materials remade as PBR ones, the mix-ups that make a model invisible or black undone, and what a texture's name
// says it is.
import * as THREE from 'three/webgpu'
import { stemOf } from './modelFiles'

/** Texture slots a material can carry; the "textures off" switch empties them and puts them back. */
export const MAP_SLOTS = [
  'map', 'normalMap', 'bumpMap', 'emissiveMap', 'aoMap', 'roughnessMap', 'metalnessMap', 'alphaMap', 'lightMap',
  'specularMap', 'displacementMap',
] as const
export type MapSlot = (typeof MAP_SLOTS)[number]
export type AnyMaterial = THREE.Material & Partial<Record<MapSlot, THREE.Texture | null>> & {
  color?: THREE.Color; wireframe?: boolean; vertexColors?: boolean
}

/** FBX and OBJ files arrive with Phong or Lambert materials, which only see direct lights: no environment, so they
 *  read flat and dark in a viewer. Remake them as standard PBR materials (same color, maps and transparency) so the
 *  environment lights them like everything else. */
export function toStandard(m: THREE.Material): THREE.Material {
  const old = m as THREE.MeshPhongMaterial & THREE.MeshLambertMaterial
  if (!old.isMeshPhongMaterial && !old.isMeshLambertMaterial) return m
  const shininess = old.isMeshPhongMaterial ? old.shininess : 0
  const s = new THREE.MeshStandardMaterial({
    name: old.name,
    color: old.color,
    map: old.map,
    normalMap: old.normalMap,
    normalScale: old.normalScale,
    bumpMap: old.bumpMap,
    bumpScale: old.bumpScale,
    emissive: old.emissive,
    emissiveMap: old.emissiveMap,
    emissiveIntensity: old.emissiveIntensity,
    alphaMap: old.alphaMap,
    aoMap: old.aoMap,
    aoMapIntensity: old.aoMapIntensity,
    lightMap: old.lightMap,
    displacementMap: old.displacementMap,
    displacementScale: old.displacementScale,
    opacity: old.opacity,
    transparent: old.transparent,
    alphaTest: old.alphaTest,
    side: old.side,
    vertexColors: old.vertexColors,
    flatShading: old.flatShading,
    // Phong shininess runs 0..~100+; glossy surfaces get a tighter highlight, but nothing turns into a mirror.
    roughness: Math.min(1, Math.max(0.35, 1 - Math.sqrt(Math.max(0, shininess) / 120))),
    metalness: 0,
  })
  old.dispose()
  return s
}

/** A material for a slot that wears one of Unreal's: bare, as the whole look comes with that. Vertex colors are left out:
 *  in Unreal they're the material's to use, mostly as masks (how far a leaf sways), not a tint. */
export function toDress(m: THREE.Material): THREE.Material {
  const bare = new THREE.MeshPhysicalMaterial({ name: m.name, side: m.side, flatShading: !!(m as THREE.MeshStandardMaterial).flatShading })
  m.dispose()
  return bare
}

/** Fix what commonly makes an imported model invisible or black in a viewer. */
export function sanitize(m: AnyMaterial, geometry: THREE.BufferGeometry | undefined) {
  // Exporters disagree on what FBX's TransparencyFactor and MTL's `d`/`Tr` mean; a fully transparent material with
  // no alpha texture is almost always that mix-up, not an invisible object.
  if (m.transparent && m.opacity < 0.02 && !m.alphaMap) {
    m.opacity = 1
    m.transparent = false
  }
  // A material marked see-through that nothing on can be (solid color, a texture with no clear texel, no vertex
  // alpha) is an exporter's slip: drawn see-through, it hides nothing behind it, so a box shows its own inside through
  // its walls. Glass (transmission) is see-through on purpose and stays.
  const physical = m as AnyMaterial & { transmission?: number }
  if (
    m.transparent && m.opacity >= 1 && !m.alphaMap && !(physical.transmission && physical.transmission > 0)
    && geometry?.attributes.color?.itemSize !== 4 && (!m.map || solidImage(m.map.image))
  ) {
    m.transparent = false
    m.depthWrite = true
  }
  // Vertex colors that are all black (an empty color layer) multiply the whole model to black.
  const color = geometry?.attributes.color
  if (m.vertexColors && color) {
    let max = 0
    const step = Math.max(1, Math.floor(color.count / 2000))
    for (let i = 0; i < color.count && max < 0.02; i += step) max = Math.max(max, color.getX(i), color.getY(i), color.getZ(i))
    if (max < 0.02) m.vertexColors = false
  }
  for (const slot of ['map', 'emissiveMap'] as const) {
    const t = m[slot]
    if (t) t.colorSpace = THREE.SRGBColorSpace
  }
}

const solid = new WeakMap<object, boolean>()
/** Whether every texel of a texture's picture is fully opaque, looked at no bigger than 256 px across (a clear texel
 *  that small still lowers its neighbors' alpha there). Unknown pictures count as not solid. */
function solidImage(image: unknown): boolean {
  if (!image || typeof image !== 'object') return false
  const known = solid.get(image)
  if (known !== undefined) return known
  let answer = false
  try {
    const src = image as CanvasImageSource & { width: number; height: number }
    const k = Math.min(1, 256 / Math.max(src.width, src.height, 1))
    const w = Math.max(1, Math.round(src.width * k))
    const h = Math.max(1, Math.round(src.height * k))
    const ctx = new OffscreenCanvas(w, h).getContext('2d', { willReadFrequently: true })
    if (ctx) {
      ctx.drawImage(src, 0, 0, w, h)
      const px = ctx.getImageData(0, 0, w, h).data
      answer = true
      for (let i = 3; i < px.length; i += 4) {
        if (px[i] !== 255) {
          answer = false
          break
        }
      }
    }
  } catch {
    answer = false
  }
  solid.set(image, answer)
  return answer
}

/** What a texture's name says it is ("Rock_Albedo", "rock_n", "Rock-Normal"); `skip` for maps a viewer can't use
 *  as they are (height, packed ORM, gloss), null when the name doesn't say. */
export function roleOf(name: string): MapSlot | 'skip' | null {
  const n = stemOf(name)
  // A map-type suffix after a separator: "_n", "-ao", ".bc".
  const end = (s: string) => new RegExp(`(^|[-_. ])(${s})$`).test(n)
  if (/normal|nrm/.test(n) || end('n|nor|norm')) return 'normalMap'
  if (/emissi|emit|glow/.test(n) || end('e')) return 'emissiveMap'
  if (/rough/.test(n) || end('r')) return 'roughnessMap'
  if (/metal/.test(n) || end('m|mt')) return 'metalnessMap'
  if (/occlusion/.test(n) || end('ao|occ')) return 'aoMap'
  if (/height|disp|bump|mask|opacity|alpha|spec|gloss|smooth/.test(n) || end('h|orm|arm|mra|rma|s|g')) return 'skip'
  if (/albedo|base.?colou?r|diffuse/.test(n) || end('diff|dif|col|color|color|d|bc|a|c')) return 'map'
  return null
}
