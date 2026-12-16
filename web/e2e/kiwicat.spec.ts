import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'

import { type Pack, assetsOf, signedIn, uploadPack, waitReady } from './support/api'
import { meterGlb, quadGltf, zipNames } from './support/files'
import { doubleClick, expect, openPack, test, tile, unique } from './support/test'

// Kiwicat keeps the import options its author set for a model in `<model>.import` beside it, a JSON object. Hoard keeps
// it with its model, byte for byte under its own name, and lists the model at the scale it sets. Godot's `.import`
// files, INI-style text, are still left out.
test("a Kiwicat model's import options go with it, and set its size", async ({ api }) => {
  const root = mkdtempSync(join(tmpdir(), 'hoard-e2e-kiwicat-'))
  const folder = `E2E Kiwicat ${unique()}`
  const options = '{\n  "origin": "source",\n  "scale": 0.75,\n  "doubleSided": "source",\n  "lod0": { "ratio": 1 }\n}\n'
  mkdirSync(join(root, folder, 'props'), { recursive: true })
  mkdirSync(join(root, folder, 'godot'), { recursive: true })
  writeFileSync(join(root, folder, 'props', 'crate.glb'), meterGlb())
  writeFileSync(join(root, folder, 'props', 'crate.glb.import'), options)
  writeFileSync(join(root, folder, 'godot', 'barrel.glb'), meterGlb())
  writeFileSync(
    join(root, folder, 'godot', 'barrel.glb.import'),
    '[remap]\n\nimporter="scene"\ntype="PackedScene"\npath="res://.godot/imported/barrel.glb-0.scn"\n',
  )
  const created = await api.post('/api/admin/locations', {
    data: { name: folder, mode: 'watched', path: root, kinds: [], catch_all: false },
  })
  expect(created.ok(), await created.text()).toBe(true)
  const loc = (await created.json()) as { id: number }
  try {
    let pack: Pack | undefined
    await expect
      .poll(
        async () => {
          pack = ((await (await api.get('/api/packs')).json()) as Pack[]).find((p) => p.name === folder)
          return pack?.id
        },
        { timeout: 60_000 },
      )
      .toBeTruthy()
    await waitReady(api, [pack!.id])
    const paths = (await assetsOf(api, pack!.id)).map((a) => a.path).sort()
    expect(paths, "Godot's .import is left out").toEqual(['godot/barrel.glb', 'props/crate.glb', 'props/crate.glb.import'])
    const assets = await assetsOf(api, pack!.id)
    const crate = assets.find((a) => a.path === 'props/crate.glb')!
    const sidecar = assets.find((a) => a.path === 'props/crate.glb.import')!

    type Detail = { meta: Record<string, unknown>; links: { id: string; rel: string }[] }
    const detail = async (id: string) => (await (await api.get(`/api/assets/${id}`)).json()) as Detail
    await expect.poll(async () => (await detail(crate.id)).meta.dimensions, { timeout: 60_000 }).toEqual([0.75, 0.75, 0.75])
    const shown = await detail(crate.id)
    expect(shown.meta.file_dimensions).toEqual([1, 1, 1])
    expect(shown.meta.import_options).toEqual(JSON.parse(options))
    expect(shown.links).toContainEqual(expect.objectContaining({ id: sidecar.id, rel: 'options' }))
    const barrel = assets.find((a) => a.path === 'godot/barrel.glb')!
    await expect.poll(async () => (await detail(barrel.id)).meta.dimensions, { timeout: 60_000 }).toEqual([1, 1, 1])
    expect((await detail(barrel.id)).meta.import_options).toBeUndefined()

    // Not a tile of its own in the grid.
    const grid = (await (
      await api.get('/api/assets', { params: { pack: pack!.id, limit: 500, facets: false, hide_supporting: true } })
    ).json()) as { items: { id: string }[] }
    expect(grid.items.map((a) => a.id)).not.toContain(sidecar.id)
    expect(grid.items.map((a) => a.id)).toContain(crate.id)

    // The download zip, and the manifest the editor plugins and `get_bundle` read, carry it beside the model.
    const zip = await api.get(`/api/assets/${crate.id}/bundle.zip`)
    expect(zip.ok()).toBe(true)
    expect(zipNames(await zip.body()).filter((n) => !n.endsWith('/') && !n.endsWith('.md')).map((n) => n.split('/').slice(1).join('/')).sort())
      .toEqual(['crate.glb', 'crate.glb.import'])
    const manifest = (await (await api.post('/api/manifest', { data: { ids: [crate.id], include_deps: true } })).json()) as {
      entries: { id: string; bundle_path?: string; url: string }[]
    }
    const entry = manifest.entries.find((e) => e.id === sidecar.id)!
    expect(entry.bundle_path).toBe('crate.glb.import')
    expect(await (await api.get(entry.url)).text(), 'byte for byte').toBe(options)
  } finally {
    await api.delete(`/api/admin/locations/${loc.id}`)
    rmSync(root, { recursive: true, force: true })
  }
})

// A watched folder scanned before Hoard kept these: its next scan picks them up, and leaves the models as they are.
test('a rescan picks up import options it skipped before', async ({ api }) => {
  const root = mkdtempSync(join(tmpdir(), 'hoard-e2e-kiwicat-'))
  const folder = `E2E Kiwicat Rescan ${unique()}`
  mkdirSync(join(root, folder))
  writeFileSync(join(root, folder, 'rock.glb'), meterGlb())
  const created = await api.post('/api/admin/locations', {
    data: { name: folder, mode: 'watched', path: root, kinds: [], catch_all: false },
  })
  expect(created.ok(), await created.text()).toBe(true)
  const loc = (await created.json()) as { id: number }
  try {
    const packNamed = async () => ((await (await api.get('/api/packs')).json()) as Pack[]).find((p) => p.name === folder)
    await expect.poll(async () => (await packNamed())?.id, { timeout: 60_000 }).toBeTruthy()
    const pack = (await packNamed())!
    await waitReady(api, [pack.id])
    const [rock] = await assetsOf(api, pack.id)
    type Detail = { meta: Record<string, unknown>; updated_at: string }
    const detail = async () => (await (await api.get(`/api/assets/${rock.id}`)).json()) as Detail
    await expect.poll(async () => (await detail()).meta.dimensions, { timeout: 60_000 }).toEqual([1, 1, 1])
    const before = await detail()

    writeFileSync(join(root, folder, 'rock.glb.import'), '{ "scale": 0.75 }')
    expect((await api.post(`/api/admin/locations/${loc.id}/scan`)).ok()).toBe(true)
    await expect.poll(async () => (await detail()).meta.dimensions, { timeout: 60_000 }).toEqual([0.75, 0.75, 0.75])
    expect((await assetsOf(api, pack.id)).map((a) => a.path).sort()).toEqual(['rock.glb', 'rock.glb.import'])
    expect((await detail()).updated_at, 'the model is not read again').toBe(before.updated_at)
  } finally {
    await api.delete(`/api/admin/locations/${loc.id}`)
    rmSync(root, { recursive: true, force: true })
  }
})

// What the model shows of them: its details list them, and the viewer measures it at the scale they set. An upload keeps
// them as a watched folder does.
test("a model's details list its import options, and the viewer sizes it by them", async ({ page, baseURL }) => {
  const api = await signedIn(baseURL!)
  const name = `E2E Kiwicat Upload ${unique()}`
  const pack = await uploadPack(api, name, [
    { relpath: 'crate.glb', data: meterGlb() },
    { relpath: 'crate.glb.import', data: Buffer.from('{ "origin": "source", "scale": 0.75, "doubleSided": "source", "lod0": { "ratio": 1 } }') },
  ])
  await waitReady(api, [pack.id])
  const crate = (await assetsOf(api, pack.id)).find((a) => a.path === 'crate.glb')!
  await openPack(page, pack.id, name)
  await expect(tile(page, 'crate.glb')).toHaveCount(0)
  await tile(page, 'Crate').first().click()
  const panel = page.getByRole('complementary', { name: 'Asset details' })
  await expect(panel.getByText('scale 0.75, origin source, doubleSided source, lod0.ratio 1')).toBeVisible()
  await expect(panel.getByRole('button', { name: /import options/ })).toBeVisible()
  // Measured at that size too: the measured views' facts (where there's a renderer to draw them), and where it stands.
  const stats = (await (await api.get('/api/stats')).json()) as { renderer?: string }
  if (/^(gpu|cpu):/.test(stats.renderer ?? '')) {
    const measured = await api.get(`/api/assets/${crate.id}/measured`)
    expect(measured.ok(), await measured.text()).toBe(true)
    await expect
      .poll(async () => ((await (await api.get(`/api/assets/${crate.id}`)).json()) as { meta: { measured?: { size_m?: number[] } } }).meta.measured?.size_m)
      .toEqual([0.75, 0.75, 0.75])
  }
  const placement = (await (await api.get(`/api/assets/${crate.id}/placement`)).json()) as Record<string, unknown>
  expect(placement.size_m).toEqual([0.75, 0.75, 0.75])
  expect((placement.frame as Record<string, unknown>).import_scale).toEqual([0.75, 0.75, 0.75])

  await doubleClick(page, tile(page, 'Crate'))
  const viewer = page.getByRole('dialog', { name: 'View Crate in 3D' })
  await expect(viewer.getByText(/1 tri/)).toBeVisible({ timeout: 20_000 })
  await page.keyboard.press('i')
  const info = viewer.getByRole('region', { name: 'Scene information' })
  const row = (label: string) => info.locator('dl > div').filter({ has: page.getByText(label, { exact: true }) }).locator('dd')
  await expect(row('Height')).toHaveText('75 cm')
  await expect(row('Width')).toHaveText('75 cm')
})

// An uploaded .gltf is packed into a .glb, unless import options name it: then it stays, so they still do.
test('a .gltf that import options name keeps its name and its options', async ({ baseURL }) => {
  const api = await signedIn(baseURL!)
  const sign = quadGltf('sign.bin')
  const pack = await uploadPack(api, `E2E Kiwicat glTF ${unique()}`, [
    { relpath: 'sign.gltf', data: sign.gltf },
    { relpath: 'sign.bin', data: sign.bin },
    { relpath: 'sign.gltf.import', data: Buffer.from('{ "scale": 0.5 }') },
  ])
  await waitReady(api, [pack.id])
  const assets = await assetsOf(api, pack.id)
  expect(assets.map((a) => a.path).sort()).toEqual(['sign.bin', 'sign.gltf', 'sign.gltf.import'])
  const model = assets.find((a) => a.path === 'sign.gltf')!
  const full = (await (await api.get(`/api/assets/${model.id}`)).json()) as {
    meta: Record<string, unknown>
    links: { rel: string }[]
  }
  expect(full.meta.import_options).toEqual({ scale: 0.5 })
  expect(full.meta.dimensions).toEqual([1, 1, 0])
  expect(full.links.map((l) => l.rel)).toContain('options')
})
