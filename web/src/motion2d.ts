// Moving thumbnails of 2D animations, recorded by this browser. The server makes a 3D animation's itself, but only a
// browser plays Spine and DragonBones skeletons, Lottie animations, Aseprite files and sprite sheets. Each of those
// players hands over a `Reel`: a short loop as frames it can draw one at a time, with how long each shows. This draws
// every frame into one sheet and sends it with their times; the server makes the looping animated WebP its tile plays
// when pointed at (`PUT /api/assets/{id}/motion`).
//
// To record another kind of 2D animation, give its player a function that makes a `Reel` of it, and add it to `KINDS`.
import { api, type Asset, type MotionUpload } from './api'
import { auth } from './auth'
import { canDrawThumbs } from './browserThumbs'
import { animatedAseprite, asepriteReel, sheetReel, spriteSheet } from './sprites'
import { isLottieAsset, isSkeletonAsset } from './viewers'

/** A frame's longer side in the recording, as the server's own moving thumbnails. */
export const MOTION_SIZE = 256
/** The longest stretch recorded: a longer loop is cut there. A shorter one is recorded whole, so it loops cleanly. */
export const MAX_LOOP_MS = 5000

/** A loop of a 2D animation, ready to record. */
export interface Reel {
  /** A frame's size as the animation draws it; it's scaled to fit the recording. */
  width: number
  height: number
  /** How long each frame shows, in milliseconds: one for each frame. */
  ms: number[]
  /** Draw frame `i` filling a `w`×`h` canvas, which is clear. */
  draw(ctx: CanvasRenderingContext2D, i: number, w: number, h: number): void | Promise<void>
  /** Hard-edged pixel art: scaled without smoothing, by whole steps where it's small, and kept lossless. */
  pixelArt?: boolean
  /** Let go of what the player holds, once recorded. */
  dispose?(): void
}

/**
 * The kinds of 2D animation recorded, each with how to make a reel of one. `byItself` kinds are recorded wherever this
 * browser draws thumbnails for a whole pack; the others only from their player, once someone has watched it (a
 * sprite sheet's frames are a guess, which the player shows and lets them correct).
 */
// Each test is called through, not named, as some of these modules import this one.
const KINDS: { is(a: Asset): boolean; reel(a: Asset, fps: number): Promise<Reel | null>; byItself: boolean }[] = [
  {
    is: (a) => isSkeletonAsset(a),
    reel: async (a, fps) => {
      const { skeletonOf, skeletonReel } = await import('./skeleton2d')
      return skeletonReel(await skeletonOf(a), fps)
    },
    byItself: true,
  },
  { is: (a) => isLottieAsset(a), reel: async (a, fps) => (await import('./lottie')).lottieReel(a, fps), byItself: true },
  { is: (a) => animatedAseprite(a), reel: (a) => asepriteReel(a), byItself: true },
  { is: (a) => spriteSheet(a), reel: (a) => sheetReel(a), byItself: false },
]

/** The rate moving thumbnails play at, while they're on (Settings → Thumbnails); null while they're off. */
export function motionFps(): number | null {
  return auth.status?.motion_fps ?? null
}

/** Whether this browser could record a moving thumbnail the asset lacks. `byItself`: without anyone watching it. */
export function wantsBrowserMotion(a: Asset, byItself = false): boolean {
  return (
    !!motionFps() && canDrawThumbs() && !a.has_motion && KINDS.some((k) => k.is(a) && (k.byItself || !byItself))
  )
}

/** Record the asset's moving thumbnail with its player, when it lacks one. Resolves with the server's answer. */
export async function recordMotion(a: Asset, reel?: Reel | null): Promise<MotionUpload | null> {
  const fps = motionFps()
  if (!fps || !canDrawThumbs()) return null
  reel ??= await KINDS.find((k) => k.is(a))?.reel(a, fps)
  if (!reel) return null
  try {
    return await sendReel(a, reel)
  } finally {
    reel.dispose?.()
  }
}

/** The asset with its new moving thumbnail, for lists to show it. */
export function withMotion(a: Asset, r: MotionUpload): Asset {
  return r.made ? { ...a, has_motion: true, motion_rev: r.motion_rev ?? a.motion_rev } : a
}

/** How long each frame of a steady `fps` shows over `secs` (two frames at least, cut at `MAX_LOOP_MS`). */
export function steadyFrames(secs: number, fps: number): number[] {
  const span = Math.min(secs * 1000, MAX_LOOP_MS)
  const count = Math.max(2, Math.round((span / 1000) * fps))
  return Array.from({ length: count }, () => Math.max(1, Math.round(span / count)))
}

/** As many of `ms` from the start as play within `MAX_LOOP_MS`. */
export function withinLoop(ms: number[]): number[] {
  const out: number[] = []
  let total = 0
  for (const t of ms) {
    if (out.length >= 2 && total + t > MAX_LOOP_MS) break
    out.push(t)
    total += t
  }
  return out
}

/** Draw every frame of the reel into one sheet and send it. Nothing's sent for one that doesn't move. */
async function sendReel(a: Asset, reel: Reel): Promise<MotionUpload | null> {
  const n = reel.ms.length
  if (n < 2 || !(reel.width > 0 && reel.height > 0)) return null
  const long = Math.max(reel.width, reel.height)
  // Pixel art smaller than a thumbnail grows by a whole step, so each pixel stays square.
  const scale = reel.pixelArt && long < MOTION_SIZE ? Math.max(1, Math.floor(MOTION_SIZE / long)) : MOTION_SIZE / long
  const [w, h] = [Math.max(1, Math.round(reel.width * scale)), Math.max(1, Math.round(reel.height * scale))]
  const cols = Math.ceil(Math.sqrt(n))
  const sheet = document.createElement('canvas')
  ;[sheet.width, sheet.height] = [w * cols, h * Math.ceil(n / cols)]
  const frame = document.createElement('canvas')
  ;[frame.width, frame.height] = [w, h]
  const out = sheet.getContext('2d')
  const ctx = frame.getContext('2d', { willReadFrequently: true })
  if (!out || !ctx) return null
  const looks = new Set<number>()
  let drawn = false
  for (let i = 0; i < n; i++) {
    ctx.setTransform(1, 0, 0, 1, 0, 0)
    ctx.clearRect(0, 0, w, h)
    ctx.imageSmoothingEnabled = !reel.pixelArt
    await reel.draw(ctx, i, w, h)
    const px = ctx.getImageData(0, 0, w, h).data
    looks.add(fingerprint(px))
    drawn ||= px.some((v, k) => (k & 3) === 3 && v > 16)
    out.drawImage(frame, (i % cols) * w, Math.floor(i / cols) * h)
  }
  // Empty throughout, or the same picture over and over: a still says it as well.
  if (!drawn || looks.size < 2) return null
  const png = await new Promise<Blob | null>((resolve) => sheet.toBlob(resolve, 'image/png'))
  return png ? api.putMotion(a.id, png, cols, reel.ms, !!reel.pixelArt) : null
}

/** A cheap hash of a frame's pixels, to tell frames that differ from ones that don't. */
function fingerprint(px: Uint8ClampedArray): number {
  let h = 2166136261
  for (let i = 0; i < px.length; i++) h = Math.imul(h ^ px[i], 16777619)
  return h >>> 0
}
