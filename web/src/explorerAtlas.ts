// Small thumbnails for the mesh explorer's far rows, many to a texture. A model far off is a few dozen pixels tall,
// so its stand-in needs no more than that, and thousands of them as separate sprites would be thousands of textures
// and draws. Instead each page of the atlas is one texture of 256 tiles drawn by one instanced sprite, every tile an
// instance with its own place and size (a size of nothing hides it). Only the explorer imports this.
import * as THREE from 'three/webgpu'
import { bufferAttribute, texture, uv } from 'three/tsl'

/** A page is SIDE pixels square, cut into tiles TILE pixels square; a clear GUTTER round each picture keeps its
 *  neighbors from bleeding into it as the texture is drawn smaller. */
const SIDE = 1024
const TILE = 64
const GUTTER = 4
const ACROSS = SIDE / TILE
const PER_PAGE = ACROSS * ACROSS
/** The most pixels a tile's picture has on its longer side: drawn any bigger than this, it blurs. */
export const TILE_PX = TILE - 2 * GUTTER
/** A page's texture is sent to the GPU at most this often (milliseconds), however many tiles land on it meanwhile. */
const UPLOAD_EVERY = 150

/** A tile, taken (`reserve`) and then drawn (`draw`): its picture's width over its height once drawn. */
export interface Tile {
  page: number
  slot: number
  aspect: number
}

interface Page {
  canvas: HTMLCanvasElement
  ctx: CanvasRenderingContext2D
  map: THREE.CanvasTexture
  /** Each instance's middle, width and height, and the part of the page its picture takes (offset, then scale). */
  pos: THREE.InstancedBufferAttribute
  size: THREE.InstancedBufferAttribute
  rect: THREE.InstancedBufferAttribute
  sprite: THREE.Sprite
  free: number[]
  stale: boolean
  sent: number
}

export class ThumbAtlas {
  private scene: THREE.Scene
  private maxPages: number
  private pages: Page[] = []

  constructor(scene: THREE.Scene, maxPages = 16) {
    this.scene = scene
    this.maxPages = maxPages
  }

  /** As many tiles as the atlas can hold. */
  get capacity(): number {
    return this.maxPages * PER_PAGE
  }

  /** A free tile, a new page made if every page is full; null when the atlas is full. */
  reserve(): Tile | null {
    let page = this.pages.findIndex((p) => p.free.length)
    if (page < 0) {
      if (this.pages.length >= this.maxPages) return null
      page = this.pages.length
      this.pages.push(this.makePage())
    }
    return { page, slot: this.pages[page].free.pop()!, aspect: 1 }
  }

  /** Draw a picture into a tile, fitted to it, and note which part of the page it takes. Hidden until `show`. */
  draw(tile: Tile, picture: CanvasImageSource & { width: number; height: number }) {
    const p = this.pages[tile.page]
    const { width: w, height: h } = picture
    const k = TILE_PX / Math.max(w, h, 1)
    const dw = Math.max(1, Math.round(w * k))
    const dh = Math.max(1, Math.round(h * k))
    const x = (tile.slot % ACROSS) * TILE
    const y = Math.floor(tile.slot / ACROSS) * TILE
    const px = x + GUTTER + Math.floor((TILE_PX - dw) / 2)
    const py = y + GUTTER + (TILE_PX - dh)
    p.ctx.clearRect(x, y, TILE, TILE)
    p.ctx.drawImage(picture, px, py, dw, dh)
    // The page is flipped as it's sent (a canvas counts rows down, a texture up).
    p.rect.setXYZW(tile.slot, px / SIDE, 1 - (py + dh) / SIDE, dw / SIDE, dh / SIDE)
    p.rect.needsUpdate = true
    p.stale = true
    tile.aspect = dw / dh
  }

  /** Stand a tile's picture at a point, as wide and tall as given (in meters), facing the camera. */
  show(tile: Tile, x: number, y: number, z: number, width: number, height: number) {
    const p = this.pages[tile.page]
    p.pos.setXYZ(tile.slot, x, y, z)
    p.size.setXY(tile.slot, width, height)
    p.pos.needsUpdate = true
    p.size.needsUpdate = true
  }

  hide(tile: Tile) {
    const p = this.pages[tile.page]
    p.size.setXY(tile.slot, 0, 0)
    p.size.needsUpdate = true
  }

  /** Give a tile back. */
  free(tile: Tile) {
    const p = this.pages[tile.page]
    if (!p) return
    this.hide(tile)
    p.free.push(tile.slot)
  }

  /** Send the pages drawn on since they were last sent, each no more often than UPLOAD_EVERY. True while some
   *  wait their turn, so the stage keeps drawing until they're up. */
  flush(now: number): boolean {
    let waiting = false
    for (const p of this.pages) {
      if (!p.stale) continue
      if (now - p.sent < UPLOAD_EVERY) {
        waiting = true
        continue
      }
      p.map.needsUpdate = true
      p.stale = false
      p.sent = now
    }
    return waiting
  }

  dispose() {
    for (const p of this.pages) {
      p.sprite.removeFromParent()
      p.map.dispose()
      p.sprite.material.dispose()
    }
    this.pages = []
  }

  private makePage(): Page {
    const canvas = document.createElement('canvas')
    canvas.width = SIDE
    canvas.height = SIDE
    const ctx = canvas.getContext('2d')!
    const map = new THREE.CanvasTexture(canvas)
    map.colorSpace = THREE.SRGBColorSpace
    map.anisotropy = 4
    const pos = new THREE.InstancedBufferAttribute(new Float32Array(PER_PAGE * 3), 3)
    const size = new THREE.InstancedBufferAttribute(new Float32Array(PER_PAGE * 2), 2)
    const rect = new THREE.InstancedBufferAttribute(new Float32Array(PER_PAGE * 4), 4)
    for (const a of [pos, size, rect]) a.setUsage(THREE.DynamicDrawUsage)
    // Cut out rather than blended: no sorting, and each writes its depth like the models do.
    const material = new THREE.SpriteNodeMaterial({ transparent: false, alphaTest: 0.35 })
    material.positionNode = bufferAttribute(pos, 'vec3' as const)
    material.scaleNode = bufferAttribute(size, 'vec2' as const)
    const r = bufferAttribute(rect, 'vec4' as const)
    material.colorNode = texture(map, uv().mul(r.zw).add(r.xy))
    const sprite = new THREE.Sprite(material)
    sprite.count = PER_PAGE
    // Its tiles are spread over the whole floor: none is left out by the sprite's own bounds.
    sprite.frustumCulled = false
    this.scene.add(sprite)
    // Taken from the front, so the first tiles are the first slots.
    const free = Array.from({ length: PER_PAGE }, (_, i) => PER_PAGE - 1 - i)
    return { canvas, ctx, map, pos, size, rect, sprite, free, stale: false, sent: 0 }
  }
}
