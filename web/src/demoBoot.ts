// The online demo only (`npm run build:demo`): its server is a service worker answering from a recording
// (web/demo/sw.ts), which has to be in charge of the page before the portal asks it anything.

export async function startDemo(): Promise<void> {
  if (!('serviceWorker' in navigator)) {
    document.body.textContent = 'The Hoard demo needs a browser with service workers.'
    throw new Error('no service workers')
  }
  const base = import.meta.env.BASE_URL
  // Arriving with nothing asked for, the demo opens on its models, A to Z: the newest first would be its fonts.
  if (!location.search && !location.hash) history.replaceState(history.state, '', `${location.pathname}?kind=model&sort=name`)
  // A classic script (it's bundled with nothing to import), which every browser runs as a service worker.
  await navigator.serviceWorker.register(`${base}sw.js`, { scope: base })
  if (navigator.serviceWorker.controller) return
  // The first visit: the worker takes charge of this page once it's active (it claims its clients).
  await new Promise<void>((resolve) => {
    navigator.serviceWorker.addEventListener('controllerchange', () => resolve(), { once: true })
  })
}
