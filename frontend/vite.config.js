import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { quasar } from '@quasar/vite-plugin'

export default defineConfig({
  plugins: [vue(), quasar()],
  server: { proxy: { '/api': { target: 'http://127.0.0.1:8000', changeOrigin: true } } }
})
