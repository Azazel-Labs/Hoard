import { readFile } from 'node:fs/promises'
import vue from '@vitejs/plugin-vue'
import { type Plugin, type UserConfig, defineConfig, mergeConfig } from 'vite'

/** The Fluent catalogs without their comments, which are for translators: a fifth of the English one, which every
 *  page loads. A `#` starting a line is always a comment (a value's later lines are indented). */
function catalogsWithoutComments(): Plugin {
  return {
    name: 'catalogs-without-comments',
    enforce: 'pre',
    async load(id) {
      const [path, query] = id.split('?')
      if (!path.endsWith('.ftl') || query !== 'raw') return null
      const text = (await readFile(path, 'utf8'))
        .split(/\r?\n/)
        .filter((line) => !line.startsWith('#'))
        .join('\n')
        .replace(/\n{3,}/g, '\n\n')
      return `export default ${JSON.stringify(text)}`
    },
  }
}

/** The online demo's note in a corner of the page: what it is and where to get the real thing, until it's closed. */
function demoNote(): Plugin {
  const note = `<div class="demo-note" role="note">Demo: nothing you change is saved.
      <a href="https://github.com/Azazel-Labs/Hoard">Get Hoard</a>
      <button type="button" aria-label="Close" onclick="this.parentNode.remove(); sessionStorage.setItem('hoard.demoNote', '0')">×</button></div>
    <script>if (sessionStorage.getItem('hoard.demoNote') === '0') document.querySelector('.demo-note').remove()</script>
    <style>
      .demo-note { position: fixed; z-index: 9999; left: 0.6rem; bottom: 0.6rem; display: flex; align-items: center; gap: 0.5rem;
        padding: 0.3rem 0.4rem 0.3rem 0.8rem; border-radius: 999px; font: 500 0.75rem/1.2 system-ui, sans-serif;
        background: #1d2230ee; color: #e8eaf0; box-shadow: 0 4px 18px #0005; }
      .demo-note a { color: #ffd479; }
      .demo-note button { border: 0; background: none; color: inherit; font: inherit; font-size: 1rem; line-height: 1; cursor: pointer; padding: 0 0.3rem; }
      /* On a phone an asset's details and the selection bar take the foot of the screen, with their buttons in it. */
      @media (max-width: 900px) { body:has(.detail, .selbar) .demo-note { display: none; } }
    </style>
    <div id="app"></div>`
  return {
    name: 'demo-note',
    transformIndexHtml: (html) => html.replace('<title>Hoard</title>', '<title>Hoard demo</title>').replace('<div id="app"></div>', note),
  }
}

/**
 * `vite build --mode demo` makes the online demo (dist-demo/): the portal served from a folder of a static site
 * (HOARD_DEMO_BASE, /Hoard/ on GitHub Pages), with the service worker that answers it from a recording (demo/sw.ts,
 * as sw.js at the folder's top so it's in charge of all of it). scripts/demo-site.mts records the library into it.
 */
function demo(mode: string): UserConfig {
  if (mode !== 'demo') return {}
  return {
    base: process.env.HOARD_DEMO_BASE ?? '/Hoard/',
    plugins: [demoNote()],
    build: {
      outDir: 'dist-demo',
      rolldownOptions: {
        input: { index: 'index.html', sw: 'demo/sw.ts' },
        output: { entryFileNames: (chunk) => (chunk.name === 'sw' ? 'sw.js' : 'assets/[name]-[hash].js') },
      },
    },
  }
}

// In dev, Vite serves the UI on :5173 and proxies the API to hoardd on :4627.
// In production, hoardd serves the built `dist/` itself, so there's no CORS to configure.
export default defineConfig(({ mode }) => mergeConfig({
  plugins: [catalogsWithoutComments(), vue()],
  build: {
    rolldownOptions: {
      output: {
        // Vue itself, shared by the first page and the parts that load later, gets a name of its own.
        codeSplitting: { groups: [{ name: 'vue', test: /node_modules[\\/]@?vue[\\/]/ }] },
      },
    },
    // three.js with its WebGPU renderer is one ~650 kB chunk, loaded only when a 3D viewer opens.
    chunkSizeWarningLimit: 700,
  },
  server: {
    // The catalogs live beside the server's, in ../locales.
    fs: { allow: ['..'] },
    proxy: {
      '/api': process.env.HOARD_API ?? 'http://127.0.0.1:4627',
      '/mcp': process.env.HOARD_API ?? 'http://127.0.0.1:4627',
      '/auth': process.env.HOARD_API ?? 'http://127.0.0.1:4627',
    },
  },
}, demo(mode)))
