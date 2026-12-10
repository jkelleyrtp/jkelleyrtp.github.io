import { defineConfig } from 'vite'

export default defineConfig({
  server: {
    host: true,
    port: Number(process.env.PORT) || 5173,
    strictPort: true,
    // Allow the Linear Code preview proxy and other hosts to reach the dev server.
    allowedHosts: true,
  },
})
