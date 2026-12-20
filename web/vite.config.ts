/// <reference types="vitest/config" />
import { readFileSync } from 'node:fs'
import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

/** The headers that public/_headers gives every page, so `pnpm preview` behaves like the real site. */
function siteHeaders(): Record<string, string> {
  const lines = readFileSync(new URL('./public/_headers', import.meta.url), 'utf8').split('\n')
  const headers: Record<string, string> = {}
  let inSiteBlock = false
  for (const line of lines) {
    if (!line.trim() || line.startsWith('#')) continue
    if (!line.startsWith(' ')) inSiteBlock = line.trim() === '/*'
    else if (inSiteBlock) {
      const [name, ...value] = line.trim().split(':')
      headers[name] = value.join(':').trim()
    }
  }
  // Browsers ignore these over plain http://localhost, and they would break the local preview.
  delete headers['Strict-Transport-Security']
  headers['Content-Security-Policy'] = headers['Content-Security-Policy'].replace('; upgrade-insecure-requests', '')
  return headers
}

export default defineConfig({
  plugins: [vue()],
  preview: { headers: siteHeaders() },
  test: { environment: 'jsdom', setupFiles: ['src/test-setup.ts'] },
})
