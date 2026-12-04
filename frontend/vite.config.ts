import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  build: {
    assetsDir: 'static',
    rollupOptions: {
      output: {
        // Append a build timestamp to every JS/CSS asset filename to bust browser cache
        // whenever the build runs, even if source content is identical.
        entryFileNames: (chunk) => `static/[name]-${Date.now()}-[hash].js`,
        chunkFileNames: (chunk) => `static/[name]-${Date.now()}-[hash].js`,
        assetFileNames: (chunk) => `static/[name]-${Date.now()}-[hash][extname]`,
      },
    },
  },
  server: {
    port: 3000,
    historyApiFallback: true,
    proxy: {
      '/api': {
        target: 'http://crucible-backend-svc:8080',
        changeOrigin: true,
      },
    },
  },
});
