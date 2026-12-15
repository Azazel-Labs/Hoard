// The live mesh explorer's 3D world: every model a search finds, laid out on a floor in rows like a palette, streamed
// in as the camera comes near and let go again when it's far away. Loading, light, materials and clean-up are the
// model viewers' own (modelStage, modelFiles, modelScene), so a model looks the same here as in its viewer. Only the
// explorer imports this, and it loads on demand.
import * as THREE from 'three/webgpu'
import { abs, cameraPosition, float, fract, fwidth, length, max, min, mix, positionWorld, smoothstep, vec3 } from 'three/tsl'
import { RoundedBoxGeometry } from 'three/addons/geometries/RoundedBoxGeometry.js'
import { api, packFacings, thumbUrl, type Asset } from './api'
import type { SearchParams } from './types/library'
import { trying } from './experiments'
import { TILE_PX, ThumbAtlas, type Tile } from './explorerAtlas'
import { BLANK_PNG, IMAGE_EXTS, extOf, farUrl, loadModel, sourceFor, textureLinks, type FarCopy } from './modelFiles'
import { MAP_SLOTS, sizeCheckers } from './modelMaterials'
import { bindClip, disposeObject, mergeStill } from './modelScene'
import { POSE_SECS, dressModel, standardize, studioRoom, textureManager } from './modelStage'
import { isModelAsset } from './viewers'
import { importScale } from './importOptions'

/** The width of one cell of the floor, and of the square each model is fitted into on it. */
const CELL = 2
const FIT = 1.5
/** Where each model stands: the top of its slab, give or take SINK. */
const DECK = 0.05
/** How far below its model each slab's top is drawn, so a model's flat bottom (a rug, a board, a coin) doesn't fight
 *  the slab for the same pixels. With the slab also biased back in depth, this holds from far off too. */
const SINK = 0.01
/** Normal-size models load and unload at these distances. True-size models use equivalent priorities from their
 *  estimated screen extent. Turning around lets none go; it only stops drawing those out of view. */
const LOAD_RADIUS = 24
const UNLOAD_RADIUS = 34
/** In true-size mode, start fetching at this estimated screen extent. The unload radius below gives a lower
 *  threshold (about 42 px), so crossing the boundary does not repeatedly fetch and discard the model. */
const LOAD_PIXELS = 60
/** With the budget full, a loaded model makes way for one at least this much nearer the camera, so two at about the
 *  same distance never take turns. */
const RETAIN_MARGIN = 6
/** What's behind the camera loads after what's in view at this much more distance. */
const BEHIND = 8
/** With far copies tried (Settings → Experimental), models with more triangles than this come as a far copy,
 *  simplified on the server to a few thousand (`farcopy::SMALL` in hoardd keeps smaller ones whole). One picked is
 *  loaded whole if it has no more than FULL_WHEN_PICKED; a bigger one only when asked (`loadFull`). */
const FAR_OVER = 6000
const FULL_WHEN_PICKED = 100_000
/** About what a far copy draws (`farcopy::BUDGET`), for the budget's guess before it loads. */
const FAR_TRIANGLES = 3000
/** A loaded model looking smaller than this many pixels tall gives way to its thumbnail, staying loaded, and comes
 *  back once it's taller than SPRITE_TO_MODEL (one fitted to its cell, about 19 m and 14 m off in a window 860 px
 *  tall): a model far off costs one picture instead of all its triangles, and flying back to it shows it again at
 *  once. */
const MODEL_TO_SPRITE = 72
const SPRITE_TO_MODEL = 96
/** Thumbnails stand in for models not loaded yet this far out; past it, only the slabs show. Most are small tiles of
 *  the atlas (explorerAtlas), many to a texture and one draw a page: only those near enough that a tile would be blown
 *  up are drawn from the whole thumbnail (`sharp`), and never past SHARP_RADIUS. A tile is given back once its cell
 *  is TILE_KEEP past the edge, so wandering along it doesn't fetch the same ones over and over. */
const THUMB_RADIUS = 100
const SHARP_RADIUS = 46
const TILE_KEEP = 20
/** A tile drawn bigger than this many times its own pixels makes way for the whole thumbnail. */
const TILE_STRETCH = 1.25
/** Boxes for models with no thumbnail show this far out. */
const WIRE_RADIUS = 46
/** The grid on the floor fades out about this far off. */
const FLOOR_RADIUS = 46
/** Names show this far out. */
const LABEL_RADIUS = 18
const MAX_LABELS = 64
/** At most this many models load at once: the server converts each the first time, and the browser decodes each. */
const MAX_IN_FLIGHT = 5
const MAX_THUMBS_IN_FLIGHT = 8
const MAX_TILES_IN_FLIGHT = 16
/** The biggest a model stands with true size on, in meters: a landmark at its real 300 m would bury the rest. With
 *  true size on, each model takes as many cells of the floor as it needs (see `footprint`), so the widest takes
 *  TRUE_SPAN, and the rows are never narrower than that. MARGIN keeps neighbors apart. */
const TRUE_MAX = 24
const MARGIN = 0.4
const TRUE_SPAN = Math.ceil((TRUE_MAX + MARGIN) / CELL)
/** What may stay loaded at once, enough for every model around the camera out to about LOAD_RADIUS; the farthest go
 *  first. */
const BUDGET = { models: 400, bytes: 1024 * 2 ** 20, triangles: 20_000_000 }
const MAX_THUMBS = 480
/** The most results laid out; past this, the rest of the search isn't shown. */
export const MAX_CELLS = 10_000
const PAGE = 100
/** How long to keep drawing for an atlas page waiting its turn to be sent. */
const UPLOAD_WAIT = 200

const COLORS = { background: 0x1a1c21, deck: 0x2b2f37, loading: 0x354157, failed: 0x4a2d30, empty: 0x2f333b }

type CellState = 'idle' | 'loading' | 'ready' | 'failed' | 'empty'
/** What's drawn of a loaded model: its far copy, or all of it. */
type Detail = 'far' | 'full'

interface Cell {
  index: number
  asset: Asset
  /** The middle of the cells of the floor it takes, and how many across and deep (one each, but with true size on). */
  x: number
  z: number
  across: number
  deep: number
  state: CellState
  /** The model, scaled and placed in its cell (see `place`), and its bounds unscaled, as it faces. */
  holder: THREE.Group | null
  natural: THREE.Box3 | null
  /** Where it stands in the world, for picking and framing. */
  box: THREE.Box3
  /** Around its box with room for its clip to move it, for leaving it undrawn while it's out of view. */
  bounds: THREE.Sphere
  mixer: THREE.AnimationMixer | null
  action: THREE.AnimationAction | null
  stopMaps: (() => void) | null
  bytes: number
  triangles: number
  detail: Detail
  /** The whole model is loading to take its far copy's place. */
  upgrading: boolean
  /** Asked to be loaded whole (`loadFull`), however big. */
  wantsFull: boolean
  /** Raised each time its model is let go, so a load that finishes after that knows it's no longer wanted. */
  gen: number
  /** What simplifying it did, while its far copy is what's drawn. */
  far: FarCopy | null
  /** When it was last in view, for the budget. */
  seen: number
  sprite: THREE.Sprite | null
  /** Loaded, but small enough on screen that its thumbnail is drawn instead (see MODEL_TO_SPRITE). */
  small: boolean
  thumb: 'none' | 'loading' | 'ready' | 'failed'
  thumbSeen: number
  /** Its tile in the atlas, and whether it's what's drawn for it now. */
  tile: Tile | null
  tileState: 'none' | 'loading' | 'ready' | 'failed'
  tileShown: boolean
  /** Near enough that its stand-in is the whole thumbnail rather than its tile (see THUMB_RADIUS). */
  sharp: boolean
  wire: THREE.LineSegments | null
  /** Worked out by each pass of `schedule`. */
  dist: number
  /** Distance used for streaming priority: screen-size equivalent in true-size mode, world meters otherwise. */
  priority: number
  inView: boolean
}

export interface ExplorerStats {
  /** Models up, loading, laid out, and how many the search found. */
  loaded: number
  inFlight: number
  known: number
  total: number
  /** Roughly what the loaded models hold on the GPU, in bytes, and how many triangles they draw. */
  bytes: number
  triangles: number
  /** Frames drawn in the last second (none while nothing moves). */
  fps: number
  speed: number
  /** Models drawn from their far copies, and how long simplifying them took on average, in milliseconds. */
  far: number
  farMs: number
}

export interface ExplorerSelection {
  asset: Asset
  /** Counted from the loaded model, or what the server measured. */
  triangles: number | null
  /** Its width, height and depth in meters, once loaded. */
  size: [number, number, number] | null
  loaded: boolean
  /** What simplifying it did, while its far copy is what's drawn. */
  far: FarCopy | null
  /** Its far copy is drawn and it's too big to load whole without being asked (`loadFull`). */
  canLoadFull: boolean
  /** The whole model is loading to take its far copy's place. */
  loadingFull: boolean
}

export interface ExplorerOptions {
  /** The highlight's color (the theme's accent). */
  accent?: string
  onStats?: (s: ExplorerStats) => void
  onSelect?: (s: ExplorerSelection | null) => void
  /** Enter (or the card's Open) on the picked model. */
  onOpen?: (a: Asset) => void
  onError?: (e: Error) => void
}

export class ExplorerStage {
  private host: HTMLElement
  private labelHost: HTMLElement
  private opts: ExplorerOptions
  private renderer: THREE.WebGPURenderer | null = null
  private scene = new THREE.Scene()
  private camera = new THREE.PerspectiveCamera(50, 1, 0.05, 400)
  private hemi = new THREE.HemisphereLight(0xdfe8ff, 0x3a3226, 0.35)
  private key = new THREE.DirectionalLight(0xffffff, 1.6)
  private envMap: THREE.Texture | null = null
  private floor: THREE.Mesh | null = null
  private decks: THREE.InstancedMesh | null = null
  private wireGeometry = new THREE.EdgesGeometry(new THREE.BoxGeometry(1.1, 1.1, 1.1))
  private wireMaterial = new THREE.LineBasicNodeMaterial({ color: 0x5b6270 })
  private highlight: THREE.Box3Helper | null = null
  private query: SearchParams
  private cells: Cell[] = []
  /** How many cells wide the rows are, and how wide they are with true size off. */
  private cols = 8
  private baseCols = 8
  /** Which cell takes each square of the floor (by row, then column), how many rows are taken, and the first row
   *  with room left, as `pack` lays the cells out. */
  private grid: (Cell | undefined)[] = []
  private rows = 0
  private firstOpen = 0
  private total = 0
  private nextPage = 0
  private morePages = true
  private fetching = false
  private search = new AbortController()
  private inFlight = 0
  private thumbsInFlight = 0
  private tilesInFlight = 0
  private atlas = new ThumbAtlas(this.scene)
  /** The characters animations play on, by id (`bodyOf`). */
  private bodies = new Map<string, Promise<TextureLinks | null>>()
  /** The cells near enough to matter, nearest (and in view) first: refreshed by each pass of `schedule`. */
  private near: Cell[] = []
  private selected: Cell | null = null
  private trueSize = false
  private animate = true
  private orbit = false
  private disposed = false
  private resizeObs: ResizeObserver | null = null
  private timer = new THREE.Timer()
  private redrawUntil = 0
  private frames = 0
  private fps = 0
  private lastFps = 0
  private lastStats = 0
  private lastSchedule = 0
  private dirty = true
  private labels: HTMLDivElement[] = []
  private frustum = new THREE.Frustum()
  private projScreen = new THREE.Matrix4()

  // The camera: where it stands, which way it looks, and how fast it flies.
  private yaw = 0
  private pitch = -0.42
  private speed = 5
  private keys = new Set<string>()
  private pointers = new Map<
    number,
    { x: number; y: number; sx: number; sy: number; button: number; buttons: number; chorded: boolean; moved: boolean; locked: boolean; mode: 'look' | 'orbit' | 'pan' }
  >()
  private pinch: { dist: number; mid: { x: number; y: number } } | null = null
  private pivot = new THREE.Vector3()
  private lastTap = { time: 0, x: 0, y: 0 }
  private glide: { from: THREE.Vector3; to: THREE.Vector3; fromLook: THREE.Vector3; toLook: THREE.Vector3; t: number } | null = null
  private listeners: [EventTarget, string, EventListener, AddEventListenerOptions?][] = []

  constructor(host: HTMLElement, labelHost: HTMLElement, query: SearchParams, opts: ExplorerOptions = {}) {
    this.host = host
    this.labelHost = labelHost
    this.opts = opts
    // What the search asks for when it names models or animations; otherwise (nothing searched yet, or another kind)
    // both, as the explorer stands either up.
    const kind = query.kind === 'model' || query.kind === 'animation' ? query.kind : 'model,animation'
    this.query = { ...query, kind }
  }

  async start(): Promise<void> {
    const renderer = new THREE.WebGPURenderer({ antialias: true })
    await renderer.init()
    if (this.disposed) {
      renderer.dispose()
      throw new Error('closed')
    }
    this.renderer = renderer
    // Many models at once: a pixel ratio past 1.5 costs far more than it shows.
    renderer.setPixelRatio(Math.min(devicePixelRatio, 1.5))
    renderer.setSize(this.host.clientWidth || 1, this.host.clientHeight || 1)
    renderer.toneMapping = THREE.NeutralToneMapping
    renderer.domElement.style.touchAction = 'none'
    this.host.appendChild(renderer.domElement)

    // The viewers' light: the studio room for reflections, a sky-and-ground fill, a key light riding with the camera.
    this.envMap = studioRoom(renderer)
    this.scene.environment = this.envMap
    this.scene.background = new THREE.Color(COLORS.background)
    this.scene.fog = new THREE.Fog(COLORS.background, THUMB_RADIUS * 0.6, THUMB_RADIUS * 2.2)
    this.scene.add(this.hemi)
    this.camera.add(this.key, this.key.target)
    this.key.position.set(1.2, 1.6, 0.6)
    this.key.target.position.set(0, 0, -2)
    this.scene.add(this.camera)
    this.floor = makeFloor()
    this.scene.add(this.floor)

    this.bindInput(renderer.domElement)
    this.resizeObs = new ResizeObserver(() => this.resize())
    this.resizeObs.observe(this.host)
    this.resize()

    await this.fetchPage()
    if (this.disposed) return
    // Start at the front of the rows, a little above, looking along them.
    const width = (Math.min(this.cols, Math.max(1, this.cells.length)) - 1) * CELL
    this.camera.position.set(width / 2, 4.2, 6.5)
    this.aim()
    this.timer.reset()
    this.redraw(1000)
    renderer.setAnimationLoop((time) => this.tick(time))
  }

  // ---- The search, a page at a time ----

  private async fetchPage() {
    if (this.fetching || !this.morePages) return
    this.fetching = true
    try {
      const res = await api.search({ ...this.query, limit: PAGE, offset: this.nextPage * PAGE, facets: false }, this.search.signal)
      if (this.disposed) return
      if (this.nextPage === 0) {
        this.total = Math.min(res.total, MAX_CELLS)
        // Roughly square, so the far corner is never far: wide enough to see a row at once, not so wide that a row
        // runs off into the fog.
        this.baseCols = Math.min(24, Math.max(3, Math.ceil(Math.sqrt(this.total))))
        this.cols = this.trueSize ? Math.max(this.baseCols, TRUE_SPAN) : this.baseCols
        this.makeDecks(this.total)
      }
      this.nextPage++
      // Only what can be shown in 3D: a search for models may still find a format the server can't convert.
      for (const a of res.items) {
        if (!isModelAsset(a) || this.cells.length >= this.total) continue
        const i = this.cells.length
        this.cells.push({
          index: i, asset: a, x: 0, z: 0, across: 1, deep: 1, state: 'idle', holder: null, natural: null,
          box: new THREE.Box3(),
          bounds: new THREE.Sphere(),
          mixer: null, action: null, stopMaps: null, bytes: 0, triangles: 0,
          detail: 'full', upgrading: false, wantsFull: false, gen: 0, far: null, seen: 0,
          sprite: null, small: false, thumb: a.has_thumb ? 'none' : 'failed', thumbSeen: 0,
          tile: null, tileState: a.has_thumb ? 'none' : 'failed', tileShown: false, sharp: false,
          wire: null, dist: Infinity, priority: Infinity, inView: false,
        })
        this.pack(this.cells[i])
        this.restBox(this.cells[i])
        this.setDeck(this.cells[i])
      }
      this.morePages = res.items.length === PAGE && this.nextPage * PAGE < this.total
      // What was found, and not shown in 3D, no longer counts towards the layout.
      if (!this.morePages) this.total = this.cells.length
      if (this.decks) {
        this.decks.count = this.cells.length
        this.decks.computeBoundingSphere()
      }
      this.dirty = true
      this.redraw()
    } catch (e) {
      if (!this.disposed && (e as Error).name !== 'AbortError') this.opts.onError?.(e as Error)
      this.morePages = false
    } finally {
      this.fetching = false
    }
  }

  /** The slabs every model stands on, one draw for all of them. */
  private makeDecks(count: number) {
    const geometry = new RoundedBoxGeometry(CELL * 0.9, DECK, CELL * 0.9, 2, 0.04)
    geometry.translate(0, DECK / 2 - SINK, 0)
    const material = new THREE.MeshStandardNodeMaterial({ roughness: 0.85, metalness: 0 })
    material.polygonOffset = true
    material.polygonOffsetFactor = 1
    material.polygonOffsetUnits = 1
    const decks = new THREE.InstancedMesh(geometry, material, Math.max(1, count))
    decks.count = 0
    // Set for every slot so the color buffer exists before the first draw.
    const c = new THREE.Color(COLORS.deck)
    for (let i = 0; i < Math.max(1, count); i++) decks.setColorAt(i, c)
    this.decks = decks
    this.scene.add(decks)
  }

  /** Lay a cell out in the first place along the rows with room for it, as many cells across and deep as its model
   *  takes (`footprint`): those after it fill the gaps a wide one leaves. */
  private pack(cell: Cell) {
    const [across, deep] = this.footprint(cell)
    const cols = this.cols
    const free = (row: number, col: number) => {
      for (let r = row; r < row + deep; r++) for (let c = col; c < col + across; c++) if (this.grid[r * cols + c]) return false
      return true
    }
    for (let row = this.firstOpen; ; row++) {
      for (let col = 0; col + across <= cols; col++) {
        if (!free(row, col)) continue
        for (let r = row; r < row + deep; r++) for (let c = col; c < col + across; c++) this.grid[r * cols + c] = cell
        cell.across = across
        cell.deep = deep
        cell.x = (col + (across - 1) / 2) * CELL
        cell.z = -(row + (deep - 1) / 2) * CELL
        this.rows = Math.max(this.rows, row + deep)
        while (this.rowFull(this.firstOpen)) this.firstOpen++
        return
      }
    }
  }

  private rowFull(row: number): boolean {
    for (let c = 0; c < this.cols; c++) if (!this.grid[row * this.cols + c]) return false
    return true
  }

  /** How many cells across and deep a cell's model takes: one each, fitted to its cell, with true size off or when
   *  the server hasn't measured it; with true size on, as many as its measured size needs, turned as it faces. */
  private footprint(cell: Cell): [number, number] {
    const size = this.trueSize ? measured(cell.asset) : null
    if (!size) return [1, 1]
    const s = trueScale(size)
    const across = Math.min(TRUE_SPAN, Math.max(1, Math.ceil((size[0] * s + MARGIN) / CELL)))
    const deep = Math.min(TRUE_SPAN, Math.max(1, Math.ceil((size[2] * s + MARGIN) / CELL)))
    return [across, deep]
  }

  /** Lay every cell out again (true size switched), and move all of each to where it now stands. */
  private relayout() {
    this.cols = this.trueSize ? Math.max(this.baseCols, TRUE_SPAN) : this.baseCols
    this.grid = []
    this.rows = 0
    this.firstOpen = 0
    for (const cell of this.cells) this.pack(cell)
    for (const cell of this.cells) {
      this.setDeck(cell)
      if (cell.holder) this.place(cell)
      else this.restBox(cell)
      this.placeSprite(cell)
      if (cell.tileShown) this.placeTile(cell)
      cell.wire?.position.set(cell.x, DECK + 0.55, cell.z)
    }
    if (this.decks) this.decks.computeBoundingSphere()
  }

  /** The space a cell's model will take, before it's loaded: for picking it, and for leaving it undrawn out of view. */
  private restBox(cell: Cell) {
    const hx = (cell.across * CELL - MARGIN) / 2
    const hz = (cell.deep * CELL - MARGIN) / 2
    const tall = Math.max(this.standInLength(cell), 0.2)
    cell.box.set(new THREE.Vector3(cell.x - hx, 0, cell.z - hz), new THREE.Vector3(cell.x + hx, tall, cell.z + hz))
    cell.box.getBoundingSphere(cell.bounds)
    cell.bounds.radius += 0.2
  }

  private setDeck(cell: Cell) {
    const decks = this.decks
    if (!decks) return
    // The slab is a cell's; a model taking more cells stands on one as big as all of them.
    const k = (n: number) => (n * CELL - 0.2) / (CELL * 0.9)
    const m = new THREE.Matrix4().makeScale(k(cell.across), 1, k(cell.deep)).setPosition(cell.x, 0, cell.z)
    decks.setMatrixAt(cell.index, m)
    decks.instanceMatrix.needsUpdate = true
    this.colorDeck(cell)
  }

  private colorDeck(cell: Cell) {
    const decks = this.decks
    if (!decks) return
    const hex =
      cell === this.selected
        ? new THREE.Color(COLORS.deck).lerp(this.accent(), 0.4)
        : cell.state === 'loading'
          ? COLORS.loading
          : cell.state === 'failed'
            ? COLORS.failed
            : cell.state === 'empty'
              ? COLORS.empty
              : COLORS.deck
    decks.setColorAt(cell.index, new THREE.Color(hex))
    if (decks.instanceColor) decks.instanceColor.needsUpdate = true
    this.redraw()
  }

  private accent(): THREE.Color {
    try {
      return new THREE.Color(this.opts.accent?.trim() || '#6ea8fe')
    } catch {
      return new THREE.Color('#6ea8fe')
    }
  }

  // ---- Streaming ----

  /** Work out what's near and in view, load the most wanted that aren't up, and let go of what the budget can't
   *  keep. Runs a few times a second while the camera moves, and whenever a load finishes. */
  private schedule(now: number) {
    this.lastSchedule = now
    this.dirty = false
    const cam = this.camera.position
    this.camera.updateMatrixWorld()
    this.projScreen.multiplyMatrices(this.camera.projectionMatrix, this.camera.matrixWorldInverse)
    this.frustum.setFromProjectionMatrix(this.projScreen)
    const perMeter = this.perMeter()
    const near: Cell[] = []
    for (const cell of this.cells) {
      cell.dist = cam.distanceTo(cell.bounds.center)
      const pixels = this.screenExtent(cell, perMeter)
      cell.priority = this.trueSize && pixels > 0 ? LOAD_RADIUS * LOAD_PIXELS / pixels : cell.dist
      const distant = cell.dist > THUMB_RADIUS && cell.priority > UNLOAD_RADIUS
      const beyondClip = cell.dist - cell.bounds.radius > this.camera.far
      if ((distant || beyondClip) && cell.state !== 'ready' && cell !== this.selected) {
        cell.inView = false
        if (cell.tileShown || cell.sprite?.visible) this.showStandIn(cell, false)
        if (cell.tile && cell.dist > THUMB_RADIUS + TILE_KEEP) this.dropTile(cell)
        continue
      }
      cell.inView = this.frustum.intersectsSphere(cell.bounds)
      if (cell.inView) {
        cell.seen = now
        cell.thumbSeen = now
      }
      near.push(cell)
    }
    // Highest priority first: nearby, or large on screen in true size; what is in view gets a head start.
    const rank = (c: Cell) => (c.inView ? c.priority : c.priority + BEHIND)
    near.sort((a, b) => rank(a) - rank(b))
    this.near = near

    // Far off, a model goes back to its thumbnail. Only distance lets one go, never which way the camera looks.
    for (const cell of near) if (cell.state === 'ready' && cell.priority > UNLOAD_RADIUS && cell !== this.selected) this.unload(cell)

    // Models: the most wanted first, while loads are free and the budget holds. With far copies tried, big ones come
    // as far copies, and one is loaded whole when it's picked and small enough, or asked for.
    let crowded = Infinity
    for (const cell of near) {
      if (this.inFlight >= MAX_IN_FLIGHT) break
      const load = cell.state === 'idle' && cell.priority <= LOAD_RADIUS && cell.priority < crowded
      const upgrade = cell.state === 'ready' && cell.detail === 'far' && !cell.upgrading && cell === this.selected && (cell.wantsFull || fullWhenPicked(cell))
      if (!load && !upgrade) continue
      const detail: Detail = load && wantsFar(cell) ? 'far' : 'full'
      if (!this.makeRoom(cell, detail)) {
        // The budget's full of models nearer than this: none farther can make room either.
        crowded = Math.min(crowded, cell.priority)
        continue
      }
      void this.loadCell(cell, detail)
    }

    // Thumbnails stand in for what isn't loaded, or is too small on screen to be worth drawing (`cull` picks which
    // shows): the whole thumbnail near, a tile of the atlas farther; a wire box for what has neither.
    for (const cell of near) {
      const wantsStandIn = (cell.state !== 'ready' || cell.small) && (cell.dist <= THUMB_RADIUS || cell.priority <= UNLOAD_RADIUS)
      if (!wantsStandIn) {
        if (cell.wire) this.dropWire(cell)
        this.showStandIn(cell, false)
        continue
      }
      cell.sharp = cell.priority <= SHARP_RADIUS && (this.standInLength(cell) * perMeter) / cell.dist > TILE_PX * TILE_STRETCH
      if (cell.sharp && cell.thumb === 'none' && this.thumbsInFlight < MAX_THUMBS_IN_FLIGHT) this.loadThumb(cell)
      if (cell.tileState === 'none' && this.tilesInFlight < MAX_TILES_IN_FLIGHT) this.loadTile(cell)
      this.showStandIn(cell, true)
      const none = cell.tileState === 'failed' && cell.thumb !== 'ready'
      if (none && !cell.wire && cell.state !== 'empty' && cell.dist <= WIRE_RADIUS) {
        cell.wire = new THREE.LineSegments(this.wireGeometry, this.wireMaterial)
        cell.wire.position.set(cell.x, DECK + 0.55, cell.z)
        this.scene.add(cell.wire)
      }
    }
    this.trimThumbs()
    // Far wire boxes go.
    for (const cell of this.cells) if (cell.wire && (cell.dist > WIRE_RADIUS || cell.state === 'ready')) this.dropWire(cell)

    // More of the search as the camera nears the end of what's laid out.
    const ahead = new THREE.Vector3()
    this.camera.getWorldDirection(ahead)
    const row = Math.max(0, -(cam.z + ahead.z * 12) / CELL)
    // As far ahead as thumbnails show, so the rows never seem to end short of where they'd fade out.
    if (this.morePages && this.rows < row + Math.ceil((THUMB_RADIUS + TILE_KEEP) / CELL)) void this.fetchPage()
  }

  /** Free the budget for a model: evict lower-priority models, with RETAIN_MARGIN so similar priorities never take
   *  turns. True size ranks by estimated screen extent. Which way the camera looks doesn't count: turning round would
   *  otherwise let go of what's behind, only to load it again on turning back. */
  private makeRoom(cell: Cell, detail: Detail): boolean {
    // Loading it whole for its far copy doesn't add a model.
    const more = cell.state === 'ready' ? 0 : 1
    const over = (extra: { bytes: number; tris: number }) => {
      const s = this.usage()
      return s.models + more > BUDGET.models || s.bytes + extra.bytes > BUDGET.bytes || s.triangles + extra.tris > BUDGET.triangles
    }
    // A guess at what it will take, from what the server measured.
    const measured = Number(cell.asset.meta?.triangles) || 20_000
    const tris = detail === 'far' ? Math.min(measured, FAR_TRIANGLES) : measured
    const extra = { bytes: tris * 3 * 32 + (detail === 'far' ? 2 ** 20 : 4 * 2 ** 20), tris }
    if (!over(extra)) return true
    const victims = this.cells
      .filter((c) => c.state === 'ready' && c !== cell && c !== this.selected && c.priority > cell.priority + RETAIN_MARGIN)
      .sort((a, b) => b.priority - a.priority)
    for (const v of victims) {
      this.unload(v)
      if (!over(extra)) return true
    }
    return !over(extra)
  }

  private usage() {
    let models = 0
    let bytes = 0
    let triangles = 0
    for (const c of this.cells) {
      if (c.state !== 'ready' && c.state !== 'loading') continue
      models++
      bytes += c.bytes
      triangles += c.triangles
    }
    return { models, bytes, triangles }
  }

  /** Load one model (or its far copy) and stand it in its cell. A whole model loading for a far copy takes its place
   *  once it's ready, its clip carrying on where the far copy's was. */
  private async loadCell(cell: Cell, detail: Detail) {
    const upgrade = cell.state === 'ready'
    const gen = cell.gen
    // Still wanted: not let go of (the budget) while it loaded, nor the explorer closed.
    const wanted = () => !this.disposed && cell.gen === gen && cell.state === (upgrade ? 'ready' : 'loading')
    if (upgrade) cell.upgrading = true
    else cell.state = 'loading'
    this.inFlight++
    this.colorDeck(cell)
    let made: Built | 'empty' | null = null
    try {
      made = await this.build(cell, detail)
      if (made === 'empty') {
        // A clip with no mesh of its own: its thumbnail stays.
        if (wanted() && !upgrade) cell.state = 'empty'
        return
      }
      if (!made || !wanted()) return
      // Build its shaders before it shows, so it doesn't stall the frame it first appears in.
      try {
        await this.renderer?.compileAsync(made.holder, this.camera, this.scene)
      } catch {
        // Built on first draw instead.
      }
      if (!wanted()) return
      const clipTime = cell.action?.time ?? 0
      if (upgrade) this.release(cell, false)
      // The server sends a small model whole when its far copy is asked for.
      Object.assign(cell, made, { detail: made.far ? 'far' : 'full' })
      if (upgrade && cell.action) cell.action.time = clipTime
      made = null
      this.place(cell)
      this.scene.add(cell.holder!)
      cell.state = 'ready'
      cell.small = false
      this.showStandIn(cell, false)
      this.dirty = true
      if (cell === this.selected) this.select(cell)
    } catch (e) {
      if (!upgrade && wanted()) cell.state = 'failed'
      // The far copy stays rather than the whole model being asked for again and again.
      else if (upgrade && wanted()) cell.detail = 'full'
      console.warn(`explorer: ${cell.asset.name}:`, e)
    } finally {
      // Built but not wanted any more.
      if (made && made !== 'empty') {
        made.stopMaps?.()
        made.mixer?.stopAllAction()
        disposeObject(made.holder)
      }
      if (upgrade) {
        cell.upgrading = false
        if (cell === this.selected && !this.disposed) this.select(cell)
      }
      this.inFlight--
      if (!this.disposed) {
        this.colorDeck(cell)
        this.dirty = true
        this.redraw()
      }
    }
  }

  /** A model loaded the way its viewer does: the server's GLB (or its far copy), its textures found by name, its
   *  materials made standard, the textures it doesn't name put on, turned as its pack's models face. `'empty'` for a
   *  file with nothing to draw, null if the explorer closed meanwhile. */
  private async build(cell: Cell, detail: Detail): Promise<Built | 'empty' | null> {
    const own = await textureLinks(cell.asset)
    if (this.disposed) return null
    // An animation plays on the character its viewer and its thumbnail play it on, so the model that takes the
    // thumbnail's place is the one the thumbnail shows.
    const body = cell.asset.kind === 'animation' ? await this.bodyOf(own.full) : null
    if (this.disposed) return null
    const { named, guesses, full } = body ?? own
    const redraw = () => this.redraw()
    const manager = textureManager(full, named, guesses, false, { end: redraw })
    const url = detail === 'far' ? farUrl(full) : sourceFor(full).url
    const loaded = await loadModel(url, 'server-glb', manager)
    const { object, far } = loaded
    if (this.disposed) {
      disposeObject(object)
      return null
    }
    const made = standardize(object, full)
    if (!made.meshes.length) {
      disposeObject(object)
      return 'empty'
    }
    let animations = loaded.animations
    if (body) {
      animations = await clipsOf(own.full, object)
      if (this.disposed) {
        disposeObject(object)
        return null
      }
    }
    // A skinned mesh's bounds are its rest pose's, so three.js would stop drawing it near the edge of the view while
    // its clip still reaches in. The whole model is left undrawn out of view instead (`cull`).
    object.traverse((o) => {
      if ((o as THREE.SkinnedMesh).isSkinnedMesh) o.frustumCulled = false
    })
    if (!animations.length) mergeStill(object, made.meshes)
    const dressed = dressModel(full, guesses, made.materials, made.textured, {
      fullTextures: false,
      manager,
      onMaps: redraw,
      track: () => redraw,
    })
    // At the size it's used at, which its import options say (Kiwicat's `scale`), as its measured size is listed:
    // along the file's own axes, before it's turned as its pack's models face, as the viewer and the server scale it.
    const used = importScale(cell.asset)
    if (used) object.scale.multiply(new THREE.Vector3(...used))
    sizeCheckers(object)
    const facing = packFacings.get(full.pack_id) ?? full.facing ?? { turn: 0, tilt: 0 }
    const turner = new THREE.Group()
    turner.add(object)
    turner.rotation.set((facing.tilt * Math.PI) / 180, (facing.turn * Math.PI) / 180, 0, 'YXZ')
    const holder = new THREE.Group()
    holder.add(turner)
    holder.updateMatrixWorld(true)
    const natural = new THREE.Box3().setFromObject(holder, true)
    if (natural.isEmpty() || !Number.isFinite(natural.min.x)) natural.set(new THREE.Vector3(-0.5, 0, -0.5), new THREE.Vector3(0.5, 1, 0.5))
    let mixer: THREE.AnimationMixer | null = null
    let action: THREE.AnimationAction | null = null
    if (animations.length) {
      // An idle clip first, as the viewer plays: a looping "Death" is a poor first look.
      const clip = [...animations].sort((a, b) => Number(/idle/i.test(b.name)) - Number(/idle/i.test(a.name)))[0]
      mixer = new THREE.AnimationMixer(object)
      action = mixer.clipAction(clip)
      action.play()
      action.paused = !this.animate
    }
    return {
      holder,
      natural,
      mixer,
      action,
      stopMaps: dressed.stop,
      triangles: Math.round(made.triangles),
      bytes: estimateBytes(holder),
      // The server sends small models whole when a far copy is asked for.
      far: detail === 'far' && far && far.triangles_out < far.triangles_in ? far : null,
    }
  }

  /** Scale a loaded model to the cell's footprint (or as big as it is, in meters, with true size on, kept to the cells
   *  it takes) and stand it on its slab, centered. */
  private place(cell: Cell) {
    const { holder, natural } = cell
    if (!holder || !natural) return
    // `natural` is at the size its import options say already (see `build`).
    const size = natural.getSize(new THREE.Vector3())
    const center = natural.getCenter(new THREE.Vector3())
    const biggest = Math.max(size.x, size.y, size.z, 1e-6)
    const s =
      this.trueSize && measured(cell.asset)
        ? Math.min(
            1,
            TRUE_MAX / biggest,
            (cell.across * CELL - MARGIN) / Math.max(size.x, 1e-6),
            (cell.deep * CELL - MARGIN) / Math.max(size.z, 1e-6),
          )
        : FIT / biggest
    holder.scale.setScalar(s)
    holder.position.set(cell.x - center.x * s, DECK - natural.min.y * s, cell.z - center.z * s)
    holder.updateMatrixWorld(true)
    cell.box.copy(natural).applyMatrix4(holder.matrixWorld)
    cell.box.getBoundingSphere(cell.bounds)
    // A clip moves a figure about, often a little past where it stands in its first frame.
    cell.bounds.radius = cell.bounds.radius * (cell.mixer ? 1.6 : 1.1) + 0.1
  }

  /** The character an animation plays on, with its textures found, as the viewer has it: its skeleton's character
   *  (`plays_on`), or else the file of takes it's one of. Null for one that has neither. */
  private bodyOf(anim: Asset): Promise<TextureLinks | null> {
    const takeOf = typeof anim.meta?.take_of === 'string' ? anim.meta.take_of : ''
    const id = anim.plays_on?.id ?? takeOf
    if (!id || id === anim.id) return Promise.resolve(null)
    // Many animations play on one character: it's asked for once.
    let found = this.bodies.get(id)
    if (!found) {
      found = api
        .asset(id)
        .then((b) => (b.kind === 'model' ? textureLinks(b) : null))
        .catch(() => null)
      this.bodies.set(id, found)
    }
    return found
  }

  private unload(cell: Cell) {
    if (cell.state !== 'ready') return
    this.release(cell)
    cell.state = 'idle'
    this.restBox(cell)
    cell.small = false
    this.showStandIn(cell, cell.dist <= THUMB_RADIUS || cell.priority <= UNLOAD_RADIUS)
    this.colorDeck(cell)
  }

  /** Let go of a cell's model. Unless it's only being replaced (`gone` false), a load still running for it is no
   *  longer wanted. */
  private release(cell: Cell, gone = true) {
    if (gone) cell.gen++
    cell.stopMaps?.()
    cell.mixer?.stopAllAction()
    if (cell.holder) {
      cell.mixer?.uncacheRoot(cell.holder.children[0]?.children[0] ?? cell.holder)
      cell.holder.removeFromParent()
      disposeObject(cell.holder)
    }
    Object.assign(cell, { holder: null, natural: null, mixer: null, action: null, stopMaps: null, bytes: 0, triangles: 0, detail: 'full', far: null })
    if (gone) cell.wantsFull = false
  }

  /** A thumbnail standing in for the model: cut to the picture in it (thumbnails leave a margin round the model) and
   *  as big as the model will be, its longer side FIT, standing on the slab, so the model doesn't grow when it comes. */
  private loadThumb(cell: Cell) {
    cell.thumb = 'loading'
    this.thumbsInFlight++
    const done = (ok: boolean) => {
      this.thumbsInFlight--
      if (!ok) cell.thumb = 'failed'
      this.dirty = true
    }
    fetch(thumbUrl(cell.asset))
      .then((res) => {
        if (!res.ok) throw new Error(`${res.status}`)
        return res.blob()
      })
      .then((blob) => createImageBitmap(blob))
      .then((img) => {
        if (this.disposed) {
          img.close()
          return done(true)
        }
        const canvas = cropped(img)
        img.close()
        const tex = new THREE.CanvasTexture(canvas)
        tex.colorSpace = THREE.SRGBColorSpace
        const material = new THREE.SpriteNodeMaterial({ map: tex, transparent: true, alphaTest: 0.02, depthWrite: true })
        const sprite = new THREE.Sprite(material)
        sprite.visible = false
        cell.sprite = sprite
        this.placeSprite(cell)
        cell.thumb = 'ready'
        this.scene.add(sprite)
        this.showStandIn(cell, (cell.state !== 'ready' || cell.small) && (cell.dist <= THUMB_RADIUS || cell.priority <= UNLOAD_RADIUS))
        done(true)
        this.redraw()
      })
      .catch(() => done(false))
  }

  /** Keep at most `MAX_THUMBS` thumbnails: the farthest go, and come back from the browser's cache. */
  private trimThumbs() {
    const held = this.cells.filter((c) => c.sprite)
    if (held.length <= MAX_THUMBS) return
    held.sort((a, b) => b.priority - a.priority)
    for (const cell of held.slice(0, held.length - MAX_THUMBS)) {
      const sprite = cell.sprite!
      sprite.removeFromParent()
      ;(sprite.material as THREE.SpriteNodeMaterial).map?.dispose()
      sprite.material.dispose()
      cell.sprite = null
      cell.thumb = 'none'
      // Its tile stands in, if it has one.
      if (cell.tileState === 'ready') this.showStandIn(cell, (cell.state !== 'ready' || cell.small) && (cell.dist <= THUMB_RADIUS || cell.priority <= UNLOAD_RADIUS))
    }
  }

  /** A small copy of a cell's thumbnail into the atlas, from its whole thumbnail when that's already here, else
   *  fetched again (the browser has it cached, mostly) and decoded small. */
  private loadTile(cell: Cell) {
    const tile = this.atlas.reserve()
    // Full: what's past the edge gives its tile back as the camera moves on.
    if (!tile) return
    cell.tileState = 'loading'
    this.tilesInFlight++
    const whole = cell.sprite ? ((cell.sprite.material as THREE.SpriteNodeMaterial).map?.image as HTMLCanvasElement | undefined) : undefined
    const picture: Promise<HTMLCanvasElement> = whole
      ? Promise.resolve(whole)
      : fetch(thumbUrl(cell.asset))
          .then((res) => {
            if (!res.ok) throw new Error(`${res.status}`)
            return res.blob()
          })
          .then((blob) => createImageBitmap(blob, { resizeWidth: TILE_PX * 2, resizeQuality: 'medium' }))
          .then((img) => {
            const c = cropped(img)
            img.close()
            return c
          })
    picture
      .then((pic) => {
        if (this.disposed) return
        if (cell.dist > THUMB_RADIUS + TILE_KEEP && cell.priority > UNLOAD_RADIUS) {
          this.atlas.free(tile)
          cell.tileState = 'none'
          return
        }
        this.atlas.draw(tile, pic)
        cell.tile = tile
        cell.tileState = 'ready'
        this.showStandIn(cell, (cell.state !== 'ready' || cell.small) && (cell.dist <= THUMB_RADIUS || cell.priority <= UNLOAD_RADIUS))
        // The streaming pass starts the next ones at once, rather than at its idle pace.
        this.dirty = true
        this.redraw()
      })
      .catch(() => {
        if (this.disposed) return
        this.atlas.free(tile)
        cell.tileState = 'failed'
        this.dirty = true
      })
      .finally(() => this.tilesInFlight--)
  }

  private dropTile(cell: Cell) {
    if (!cell.tile) return
    this.atlas.free(cell.tile)
    cell.tile = null
    cell.tileShown = false
    cell.tileState = 'none'
  }

  /** Show what stands in for a cell's model, or hide it: its whole thumbnail when it's near (`sharp`) or has no tile
   *  yet, else its tile. */
  private showStandIn(cell: Cell, on: boolean) {
    const sprite = on && !!cell.sprite && (cell.sharp || cell.tileState !== 'ready')
    if (cell.sprite && cell.sprite.visible !== sprite) {
      cell.sprite.visible = sprite
      this.redraw()
    }
    const tile = on && !sprite && !!cell.tile
    if (tile === cell.tileShown) return
    cell.tileShown = tile
    if (tile) this.placeTile(cell)
    else if (cell.tile) this.atlas.hide(cell.tile)
    this.redraw()
  }

  /** Stand a cell's whole thumbnail on its slab, as big as its model will stand. */
  private placeSprite(cell: Cell) {
    const sprite = cell.sprite
    const pic = (sprite?.material as THREE.SpriteNodeMaterial | undefined)?.map?.image as { width: number; height: number } | undefined
    if (!sprite || !pic) return
    const k = this.standInLength(cell) / Math.max(pic.width, pic.height, 1)
    sprite.scale.set(pic.width * k, pic.height * k, 1)
    sprite.position.set(cell.x, DECK + (pic.height * k) / 2, cell.z)
  }

  /** Stand a cell's tile where its whole thumbnail would stand, as big. */
  private placeTile(cell: Cell) {
    if (!cell.tile) return
    const len = this.standInLength(cell)
    const a = cell.tile.aspect
    const [w, h] = a >= 1 ? [len, len / a] : [len * a, len]
    this.atlas.show(cell.tile, cell.x, DECK + h / 2, cell.z, w, h)
  }

  /** The longer side of a cell's stand-in, in meters: as big as its model will stand. */
  private standInLength(cell: Cell): number {
    const size = this.trueSize ? measured(cell.asset) : null
    if (!size) return FIT
    // Apply the same horizontal footprint limits as `place`; a tall narrow model must not be shrunk to its slab.
    const s = Math.min(trueScale(size), (cell.across * CELL - MARGIN) / Math.max(size[0], 1e-6),
      (cell.deep * CELL - MARGIN) / Math.max(size[2], 1e-6))
    return Math.max(...size) * s
  }

  /** Approximate projected extent, independent of view direction so turning around doesn't evict models.
   *  Use all three dimensions: a wide, flat object can occupy much of the screen without being tall. */
  private screenExtent(cell: Cell, perMeter: number): number {
    const length = cell.holder
      ? Math.max(cell.box.max.x - cell.box.min.x, cell.box.max.y - cell.box.min.y, cell.box.max.z - cell.box.min.z)
      : this.standInLength(cell)
    return length * perMeter / Math.max(0.01, this.camera.position.distanceTo(cell.bounds.center))
  }

  /** Pixels tall per meter tall, a meter from the camera. */
  private perMeter(): number {
    return (this.renderer?.domElement.clientHeight ?? 0) / (2 * Math.tan((this.camera.fov * Math.PI) / 360))
  }

  private dropWire(cell: Cell) {
    cell.wire?.removeFromParent()
    cell.wire = null
  }

  // ---- Switches ----

  /** Every model at its own size, in meters, rather than fitted to its cell (up to TRUE_MAX), the rows laid out again
   *  so each takes as many cells as it needs. */
  setTrueSize(on: boolean) {
    if (on === this.trueSize) return
    this.trueSize = on
    this.relayout()
    if (this.selected) this.select(this.selected)
    this.dirty = true
    this.redraw()
  }

  setAnimate(on: boolean) {
    this.animate = on
    for (const cell of this.cells) if (cell.action) cell.action.paused = !on
    this.redraw()
  }

  /** Left-drag orbits what's picked (or the floor ahead) rather than looking around. */
  setOrbit(on: boolean) {
    this.orbit = on
  }

  // ---- Picking ----

  private pick(clientX: number, clientY: number): Cell | null {
    const rect = this.host.getBoundingClientRect()
    const ndc = new THREE.Vector2(((clientX - rect.left) / rect.width) * 2 - 1, -((clientY - rect.top) / rect.height) * 2 + 1)
    const ray = new THREE.Raycaster()
    ray.setFromCamera(ndc, this.camera)
    // The nearest cell whose model (or its stand-in's space) the ray passes through.
    let best: Cell | null = null
    let bestDist = Infinity
    const hit = new THREE.Vector3()
    for (const cell of this.cells) {
      if (!ray.ray.intersectBox(cell.box, hit)) continue
      const d = hit.distanceTo(ray.ray.origin)
      if (d < bestDist) [best, bestDist] = [cell, d]
    }
    if (best) return best
    // Or the cell under the floor point it reaches.
    const ground = new THREE.Plane(new THREE.Vector3(0, 1, 0), 0)
    if (!ray.ray.intersectPlane(ground, hit)) return null
    const col = Math.round(hit.x / CELL)
    const row = Math.round(-hit.z / CELL)
    if (col < 0 || col >= this.cols || row < 0) return null
    return this.grid[row * this.cols + col] ?? null
  }

  select(cell: Cell | null) {
    const prev = this.selected
    this.selected = cell
    if (prev && prev !== cell) this.colorDeck(prev)
    this.highlight?.removeFromParent()
    this.highlight?.dispose()
    this.highlight = null
    if (cell) {
      this.colorDeck(cell)
      const box = cell.box.clone().expandByScalar(0.04)
      this.highlight = new THREE.Box3Helper(box, this.accent())
      this.scene.add(this.highlight)
      const meta = Number(cell.asset.meta?.triangles)
      this.opts.onSelect?.({
        asset: cell.asset,
        triangles: cell.state === 'ready' ? cell.triangles : Number.isFinite(meta) && meta > 0 ? meta : null,
        size: cell.natural ? (cell.natural.getSize(new THREE.Vector3()).toArray() as [number, number, number]) : null,
        loaded: cell.state === 'ready',
        far: cell.far,
        canLoadFull: cell.state === 'ready' && cell.detail === 'far' && !cell.wantsFull && !fullWhenPicked(cell),
        loadingFull: cell.upgrading || (cell.detail === 'far' && (cell.wantsFull || fullWhenPicked(cell))),
      })
      // Picked: a far copy small enough is loaded whole.
      if (cell.detail === 'far') this.dirty = true
    } else {
      this.opts.onSelect?.(null)
    }
    this.redraw()
  }

  /** Load the picked model whole in place of its far copy, however big it is. */
  loadFull() {
    const cell = this.selected
    if (!cell || cell.detail !== 'far') return
    cell.wantsFull = true
    this.select(cell)
  }

  /** Glide to look at the picked model from a little above. */
  frameSelected() {
    const cell = this.selected
    if (!cell) return
    const sphere = cell.box.getBoundingSphere(new THREE.Sphere())
    const radius = Math.max(sphere.radius, 0.3)
    const vfov = (this.camera.fov * Math.PI) / 180
    const hfov = 2 * Math.atan(Math.tan(vfov / 2) * this.camera.aspect)
    const dist = (radius / Math.sin(Math.min(vfov, hfov) / 2)) * 1.25
    const dir = this.camera.position.clone().sub(sphere.center).normalize()
    if (dir.y < 0.3) dir.setY(0.35).normalize()
    const look = this.camera.position.clone().add(this.forward().multiplyScalar(sphere.center.distanceTo(this.camera.position)))
    this.glide = { from: this.camera.position.clone(), to: sphere.center.clone().addScaledVector(dir, dist), fromLook: look, toLook: sphere.center.clone(), t: 0 }
    this.redraw()
  }

  openSelected() {
    if (this.selected) this.opts.onOpen?.(this.selected.asset)
  }

  // ---- The camera ----

  private aim() {
    this.pitch = THREE.MathUtils.clamp(this.pitch, -Math.PI / 2 + 0.01, Math.PI / 2 - 0.01)
    this.camera.rotation.set(this.pitch, this.yaw, 0, 'YXZ')
  }

  private lookAt(target: THREE.Vector3) {
    const d = target.clone().sub(this.camera.position)
    if (d.lengthSq() < 1e-9) return
    d.normalize()
    this.yaw = Math.atan2(-d.x, -d.z)
    this.pitch = Math.asin(THREE.MathUtils.clamp(d.y, -1, 1))
    this.aim()
  }

  private forward() {
    return new THREE.Vector3(0, 0, -1).applyEuler(new THREE.Euler(this.pitch, this.yaw, 0, 'YXZ'))
  }

  private keepAbove() {
    if (this.camera.position.y < 0.15) this.camera.position.y = 0.15
  }

  /** WASD and the arrows fly where the camera looks, Q and E straight down and up; Shift goes faster. */
  private fly(dt: number): boolean {
    const k = this.keys
    let f = 0
    let r = 0
    let u = 0
    if (k.has('KeyW') || k.has('ArrowUp')) f++
    if (k.has('KeyS') || k.has('ArrowDown')) f--
    if (k.has('KeyD') || k.has('ArrowRight')) r++
    if (k.has('KeyA') || k.has('ArrowLeft')) r--
    if (k.has('KeyE') || k.has('PageUp')) u++
    if (k.has('KeyQ') || k.has('PageDown')) u--
    if (!f && !r && !u) return false
    const fast = k.has('ShiftLeft') || k.has('ShiftRight') ? 3 : 1
    const step = this.speed * fast * dt
    const fwd = this.forward()
    const right = new THREE.Vector3(1, 0, 0).applyAxisAngle(new THREE.Vector3(0, 1, 0), this.yaw)
    this.camera.position.addScaledVector(fwd, f * step).addScaledVector(right, r * step)
    this.camera.position.y += u * step
    this.keepAbove()
    this.glide = null
    return true
  }

  keyDown(code: string): boolean {
    if (/^(Key[WASDQE]|Arrow(Up|Down|Left|Right)|Page(Up|Down)|Shift(Left|Right))$/.test(code)) {
      this.keys.add(code)
      this.redraw()
      return true
    }
    return false
  }

  keyUp(code: string) {
    this.keys.delete(code)
  }

  /** Let go of every key (the window lost focus). */
  releaseKeys() {
    this.keys.clear()
  }

  /** Change the flying speed by a number of steps. */
  nudgeSpeed(steps: number) {
    this.speed = THREE.MathUtils.clamp(this.speed * Math.pow(1.25, steps), 0.5, 80)
    this.emitStats(performance.now(), true)
  }

  /** Where Alt-drag and orbit mode turn about: the picked model when near, else the floor straight ahead. */
  private choosePivot() {
    if (this.selected && this.selected.box.getCenter(new THREE.Vector3()).distanceTo(this.camera.position) < 40) {
      this.selected.box.getCenter(this.pivot)
      return
    }
    const ray = new THREE.Ray(this.camera.position.clone(), this.forward())
    const hit = ray.intersectPlane(new THREE.Plane(new THREE.Vector3(0, 1, 0), 0), new THREE.Vector3())
    this.pivot.copy(hit && hit.distanceTo(this.camera.position) < 60 ? hit : this.camera.position.clone().addScaledVector(this.forward(), 8))
  }

  private orbitBy(dx: number, dy: number) {
    const offset = this.camera.position.clone().sub(this.pivot)
    const s = new THREE.Spherical().setFromVector3(offset)
    s.theta -= dx * 0.005
    s.phi = THREE.MathUtils.clamp(s.phi - dy * 0.005, 0.05, Math.PI / 2 - 0.02)
    this.camera.position.copy(this.pivot).add(new THREE.Vector3().setFromSpherical(s))
    this.keepAbove()
    this.lookAt(this.pivot)
  }

  private panBy(dx: number, dy: number) {
    const k = 0.0025 * Math.max(2, this.speed)
    const right = new THREE.Vector3(1, 0, 0).applyQuaternion(this.camera.quaternion)
    const up = new THREE.Vector3(0, 1, 0).applyQuaternion(this.camera.quaternion)
    this.camera.position.addScaledVector(right, -dx * k).addScaledVector(up, dy * k)
    this.keepAbove()
  }

  private dolly(amount: number) {
    if (this.orbit) {
      const offset = this.camera.position.clone().sub(this.pivot)
      offset.multiplyScalar(Math.pow(1.0015, amount))
      if (offset.length() > 0.3) this.camera.position.copy(this.pivot).add(offset)
    } else {
      this.camera.position.addScaledVector(this.forward(), -amount * 0.004 * Math.max(2, this.speed))
    }
    this.keepAbove()
  }

  private on<K extends keyof HTMLElementEventMap>(el: EventTarget, type: K, fn: (e: HTMLElementEventMap[K]) => void, opts?: AddEventListenerOptions) {
    el.addEventListener(type, fn as EventListener, opts)
    this.listeners.push([el, type, fn as EventListener, opts])
  }

  private dragMode(buttons: number, alt: boolean, touch: boolean): 'pan' | 'orbit' | 'look' {
    if (!touch && ((buttons & 4) !== 0 || (buttons & 3) === 3)) return 'pan'
    return alt || (this.orbit && (buttons & 1) !== 0 && !touch) ? 'orbit' : 'look'
  }

  private bindInput(canvas: HTMLCanvasElement) {
    this.on(canvas, 'contextmenu', (e) => e.preventDefault())
    this.on(canvas, 'pointerdown', (e) => {
      canvas.setPointerCapture(e.pointerId)
      this.glide = null
      const touch = e.pointerType === 'touch'
      const mode = this.dragMode(e.buttons, e.altKey, touch)
      if (mode === 'orbit') this.choosePivot()
      this.pointers.set(e.pointerId, { x: e.clientX, y: e.clientY, sx: e.clientX, sy: e.clientY, button: e.button, buttons: e.buttons, chorded: (e.buttons & 3) === 3, moved: false, locked: false, mode })
      if (this.pointers.size === 2) {
        const [a, b] = [...this.pointers.values()]
        this.pinch = { dist: Math.hypot(a.x - b.x, a.y - b.y), mid: { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 } }
      }
      if (e.button === 1) e.preventDefault()
    })
    this.on(canvas, 'pointermove', (e) => {
      const p = this.pointers.get(e.pointerId)
      if (!p) return
      // Additional mouse buttons produce pointermove, not another pointerdown. Switch immediately, in either order.
      p.buttons = e.buttons
      if (e.pointerType === 'mouse') {
        p.chorded ||= (e.buttons & 3) === 3
        const mode = this.dragMode(e.buttons, e.altKey, false)
        if (mode !== p.mode && mode === 'orbit') this.choosePivot()
        p.mode = mode
      }
      // Dragging with the mouse takes it over, as a game's mouse look does: the pointer hides and stays put, and its
      // raw movement turns the camera, so it never runs into the edge of the screen. Positions mean nothing while
      // it's held, and the first event either side of taking it can jump, so that one only catches up.
      const locked = document.pointerLockElement === canvas
      if (locked !== p.locked) {
        p.locked = locked
        p.x = e.clientX
        p.y = e.clientY
        return
      }
      const dx = locked ? e.movementX : e.clientX - p.x
      const dy = locked ? e.movementY : e.clientY - p.y
      p.x = locked ? p.x : e.clientX
      p.y = locked ? p.y : e.clientY
      if (!p.moved && Math.hypot(p.x - p.sx, p.y - p.sy) > 4) {
        p.moved = true
        if (e.pointerType === 'mouse') this.holdMouse(canvas)
      }
      if (!p.moved) return
      if (this.pointers.size >= 2 && this.pinch) {
        // Two fingers: pinch to move closer, drag both to pan.
        const [a, b] = [...this.pointers.values()]
        const dist = Math.hypot(a.x - b.x, a.y - b.y)
        const mid = { x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 }
        this.dolly(-(dist - this.pinch.dist) * 3)
        this.panBy(mid.x - this.pinch.mid.x, mid.y - this.pinch.mid.y)
        this.pinch = { dist, mid }
      } else if (p.mode === 'pan') {
        this.panBy(dx, dy)
      } else if (p.mode === 'orbit') {
        this.orbitBy(dx, dy)
      } else {
        this.yaw -= dx * 0.0035
        this.pitch -= dy * 0.0035
        this.aim()
      }
      this.redraw(150)
    })
    const up = (e: PointerEvent) => {
      const p = this.pointers.get(e.pointerId)
      this.pointers.delete(e.pointerId)
      if (this.pointers.size < 2) this.pinch = null
      if (!this.pointers.size) this.letGoOfMouse()
      if (!p || p.moved || p.chorded || e.type === 'pointercancel') return
      if (p.button !== 0) return
      const cell = this.pick(e.clientX, e.clientY)
      if (e.pointerType === 'touch') {
        // A second tap on the same spot soon after frames it.
        const now = performance.now()
        const double = now - this.lastTap.time < 320 && Math.hypot(e.clientX - this.lastTap.x, e.clientY - this.lastTap.y) < 24
        this.lastTap = { time: double ? 0 : now, x: e.clientX, y: e.clientY }
        this.select(cell)
        if (double && cell) this.frameSelected()
        return
      }
      this.select(cell)
    }
    this.on(canvas, 'pointerup', up)
    this.on(canvas, 'pointercancel', up)
    this.on(canvas, 'dblclick', (e) => {
      const cell = this.pick(e.clientX, e.clientY)
      if (!cell) return
      this.select(cell)
      this.frameSelected()
    })
    this.on(
      canvas,
      'wheel',
      (e) => {
        e.preventDefault()
        const delta = e.deltaMode === 1 ? e.deltaY * 16 : e.deltaY
        // With the right button held, the wheel sets the flying speed; otherwise it moves along the view.
        const looking = [...this.pointers.values()].some((p) => (p.buttons & 2) !== 0)
        if (looking) this.nudgeSpeed(-Math.sign(delta))
        else {
          if (this.orbit) this.choosePivot()
          this.dolly(delta)
          this.glide = null
        }
        this.redraw(150)
      },
      { passive: false },
    )
  }

  /** Take the mouse over for a drag (see pointermove): raw movement where the browser has it, as a game asks for, so
   *  the system's pointer speed and acceleration don't bend the look, or the movement as the pointer would move. */
  private holdMouse(canvas: HTMLCanvasElement) {
    if (document.pointerLockElement === canvas || !canvas.requestPointerLock) return
    const plain = () => {
      // Let go already, or not allowed: the drag carries on with the pointer.
      if (!this.pointers.size || this.disposed) return
      try {
        void Promise.resolve(canvas.requestPointerLock()).catch(() => {})
      } catch {
        // Older browsers throw rather than reject.
      }
    }
    try {
      const asked = canvas.requestPointerLock({ unadjustedMovement: true }) as Promise<void> | undefined
      if (asked) asked.catch(plain)
    } catch {
      plain()
    }
  }

  private letGoOfMouse() {
    if (document.pointerLockElement === this.renderer?.domElement) document.exitPointerLock()
  }

  // ---- Drawing ----

  private redraw(ms = 400) {
    this.redrawUntil = Math.max(this.redrawUntil, performance.now() + ms)
  }

  private tick(time: number) {
    this.timer.update(time)
    const dt = Math.min(this.timer.getDelta(), 0.1)
    const now = performance.now()
    let moved = this.fly(dt)
    if (this.glide) {
      const g = this.glide
      g.t = Math.min(1, g.t + dt / 0.35)
      const k = 1 - Math.pow(1 - g.t, 3)
      this.camera.position.lerpVectors(g.from, g.to, k)
      this.lookAt(new THREE.Vector3().lerpVectors(g.fromLook, g.toLook, k))
      if (g.t >= 1) this.glide = null
      moved = true
    }
    if (moved) this.redraw(150)
    if ((moved || this.dirty) && now - this.lastSchedule > 100) this.schedule(now)
    else if (now - this.lastSchedule > 600) this.schedule(now)

    if (moved || this.dirty || now < this.redrawUntil) this.cull()
    // Only what's near and drawn plays: a clip far off or out of view isn't worth a frame.
    let animating = false
    if (this.animate) {
      for (const cell of this.near) {
        if (!cell.action || !cell.holder?.visible || cell.priority > LOAD_RADIUS) continue
        cell.mixer!.update(dt)
        animating = true
      }
    }

    if (this.atlas.flush(now)) this.redraw(UPLOAD_WAIT)
    if (animating || now < this.redrawUntil) {
      // The floor follows the camera a cell at a time, so its edge is never reached.
      if (this.floor) this.floor.position.set(Math.round(this.camera.position.x / CELL) * CELL, 0, Math.round(this.camera.position.z / CELL) * CELL)
      this.renderer?.render(this.scene, this.camera)
      this.placeLabels()
      this.frames++
    }
    if (now - this.lastFps >= 1000) {
      this.fps = Math.round((this.frames * 1000) / (now - this.lastFps))
      this.frames = 0
      this.lastFps = now
    }
    this.emitStats(now)
  }

  /** Leave every loaded model out of view undrawn, but loaded: turning back shows it again at once. One small on
   *  screen shows its thumbnail instead, once it has one (the one picked never does). Each frame the camera moves,
   *  as the streaming pass runs only a few times a second. */
  private cull() {
    this.camera.updateMatrixWorld()
    this.projScreen.multiplyMatrices(this.camera.projectionMatrix, this.camera.matrixWorldInverse)
    this.frustum.setFromProjectionMatrix(this.projScreen)
    const perMeter = this.perMeter()
    const cam = this.camera.position
    for (const cell of this.near) {
      if (!cell.holder) continue
      const away = Math.max(0.01, cam.distanceTo(cell.bounds.center))
      const tall = this.trueSize ? this.screenExtent(cell, perMeter) : ((cell.box.max.y - cell.box.min.y) * perMeter) / away
      const small = cell !== this.selected && perMeter > 0 && tall < (cell.small ? SPRITE_TO_MODEL : MODEL_TO_SPRITE)
      if (small !== cell.small) {
        cell.small = small
        // The streaming pass fetches its thumbnail if it has none yet.
        this.dirty = true
      }
      const standIn = small && (!!cell.sprite || !!cell.tile)
      cell.holder.visible = !standIn && this.frustum.intersectsSphere(cell.bounds)
      this.showStandIn(cell, standIn)
    }
  }

  private emitStats(now: number, force = false) {
    if (!force && now - this.lastStats < 250) return
    this.lastStats = now
    const u = this.usage()
    const far = this.cells.filter((c) => c.state === 'ready' && c.far)
    this.opts.onStats?.({
      loaded: this.cells.filter((c) => c.state === 'ready').length,
      inFlight: this.inFlight,
      known: this.cells.length,
      total: Math.max(this.total, this.cells.length),
      bytes: u.bytes,
      triangles: u.triangles,
      fps: this.fps,
      speed: this.speed,
      far: far.length,
      farMs: far.length ? Math.round(far.reduce((n, c) => n + c.far!.ms, 0) / far.length) : 0,
    })
  }

  /** Names over the nearest models in view, in the page rather than the scene so they stay crisp. */
  private placeLabels() {
    const w = this.host.clientWidth
    const h = this.host.clientHeight
    this.camera.updateMatrixWorld()
    this.projScreen.multiplyMatrices(this.camera.projectionMatrix, this.camera.matrixWorldInverse)
    this.frustum.setFromProjectionMatrix(this.projScreen)
    const p = new THREE.Vector3()
    let used = 0
    for (const cell of this.near) {
      if (used >= MAX_LABELS) break
      const d = cell.box.getCenter(p).distanceTo(this.camera.position)
      if (d > LABEL_RADIUS) continue
      p.set(cell.x, Math.max(cell.box.max.y, 0.3) + 0.12, cell.z)
      if (!this.frustum.containsPoint(p)) continue
      p.project(this.camera)
      if (p.z > 1) continue
      let el = this.labels[used]
      if (!el) {
        el = document.createElement('div')
        el.className = 'label'
        this.labelHost.appendChild(el)
        this.labels.push(el)
      }
      if (el.textContent !== cell.asset.name) el.textContent = cell.asset.name
      const x = (p.x * 0.5 + 0.5) * w
      const y = (-p.y * 0.5 + 0.5) * h
      el.style.transform = `translate(${x.toFixed(1)}px, ${y.toFixed(1)}px) translate(-50%, -100%)`
      el.style.opacity = String(Math.min(1, (LABEL_RADIUS - d) / 5))
      el.classList.toggle('on', cell === this.selected)
      el.hidden = false
      used++
    }
    for (let i = used; i < this.labels.length; i++) this.labels[i].hidden = true
  }

  private resize() {
    const el = this.host
    if (!this.renderer || !el.clientWidth || !el.clientHeight) return
    this.renderer.setSize(el.clientWidth, el.clientHeight)
    this.camera.aspect = el.clientWidth / el.clientHeight
    this.camera.updateProjectionMatrix()
    this.dirty = true
    this.redraw()
  }

  dispose() {
    this.disposed = true
    this.letGoOfMouse()
    this.search.abort()
    for (const [el, type, fn, opts] of this.listeners) el.removeEventListener(type, fn, opts)
    this.resizeObs?.disconnect()
    for (const cell of this.cells) {
      this.release(cell)
      if (cell.sprite) {
        ;(cell.sprite.material as THREE.SpriteNodeMaterial).map?.dispose()
        cell.sprite.material.dispose()
      }
    }
    this.cells = []
    this.atlas.dispose()
    for (const l of this.labels) l.remove()
    this.highlight?.dispose()
    this.wireGeometry.dispose()
    this.wireMaterial.dispose()
    if (this.decks) {
      this.decks.geometry.dispose()
      ;(this.decks.material as THREE.Material).dispose()
      this.decks.dispose()
    }
    if (this.floor) {
      this.floor.geometry.dispose()
      ;(this.floor.material as THREE.Material).dispose()
    }
    this.envMap?.dispose()
    if (this.renderer) {
      this.renderer.setAnimationLoop(null)
      this.renderer.domElement.remove()
      this.renderer.dispose()
      this.renderer = null
    }
  }
}

/** A floor that seems to go on for ever: a large plane drawn with grid lines at each cell's edge and finer ones
 *  between, crisp at any distance (each line as wide as a pixel), fading out with distance into the fog. It moves
 *  with the camera, a whole cell at a time, so the lines stay put. */
function makeFloor(): THREE.Mesh {
  const geometry = new THREE.PlaneGeometry(FLOOR_RADIUS * 5, FLOOR_RADIUS * 5)
  geometry.rotateX(-Math.PI / 2)
  const material = new THREE.MeshBasicNodeMaterial({ transparent: true, depthWrite: false })
  material.fog = false
  const p = positionWorld.xz
  const lines = (size: number, offset: number) => {
    const c = p.add(offset).div(size)
    const g = abs(fract(c.sub(0.5)).sub(0.5)).div(fwidth(c))
    return float(1).sub(min(min(g.x, g.y), float(1)))
  }
  const major = lines(CELL, CELL / 2)
  const minor = lines(CELL / 4, 0)
  const dist = length(p.sub(cameraPosition.xz))
  const fade = float(1).sub(smoothstep(float(FLOOR_RADIUS * 0.3), float(FLOOR_RADIUS * 1.9), dist))
  const near = float(1).sub(smoothstep(float(4), float(22), dist))
  // The rows start at the floor's red and blue axes, as an editor's do.
  const axisX = float(1).sub(min(abs(p.y.sub(CELL / 2)).div(fwidth(p.y)).mul(0.6), float(1)))
  const axisZ = float(1).sub(min(abs(p.x.add(CELL / 2)).div(fwidth(p.x)).mul(0.6), float(1)))
  const base = vec3(0.42, 0.45, 0.52)
  const tinted = mix(mix(base, vec3(0.85, 0.3, 0.3), axisX), vec3(0.3, 0.45, 0.9), axisZ)
  material.colorNode = tinted
  material.opacityNode = max(max(major.mul(0.5), minor.mul(0.16).mul(near)), max(axisX, axisZ).mul(0.85)).mul(fade)
  const floor = new THREE.Mesh(geometry, material)
  floor.renderOrder = -1
  floor.frustumCulled = false
  return floor
}

/** A model loaded and placed in its holder, ready to take its cell. */
interface Built {
  holder: THREE.Group
  natural: THREE.Box3
  mixer: THREE.AnimationMixer | null
  action: THREE.AnimationAction | null
  stopMaps: (() => void) | null
  triangles: number
  bytes: number
  far: FarCopy | null
}

/** A model's detail record and the textures it names or might use (`textureLinks`). */
type TextureLinks = Awaited<ReturnType<typeof textureLinks>>

/** An animation's clips, bound to the character `body` it plays on, as the viewer binds them. Its own file only
 *  lends its clips: its textures aren't fetched, and a pose saved beside a clip isn't one to play. */
async function clipsOf(anim: Asset, body: THREE.Object3D): Promise<THREE.AnimationClip[]> {
  const manager = new THREE.LoadingManager()
  manager.setURLModifier((url) => (IMAGE_EXTS.has(extOf(url.split(/[?#]/)[0])) ? BLANK_PNG : url))
  try {
    const s = sourceFor(anim)
    const loaded = await loadModel(s.url, s.ext, manager)
    const takes = loaded.animations.filter((c) => c.duration >= POSE_SECS)
    const clips = (takes.length ? takes : loaded.animations).map((c) => bindClip(c, body, loaded.object))
    disposeObject(loaded.object)
    return clips
  } catch {
    // The character stands still rather than not showing.
    return []
  }
}

/** A thumbnail cut to what's drawn in it: the box round its pixels that aren't see-through, or the whole picture when
 *  it has no transparent margin. */
function cropped(img: ImageBitmap): HTMLCanvasElement {
  const { width: w, height: h } = img
  const canvas = document.createElement('canvas')
  canvas.width = w
  canvas.height = h
  const ctx = canvas.getContext('2d', { willReadFrequently: true })
  if (!ctx || !w || !h) return canvas
  ctx.drawImage(img, 0, 0)
  const px = ctx.getImageData(0, 0, w, h).data
  let [x0, y0, x1, y1] = [w, h, -1, -1]
  for (let y = 0; y < h; y++) {
    for (let x = 0; x < w; x++) {
      if (px[(y * w + x) * 4 + 3] <= 16) continue
      if (x < x0) x0 = x
      if (x > x1) x1 = x
      if (y < y0) y0 = y
      if (y > y1) y1 = y
    }
  }
  if (x1 < 0 || (x0 === 0 && y0 === 0 && x1 === w - 1 && y1 === h - 1)) return canvas
  const out = document.createElement('canvas')
  out.width = x1 - x0 + 1
  out.height = y1 - y0 + 1
  out.getContext('2d')!.drawImage(canvas, x0, y0, out.width, out.height, 0, 0, out.width, out.height)
  return out
}

/** A model's width, height and depth in meters as the server measured them (`meta.dimensions`), turned as its pack's
 *  models face; null when it hasn't measured them. */
function measured(a: Asset): [number, number, number] | null {
  const d = a.meta?.dimensions
  if (!Array.isArray(d) || d.length !== 3) return null
  const [w, h, l] = d.map(Number)
  if (![w, h, l].every((n) => Number.isFinite(n) && n >= 0) || Math.max(w, h, l) <= 0) return null
  // Tilted about X, then turned about Y, as `build` turns the model.
  const facing = packFacings.get(a.pack_id) ?? a.facing ?? { turn: 0, tilt: 0 }
  const tilt = (facing.tilt * Math.PI) / 180
  const turn = (facing.turn * Math.PI) / 180
  const [ct, st] = [Math.abs(Math.cos(tilt)), Math.abs(Math.sin(tilt))]
  const [h1, l1] = [h * ct + l * st, h * st + l * ct]
  const [cy, sy] = [Math.abs(Math.cos(turn)), Math.abs(Math.sin(turn))]
  return [w * cy + l1 * sy, h1, w * sy + l1 * cy]
}

/** How much a model of this size is shrunk with true size on: not at all, unless it's bigger than TRUE_MAX. */
function trueScale(size: [number, number, number]): number {
  return Math.min(1, TRUE_MAX / Math.max(size[0], size[1], size[2], 1e-6))
}

/** Whether a model is worth asking for a far copy of, with far copies tried. One the server hasn't measured asks
 *  anyway, and gets the whole model back if it's small. */
function wantsFar(cell: Cell): boolean {
  if (!trying('far-copies')) return false
  const tris = Number(cell.asset.meta?.triangles)
  return !(tris > 0) || tris > FAR_OVER
}

/** Whether a model drawn from its far copy is small enough to load whole just for being picked. Its far copy says
 *  how big it is when the server hadn't measured it. */
function fullWhenPicked(cell: Cell): boolean {
  const tris = cell.far?.triangles_in ?? Number(cell.asset.meta?.triangles)
  return tris > 0 && tris <= FULL_WHEN_PICKED
}

/** Roughly what a model holds on the GPU: its vertex and index buffers, and each texture with its mipmaps. */
function estimateBytes(root: THREE.Object3D): number {
  let bytes = 0
  const geometries = new Set<THREE.BufferGeometry>()
  const textures = new Set<THREE.Texture>()
  root.traverse((o) => {
    const mesh = o as THREE.Mesh
    if (mesh.geometry && !geometries.has(mesh.geometry)) {
      geometries.add(mesh.geometry)
      for (const a of Object.values(mesh.geometry.attributes)) bytes += (a as THREE.BufferAttribute).array?.byteLength ?? 0
      bytes += mesh.geometry.index?.array.byteLength ?? 0
    }
    const list = mesh.material ? (Array.isArray(mesh.material) ? mesh.material : [mesh.material]) : []
    for (const m of list) {
      for (const slot of MAP_SLOTS) {
        const t = (m as unknown as Record<string, THREE.Texture | null>)[slot]
        if (t) textures.add(t)
      }
    }
  })
  for (const t of textures) {
    const img = t.image as { width?: number; height?: number } | undefined
    bytes += (img?.width ?? 512) * (img?.height ?? 512) * 4 * 1.33
  }
  return bytes
}
