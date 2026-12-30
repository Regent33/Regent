import { fileURLToPath } from 'node:url';
import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import tailwindcss from '@tailwindcss/vite';

// `@/app` is Setup's own. `@/shared` is the Desktop App's: its paper, buttons and
// dots, so the two look the same and nothing is drawn twice.
const root = fileURLToPath(new URL('.', import.meta.url));
const shared = fileURLToPath(new URL('../Desktop/shared', import.meta.url));

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: [
      { find: /^@\/shared\//, replacement: `${shared}/` },
      { find: /^@\//, replacement: root.replace(/\\/g, '/') },
    ],
    dedupe: ['react', 'react-dom'],
  },
  build: { outDir: 'out' },
  // Desktop dev-server owns 3000; Setup takes 3100 so both can run at once.
  server: { port: 3100, strictPort: true, fs: { allow: ['..'] } },
  // Tauri drives the build; keep clear, non-minified errors during bring-up.
  clearScreen: false,
});
