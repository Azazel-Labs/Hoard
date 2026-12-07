// An engine material's numbers (its look) on a three.js material, for both a material's own preview and a model wearing
// it, so it looks alike on either.
import * as THREE from 'three/webgpu'
import type { MaterialLook } from './api'

/** How brightly a scene is lit, which light coming through a surface follows. */
export interface Lights {
  key: number
  hemi: number
  /** The studio room is on. */
  room: boolean
}

/** The viewers' lights in the studio room. */
export const STUDIO: Lights = { key: 1.6, hemi: 0.35, room: true }

/** About how much light the studio room throws on a surface, averaged over all directions. */
const ENV_LIGHT = 0.4

/** Which kinds of map the material has, shown or not. */
export interface HasMaps {
  roughness: boolean
  metalness: boolean
  emissive: boolean
  opacity: boolean
}

/** Put a look's numbers on a material. Its maps, sides and whether `needsUpdate` are the caller's. */
export function putLook(m: THREE.MeshPhysicalMaterial, look: MaterialLook | null, has: HasMaps, normalDx: boolean, lights: Lights) {
  const ns = look?.normal_scale ?? 1
  m.normalScale.set(ns, normalDx ? -ns : ns)
  m.aoMapIntensity = look?.occlusion_strength ?? 1
  // An engine material's color tints its color map (or is the color, without one); the numbers are linear.
  const [r, g, b, a] = look?.base_color ?? [1, 1, 1, 1]
  m.color.setRGB(r, g, b, THREE.LinearSRGBColorSpace)
  // With no roughness map a plain surface reads best a little rough; with no metal map, not metal.
  m.roughness = has.roughness ? (look?.roughness_scale ?? 1) : (look?.roughness ?? 0.6)
  m.metalness = has.metalness ? 1 : (look?.metallic ?? 0)
  putGlow(m, look, has.emissive, lights)
  // Half is the usual 4%: less dims the reflection, more is a denser surface.
  const spec = look?.specular ?? 0.5
  m.specularIntensity = Math.min(1, spec * 2)
  const f = Math.sqrt(0.08 * Math.max(0.5, spec))
  m.ior = (1 + f) / (1 - f)
  const blend = look?.alpha_mode === 'blend'
  m.transparent = blend
  m.opacity = blend ? a : 1
  m.alphaTest = look?.alpha_mode === 'mask' ? (look.alpha_cutoff ?? 0.5) : has.opacity && !blend ? 0.5 : 0
}

/** The light a material gives off, and what comes through it under these lights. */
export function putGlow(m: THREE.MeshPhysicalMaterial, look: MaterialLook | null, map: boolean, lights: Lights) {
  if (look?.emissive) m.emissive.setRGB(...look.emissive, THREE.LinearSRGBColorSpace)
  else m.emissive.set(map ? 0xffffff : 0x000000)
  // Light through a leaf reaches every side of it about evenly, so it's drawn as a glow as bright as the lights are.
  if (look?.subsurface && !map) {
    const [x, y, z] = look.subsurface
    const k = lights.key / (2 * Math.PI) + (lights.hemi * 0.45) / Math.PI + (lights.room ? ENV_LIGHT : 0)
    m.emissive.add(new THREE.Color().setRGB(x * k, y * k, z * k, THREE.LinearSRGBColorSpace))
  }
}
