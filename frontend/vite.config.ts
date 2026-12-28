import { fileURLToPath, URL } from 'node:url'
import { existsSync, readFileSync, readdirSync, rmSync } from 'node:fs'
import { basename, resolve } from 'node:path'

import { defineConfig, type Plugin } from 'vite'
import { primeTrimPlugin } from './vite-plugins/prime-trim'
import { addReferrerPolicies, addReferrerPoliciesToDirectory, referrerPolicyTransform } from './vite-plugins/referrer-policy'
import vue from '@vitejs/plugin-vue'
import vueJsx from '@vitejs/plugin-vue-jsx'
import { parse } from 'yaml'
import sirv from 'sirv'

// The whole project is configured by a single config.yml at the root of the repository.
// Its `frontend` section is inlined in the bundle at build time, which means the frontend
// has to be rebuilt after changing it.
const configurationPath = fileURLToPath(new URL('../config.yml', import.meta.url))
const configuration = parse(readFileSync(configurationPath, 'utf8'))

if (!configuration?.frontend) {
  throw new Error(`no 'frontend' section found in ${configurationPath}`)
}

// the backend refuses to start without a valid list, so a frontend built from another one would not match it
const contentTypes: unknown = configuration.content_types
if (!Array.isArray(contentTypes) || contentTypes.length === 0 || new Set(contentTypes).size !== contentTypes.length) {
  throw new Error(`'content_types' in ${configurationPath} must be a non-empty list without duplicates`)
}

// Mirror Config::emails_enabled. A separate frontend build may not see the API's environment.
const resetOverride = configuration.frontend.password_reset_enabled
if (resetOverride !== undefined && typeof resetOverride !== 'boolean') {
  throw new Error(`'frontend.password_reset_enabled' in ${configurationPath} must be a boolean`)
}
const demoMode = process.env.ARCADIA_API__DEMO_MODE?.trim().toLowerCase() ?? String(configuration.api?.demo_mode ?? false)
const smtpConfigured = ['host', 'port', 'username', 'password', 'from_email', 'from_name'].every((key) => {
  const value = configuration.smtp?.[key]
  const override = process.env[`ARCADIA_SMTP__${key.toUpperCase()}`]
  if (override === undefined) return value != null
  // As in shared/src/config.rs, overrides of strings and invalid YAML stay literal strings.
  if (typeof value === 'string') return true
  try {
    return parse(override, { logLevel: 'error' }) != null
  } catch {
    return true
  }
})
const passwordResetEnabled = demoMode !== 'true' && (resetOverride ?? smtpConfigured)

const referrerAllowedDomains: string[] = configuration.frontend.referrer_allowed_domains ?? []
// The websites whose ratings are displayed: TMDB, collected by arcadia itself when its API key is set, and the ones
// the scraper plugins accept links from. Only the websites whose ratings are collected have a `rating_scale`.
const publicRatingWebsites = [
  {
    name: 'TMDB',
    abbreviation: 'TMDB',
    domain: 'themoviedb.org',
    icon: '/logos/external_links/tmdb.svg',
    rating_scale: configuration.api?.tmdb_api_key ? '/ 10' : undefined,
  },
  ...(configuration.scrapers ?? []).flatMap(
    (plugin: { ratings_url?: string; sources: Record<string, { abbreviation?: string; domain: string; icon: string; rating_scale?: string }> }) =>
      Object.entries(plugin.sources).map(([name, website]) => {
        if (!website.abbreviation) throw new Error(`no 'abbreviation' set for the scraper source '${name}' in ${configurationPath}`)
        if (website.rating_scale && !plugin.ratings_url)
          throw new Error(`'rating_scale' set for the scraper source '${name}' whose plugin has no 'ratings_url' in ${configurationPath}`)
        return { name, abbreviation: website.abbreviation, domain: website.domain, icon: website.icon, rating_scale: website.rating_scale }
      }),
  ),
]

const customIconsPlugin = (): Plugin => {
  const virtualModuleId = 'virtual:custom-icons.css'
  // icons shipped with Arcadia, the instance's custom icons come after them to override them
  const iconsDirs = [resolve(__dirname, 'src/assets/icons'), resolve(__dirname, 'src/assets/custom-icons')]

  const generateCss = (): string =>
    iconsDirs
      .filter((dir) => existsSync(dir))
      .flatMap((dir) =>
        readdirSync(dir)
          .filter((f) => f.endsWith('.svg'))
          .map((file) => resolve(dir, file)),
      )
      .map((path) => {
        const name = basename(path, '.svg')
        const svgContent = readFileSync(path, 'utf8')
        const dataUri = `data:image/svg+xml;utf8,${encodeURIComponent(svgContent)}`
        return `
.pi.pi-${name}:before,
.pi-${name}:before {
  content: "" !important;
  display: inline-block !important;
  width: 1em !important;
  height: 1em !important;
  background-color: currentColor !important;
  -webkit-mask: url("${dataUri}") no-repeat center / contain !important;
  mask: url("${dataUri}") no-repeat center / contain !important;
  vertical-align: -0.125em !important;
}`
      })
      .join('\n')

  return {
    name: 'arcadia-custom-icons',
    enforce: 'pre',
    resolveId(id) {
      if (id === virtualModuleId) return virtualModuleId
    },
    load(id) {
      if (id === virtualModuleId) return generateCss() || '/* no custom icons */'
    },
    configureServer(server) {
      server.watcher.add(iconsDirs)
      server.watcher.on('all', (_event, path) => {
        if (iconsDirs.some((dir) => path.startsWith(dir))) {
          const mod = server.moduleGraph.getModuleById(virtualModuleId)
          if (mod) server.moduleGraph.invalidateModule(mod)
        }
      })
    },
  }
}

// Instance specific assets (git-ignored), the `.example.svg` version shipped in the repository is used when one is missing
const customizableAssets = Object.fromEntries(
  ['logo', 'default_cover', 'default_artist_picture', 'default_user_avatar'].map((name) => {
    const file =
      ['svg', 'png', 'jpg', 'webp'].map((ext) => `${name}.${ext}`).find((file) => existsSync(new URL(`./src/assets/${file}`, import.meta.url))) ??
      `${name}.example.svg`
    return [`@/assets/${name}`, fileURLToPath(new URL(`./src/assets/${file}`, import.meta.url))]
  }),
)

const kiwiDevServer = (): Plugin => ({
  name: 'kiwiirc-dev-server',
  configureServer(server) {
    const kiwiDist = resolve(__dirname, '../kiwiirc/dist')
    if (!existsSync(kiwiDist)) {
      server.middlewares.use('/kiwiirc', (_req, res) => {
        res.setHeader('Content-Type', 'text/html; charset=utf-8')
        res.end(
          '<p style="font-family:system-ui,sans-serif;padding:40px;text-align:center;color:#888;background:#1a1a1a;">' +
            '<strong style="color:#eee;">KiwiIRC Dev Mode:</strong> <code>kiwiirc/dist</code> not found.<br>' +
            'Run <code>npm run kiwi:setup</code> to build & extract KiwiIRC locally.</p>',
        )
      })
      return
    }

    // Live reload workspace config and plugin during development
    const kiwiConfig = existsSync(resolve(__dirname, '../kiwiirc/config.json')) ? 'config.json' : 'config.json.example'

    server.middlewares.use('/kiwiirc', (req, res, next) => {
      if (req.url === '/static/config.json') {
        res.setHeader('Content-Type', 'application/json')
        return res.end(readFileSync(resolve(__dirname, `../kiwiirc/${kiwiConfig}`)))
      }
      if (req.url === '/static/plugins/arcadia-plugin.js') {
        res.setHeader('Content-Type', 'application/javascript')
        return res.end(readFileSync(resolve(__dirname, '../kiwiirc/arcadia-plugin.js')))
      }
      next()
    })

    server.middlewares.use('/kiwiirc', sirv(kiwiDist, { dev: true, single: true }))
  },
})

// https://vite.dev/config/
export default defineConfig({
  plugins: [
    // PrimeVue renders its own elements, ImagePreview passes them the referrerpolicy by hand
    vue({ template: { compilerOptions: { nodeTransforms: [referrerPolicyTransform(referrerAllowedDomains)] } } }),
    vueJsx(),
    kiwiDevServer(),
    customIconsPlugin(),
    primeTrimPlugin(),
    {
      name: 'arcadia-site-name',
      transformIndexHtml: (html) =>
        html.replace(
          '%SITE_NAME%',
          String(configuration.frontend.site_name).replace(/[&<>]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;' })[c]!),
        ),
    },
    {
      // the web server serves the custom front page whenever the file exists
      name: 'arcadia-custom-front-page',
      apply: 'build',
      closeBundle() {
        if (!configuration.frontend.enable_custom_front_page) {
          rmSync(resolve(__dirname, 'dist/home'), { recursive: true, force: true })
        } else if (existsSync(resolve(__dirname, 'dist/home'))) {
          addReferrerPoliciesToDirectory(resolve(__dirname, 'dist/home'), referrerAllowedDomains)
        }
      },
    },
    {
      // same as the Caddyfile: logged out visitors get the custom front page at /
      name: 'arcadia-custom-front-page-dev',
      apply: 'serve',
      configureServer(server) {
        const frontPage = resolve(__dirname, 'public/home/index.html')
        server.middlewares.use((req, res, next) => {
          if (
            !configuration.frontend.enable_custom_front_page ||
            req.url?.split('?')[0] !== '/' ||
            /(^|;\s*)arcadia_logged_in=1(;|$)/.test(req.headers.cookie ?? '') ||
            !existsSync(frontPage)
          ) {
            return next()
          }
          res.setHeader('Content-Type', 'text/html; charset=utf-8')
          res.end(addReferrerPolicies(readFileSync(frontPage, 'utf8'), referrerAllowedDomains))
        })
      },
    },
  ],
  server: {
    proxy: {
      '/api': {
        target: 'http://localhost:8080',
        changeOrigin: true,
      },
      '^/announce/(openapi\\.json|swagger-ui)': {
        target: 'http://localhost:8081',
        changeOrigin: true,
      },
      '/webirc/websocket': {
        target: 'ws://localhost:8097',
        ws: true,
        rewrite: (path) => path.replace(/^\/webirc\/websocket/, ''),
        configure: (proxy) => {
          proxy.on('error', (_err, _req, socket) => {
            // Silently close socket if Ergo is offline to prevent crashing Vite
            if (socket && 'destroyed' in socket && !socket.destroyed) {
              socket.destroy()
            }
          })
        },
      },
    },
  },
  define: {
    __ARCADIA_CONFIG__: JSON.stringify({ ...configuration.frontend, password_reset_enabled: passwordResetEnabled }),
    __PUBLIC_RATING_WEBSITES__: JSON.stringify(publicRatingWebsites),
    __CONTENT_TYPES__: JSON.stringify(contentTypes),
  },
  resolve: {
    alias: {
      ...customizableAssets,
      '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
  },
})
