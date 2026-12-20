import { defineConfig } from 'vite';
import { VitePWA } from 'vite-plugin-pwa';
import { fileURLToPath } from 'node:url';

// The course content lives one level up (README.md, docs/, weeks/, capstone/).
// It is bundled at build time via import.meta.glob, and served live in dev,
// so editing a lesson reloads the page.
const repoRoot = fileURLToPath(new URL('..', import.meta.url));

export default defineConfig({
  base: './',
  // The main chunk holds the whole course text (about 2 MB); that is intended.
  build: { chunkSizeWarningLimit: 3000 },
  server: {
    port: 5173,
    fs: { allow: [repoRoot] },
  },
  plugins: [
    // Installable app that works offline: every built file is precached.
    // A new deploy is picked up the next time the app starts.
    VitePWA({
      registerType: 'autoUpdate',
      injectRegister: 'script-defer',
      includeAssets: ['favicon.ico', 'apple-touch-icon-180x180.png', 'icon.svg'],
      manifest: {
        name: 'Learn Rust: Six Weeks to Senior',
        short_name: 'Learn Rust',
        description: 'A six-week, hand-coding Rust course, with practice games.',
        theme_color: '#b7410e',
        background_color: '#ffffff',
        display: 'standalone',
        start_url: './',
        scope: './',
        icons: [
          { src: 'pwa-64x64.png', sizes: '64x64', type: 'image/png' },
          { src: 'pwa-192x192.png', sizes: '192x192', type: 'image/png' },
          { src: 'pwa-512x512.png', sizes: '512x512', type: 'image/png' },
          { src: 'maskable-icon-512x512.png', sizes: '512x512', type: 'image/png', purpose: 'maskable' },
        ],
      },
      workbox: {
        globPatterns: ['**/*.{js,css,html,svg,png,ico,woff2}'],
        // The course text and mermaid are large; cache them anyway so offline is complete.
        maximumFileSizeToCacheInBytes: 12 * 1024 * 1024,
        navigateFallback: 'index.html',
        cleanupOutdatedCaches: true,
      },
    }),
  ],
});
