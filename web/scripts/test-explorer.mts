// Browser regressions for the explorer's actual input handlers and streaming scheduler; no GPU or server needed.
import assert from 'node:assert/strict'
import { fileURLToPath } from 'node:url'
import { chromium } from '@playwright/test'
import { createServer } from 'vite'
const root = fileURLToPath(new URL('..', import.meta.url))
const fixture = `
<div id="host" style="width:1000px;height:800px"><canvas style="width:1000px;height:800px"></canvas></div><div id="labels"></div>
<script type="module">
import { ExplorerStage } from '/src/explorerStage.ts';
import { api } from '/src/api.ts';
import * as THREE from 'three/webgpu';
const assert = (ok, message) => { if (!ok) throw Error(message) };
const host = document.querySelector('#host'), canvas = host.querySelector('canvas');
const stage = new ExplorerStage(host, document.querySelector('#labels'), {});
stage.renderer = { domElement: canvas };
canvas.setPointerCapture = () => {};
stage.holdMouse = () => {};
stage.letGoOfMouse = () => {};
let picks = 0;
stage.pick = () => { picks++; return null };
stage.bindInput(canvas);
const event = (type, buttons, x, y, button = -1, extra = {}) => canvas.dispatchEvent(new PointerEvent(type, {
  pointerId: 1, pointerType: 'mouse', buttons, button, clientX:x, clientY:y, ...extra
}));
const reset = () => { stage.camera.position.set(0, 10, 10); stage.yaw = 0; stage.pitch = 0; stage.aim(); stage.orbit = false };
for (const first of [1, 2]) {
  reset();
  event('pointerdown', first, 100, 100, first === 1 ? 0 : 2);
  event('pointermove', first, 110, 105);
  const before = stage.camera.position.clone(), rotation = stage.camera.quaternion.clone();
  event('pointermove', 3, 110, 105, first === 1 ? 2 : 0);
  event('pointermove', 3, 135, 125);
  assert(stage.camera.position.distanceTo(before) > 0.1, 'Both button orders must pan');
  assert(stage.camera.quaternion.equals(rotation), 'Panning must not rotate');
  event('pointermove', first, 135, 125, first === 1 ? 2 : 0);
  event('pointermove', first, 145, 125);
  assert(!stage.camera.quaternion.equals(rotation), 'Releasing a button must resume looking');
  event('pointerup', 0, 145, 125, first === 1 ? 0 : 2);
}
reset();
event('pointerdown', 1, 100, 100, 0);
event('pointermove', 3, 100, 100, 2);
event('pointerup', 0, 100, 100, 0);
assert(picks === 0, 'A button chord must not accidentally select');
reset();
event('pointerdown', 2, 100,100,2); event('pointermove', 2,110,110);
Object.defineProperty(document, 'pointerLockElement', { configurable:true, value:canvas });
event('pointermove', 2,110,110);
event('pointermove', 3,110,110,0);
const lockedPosition=stage.camera.position.clone(), lockedRotation=stage.camera.quaternion.clone();
event('pointermove', 3,110,110,-1,{movementX:20,movementY:10});
assert(stage.camera.position.distanceTo(lockedPosition)>0.1 && stage.camera.quaternion.equals(lockedRotation), 'Locked mouse must also pan using raw movement');
delete document.pointerLockElement;
event('pointerup',0,110,110,2);
reset(); stage.orbit = true;
event('pointerdown', 1, 100, 100, 0);
event('pointermove', 3, 100, 100, 2);
const rotation = stage.camera.quaternion.clone();
event('pointermove', 3, 125, 125);
assert(stage.camera.quaternion.equals(rotation), 'Chord must override orbit mode');
event('pointerup', 0, 125, 125, 0);
reset();
event('pointerdown', 4, 100, 100, 1);
event('pointermove', 4, 120, 120);
assert(stage.camera.position.x !== 0, 'Middle-button pan must still work');
event('pointercancel', 0, 120, 120, 1);
assert(stage.pointers.size === 0, 'Cancel must release the gesture');

const assets = [[1,1,1], [24,24,24], [24,0.1,24], [0.2,24,0.2]].map((dimensions, i) => ({
  id: String(i), name: String(i), pack_id: 'pack', kind: 'model', ext: 'glb', meta: { dimensions, triangles: 100 }, has_thumb:false
}));
api.search = async () => ({ items: assets, total: assets.length });
await stage.fetchPage();
assert(stage.cells.length === 4, 'Fixture must use the real cell creation path');
stage.setTrueSize(true);
const calls = [], drops = [];
stage.loadCell = cell => { calls.push(cell.asset.id); cell.state = 'loading' };
stage.unload = cell => { drops.push(cell.asset.id); cell.state = 'idle'; cell.holder = null };
for (const cell of stage.cells) { cell.x = 0; cell.z = 0; stage.restBox(cell) }
stage.camera.position.set(0,12,120); stage.camera.lookAt(0,12,0);
stage.schedule(1);
assert(!calls.includes('0') && calls.includes('1') && calls.includes('2') && calls.includes('3'), 'Large, flat and tall models must load beyond 100m; small models must not');
const large = stage.cells[1];
assert(stage.standInLength(stage.cells[3]) === 24, 'Tall narrow models must retain their height before loading');
for (const cell of stage.cells) cell.state = 'failed';
stage.cells = [large]; large.state = 'ready'; large.holder = new THREE.Group();
large.natural = new THREE.Box3(new THREE.Vector3(-12,0,-12), new THREE.Vector3(12,24,12));
stage.place(large);
const atPixels = px => {
  stage.camera.position.copy(large.bounds.center).add(new THREE.Vector3(0,0,24 * stage.perMeter() / px));
  stage.camera.lookAt(large.bounds.center); stage.schedule(performance.now());
};
atPixels(50); assert(large.state === 'ready', 'Keep a loaded model between load and unload thresholds');
atPixels(40); assert(large.state === 'idle', 'Unload when small enough');
atPixels(50); assert(large.state === 'idle', 'Do not immediately reload in the hysteresis band');
atPixels(65); assert(large.state === 'loading', 'Reload once large enough on screen');
large.state = 'idle'; calls.length = 0;
stage.trueSize = false;
stage.camera.position.copy(large.bounds.center).add(new THREE.Vector3(0,0,80));
stage.schedule(5); assert(calls.length === 0, 'Normal mode keeps its fixed load distance');
stage.camera.position.copy(large.bounds.center).add(new THREE.Vector3(0,0,20));
stage.schedule(6); assert(calls.length === 1, 'Normal mode still loads nearby models');
const small = { ...large, asset:assets[0], state:'ready', holder:new THREE.Group(), bytes:1024 * 2**20, priority:40, dist:10 };
large.state='idle'; large.priority=10; large.dist=120; stage.cells=[large,small];
assert(stage.makeRoom(large,'full') && drops.includes('0'), 'Budget must prefer a large distant model to a tiny nearby one');
window.explorerStage = stage;
window.explorerResult = 'Mouse chord panning, gesture transitions, large/flat/tall streaming, hysteresis, and normal-mode thresholds passed.';
</script>`
const server = await createServer({ root, server:{host:'127.0.0.1',port:0}, plugins:[{
  name:'explorer-test-page', configureServer(server) {
    server.middlewares.use('/__explorer-test', async (_req,res) => {
      res.setHeader('Content-Type','text/html'); res.end(await server.transformIndexHtml('/__explorer-test', fixture))
    })
  },
}] })
await server.listen()
const browser = await chromium.launch()
try {
  const page = await browser.newPage()
  page.on('pageerror', error => console.error(error.message))
  const address = server.httpServer!.address()
  if (!address || typeof address === 'string') throw Error('No test listener')
  await page.goto(`http://127.0.0.1:${address.port}/__explorer-test`)
  await page.waitForFunction(() => (window as any).explorerResult, undefined, { timeout: 15000 })
  for (const first of ['left', 'right'] as const) {
    const second = first === 'left' ? 'right' : 'left'
    await page.evaluate(() => { const s = (window as any).explorerStage; s.camera.position.set(0,10,10); s.yaw=0; s.pitch=0; s.aim(); s.orbit=false })
    await page.mouse.move(100,100)
    await page.mouse.down({ button:first })
    await page.mouse.move(120,110)
    await page.mouse.down({ button:second })
    const before = await page.evaluate(() => { const c=(window as any).explorerStage.camera; return { p:c.position.toArray(), q:c.quaternion.toArray() } })
    await page.mouse.move(150,130)
    const after = await page.evaluate(() => { const c=(window as any).explorerStage.camera; return { p:c.position.toArray(), q:c.quaternion.toArray() } })
    assert.notDeepEqual(after.p,before.p)
    assert.deepEqual(after.q,before.q)
    await page.mouse.up({ button:second })
    await page.mouse.move(160,140)
    const rotation = await page.evaluate(() => (window as any).explorerStage.camera.quaternion.toArray())
    assert.notDeepEqual(rotation,after.q)
    await page.mouse.up({ button:first })
  }
  console.log(await page.evaluate(() => (window as any).explorerResult))
} finally { await browser.close(); await server.close() }
