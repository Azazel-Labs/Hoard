// A loaded model's materials made fit to show: the texture slots a material carries, old Phong and Lambert
// materials remade as PBR ones, the mix-ups that make a model invisible or black undone, and what a texture's name
// says it is.
import * as THREE from 'three/webgpu'
import { abs, attribute, clamp, float, floor, fract, fwidth, max, min, mix, normalGeometry, uniform, vec2, vec3 } from 'three/tsl'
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

/** Whether a material is one an exporter put in for want of one (Unreal's `WorldGridMaterial`, FBX's
 *  `FBX Default Material`, Maya's `lambert1`), left gray: as the server's thumbnails have it (`hoard_render::stand_in`).
 *  A number on the end (`_2`, ` 1`, `.001`) is the same one again. */
export function standIn(name: string, color: THREE.Color | undefined): boolean {
  const base = name.trim().toLowerCase().replace(/\d+$/, '').replace(/[_ .#]+$/, '')
  const named = ['worldgridmaterial', 'defaultmaterial', 'default material', 'default', 'fbx default material', 'lambert',
    'initialshadinggroup', 'no name', 'none'].includes(base)
  return named && gray(color)
}

/** White, or a gray: what's left where nobody chose a color. */
export function gray(color: THREE.Color | undefined): boolean {
  return !color || (Math.abs(color.g - color.r) < 0.03 && Math.abs(color.b - color.r) < 0.03)
}

/** A grid line a quarter of a square apart, a pixel wide wherever it's seen from: 1 on it, 0 off. */
function gridLine(at: THREE.Node<'vec2'>) {
  const f = at.mul(4)
  const off = abs(fract(f.add(0.5)).sub(0.5)).div(max(fwidth(f), vec2(1e-4)))
  return float(1).sub(clamp(min(off.x, off.y), 0, 1))
}

/** Draw a material nobody knows as Unreal draws a slot with no material, as the server's thumbnails do: two grays in
 *  squares, in the model's own space (a model without texture coordinates shows it too, and it doesn't slide as a
 *  character moves), with finer lines on them. [`sizeCheckers`] sizes the squares to the model. */
export function wearChecker(m: AnyMaterial) {
  const cell = uniform(1)
  const q = attribute('position', 'vec3').div(cell)
  const c = floor(q)
  const odd = fract(c.x.add(c.y).add(c.z).mul(0.5)).mul(2)
  // Lines across whichever two axes the surface faces least, blended where it's on a slant.
  const n = abs(normalGeometry)
  const w = n.mul(n).div(n.dot(n).max(1e-6))
  const line = gridLine(q.yz).mul(w.x).add(gridLine(q.xz).mul(w.y)).add(gridLine(q.xy).mul(w.z))
  const node = m as AnyMaterial & { colorNode?: unknown; metalness?: number }
  node.colorNode = vec3(mix(mix(float(0.42), float(0.2), odd), float(0.7), line.mul(0.6)))
  if (node.metalness !== undefined) node.metalness = 0
  m.color?.setRGB(1, 1, 1)
  m.userData.checkerCell = cell
  m.needsUpdate = true
}

/** The checker's squares (see [`wearChecker`]) a power of two near an eighth of the model's largest side, so it reads
 *  the same on a pebble and on a house, in each mesh's own units. */
export function sizeCheckers(object: THREE.Object3D) {
  let any = false
  object.traverse((o) => {
    const list = (o as THREE.Mesh).material
    if ((Array.isArray(list) ? list : [list]).some((m) => m?.userData.checkerCell)) any = true
  })
  if (!any) return
  object.updateMatrixWorld(true)
  const size = new THREE.Box3().setFromObject(object).getSize(new THREE.Vector3())
  const side = Math.max(size.x, size.y, size.z, 1e-6)
  const cell = 2 ** Math.round(Math.log2(side / 8))
  object.traverse((o) => {
    const mesh = o as THREE.Mesh
    if (!mesh.isMesh) return
    for (const m of Array.isArray(mesh.material) ? mesh.material : [mesh.material]) {
      const u = m.userData.checkerCell as { value: number } | undefined
      if (u) u.value = cell / Math.max(mesh.matrixWorld.getMaxScaleOnAxis(), 1e-9)
    }
  })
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
