<template>
  <PageProgressBar />
  <div v-if="appLoadingFailed" class="app-loading-failed">
    <p>{{ t('general.site_loading_failed') }}</p>
    <Button :label="t('general.retry')" icon="pi pi-refresh" size="small" @click="getAppReady(true)" />
  </div>
  <div id="app-container" v-else-if="isAppReady">
    <Toast position="top-right" group="tr" :pt="toastPt" @mouse-enter="stopToastTimer" @mouse-leave="startToastTimer" />
    <div class="navbars-container" v-if="isRouteProtected(route.path) && !route.meta.hideNavigation">
      <TopBar />
      <!-- on mobile, the menu and the search bars are in the drawer of MobileNavMenu.vue -->
      <MenuBar class="hidden md:flex" />
      <SearchBars class="hidden md:flex" />
    </div>
    <div id="view-container">
      <router-view></router-view>
    </div>
    <NotificationToasts />
    <ConfirmDialog />
    <FooterBar />
  </div>
</template>

<script setup lang="ts">
import { config } from '@/config'
import { useRouter } from 'vue-router'
import MenuBar from './components/MenuBar.vue'
import TopBar from './components/TopBar.vue'
import SearchBars from './components/SearchBars.vue'
import NotificationToasts from './components/NotificationToasts.vue'
import { Button, ConfirmDialog, Toast, type ToastPassThroughOptions } from 'primevue'
import { useUserStore } from './stores/user'
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, type RouteLocationNormalizedLoadedGeneric } from 'vue-router'
import FooterBar from './components/FooterBar.vue'
import PageProgressBar from './components/PageProgressBar.vue'
import { hasLoggedInCookie, isRouteProtected, loginLocation, setLoggedInCookie } from './services/helpers'
import { getMe, getPublicArcadiaSettings } from './services/api-schema'
import { usePublicArcadiaSettingsStore } from './stores/publicArcadiaSettings'
import { startNotificationPolling } from './services/notificationPolling'
import { startToastTimer, stopToastTimer } from './main'

// enable dark mode by default
document.documentElement.classList.add('dark-theme')

const { t } = useI18n()

const isAppReady = ref(false)
const appLoadingFailed = ref(false)

// Feeds each timed toast's duration to its progress bar. `instance` is the
// ToastMessage.
const toastPt: ToastPassThroughOptions = {
  message: ({ instance }) => ({
    class: { 'toast-timed': instance.message.duration },
    style: { '--toast-duration': `${instance.message.duration}ms` },
  }),
}
const route = useRoute()
const router = useRouter()
const siteName = config.site_name

const TWO_FACTOR_AUTHENTICATION_SETUP_PATH = '/two-factor-authentication-setup'
// the site can only be used once two factor authentication is enabled when it is required
const isTwoFactorAuthenticationSetupNeeded = (to: RouteLocationNormalizedLoadedGeneric) =>
  isRouteProtected(to.path) &&
  to.name !== 'TwoFactorAuthenticationSetup' &&
  usePublicArcadiaSettingsStore().two_factor_authentication_required &&
  !useUserStore().two_factor_authentication_enabled

router.beforeEach((to, from, next) => {
  const ready = ['/login', '/confirm-email'].includes(from.path) && isRouteProtected(to.path) ? getAppReady(true) : Promise.resolve()
  return ready.then(() => {
    if (isTwoFactorAuthenticationSetupNeeded(to)) {
      return next({ path: TWO_FACTOR_AUTHENTICATION_SETUP_PATH, query: { redirect: to.fullPath } })
    }
    if (to.meta.dynamicDocumentTitle) {
      /*
        The View for this route handles it's own
        document title because it's dynamic.
      */
      return next()
    }

    /*
      Favour a custom document title if is defined, otherwise,
      fall back to use the route name at least.
    */
    document.title = `${to.meta.documentTitle || to.name} - ${siteName}`

    return next()
  })
})

/*
  The pages reachable without being signed in can't use the css sheets nor the custom js of
  the public arcadia settings, since both are tied to a signed in user. They are styled by
  these two optional files instead.
*/
const UNAUTHENTICATED_CSS = '/custom_unauth.css'
const UNAUTHENTICATED_JS = '/custom_unauth.js'

const loadUnauthenticatedAssets = () => {
  const head = document.getElementsByTagName('head')[0]

  if (!document.getElementById('arcadia-unauth-css')) {
    const style = document.createElement('link')
    style.id = 'arcadia-unauth-css'
    style.href = UNAUTHENTICATED_CSS
    style.type = 'text/css'
    style.rel = 'stylesheet'
    head.append(style)
  }

  if (!document.getElementById('arcadia-unauth-js')) {
    const script = document.createElement('script')
    script.id = 'arcadia-unauth-js'
    script.src = UNAUTHENTICATED_JS
    head.append(script)
  }
}

router.afterEach((to) => {
  if (!isRouteProtected(to.path)) {
    loadUnauthenticatedAssets()
    appLoadingFailed.value = false
    isAppReady.value = true
  }
})

const getAppReady = async (forceGetUser: boolean = false) => {
  const token = localStorage.getItem('arcadia_token')

  if (isRouteProtected(route.path) || forceGetUser) {
    if (token) {
      // refresh user on page reload or fetch user after registration
      return Promise.all([getMe(), getPublicArcadiaSettings()])
        .then(([profile, publicArcadiaSettings]) => {
          localStorage.setItem('arcadia_user', JSON.stringify(profile.user))
          const userStore = useUserStore()
          userStore.setUser(profile.user)
          // refresh public arcadia settings
          usePublicArcadiaSettingsStore().setSettings(publicArcadiaSettings)
          // load custom css sheet
          const head = document.getElementsByTagName('head')[0]
          let style = document.querySelector<HTMLLinkElement>('link#arcadia-custom-css')
          if (!style) {
            style = document.createElement('link')
            style.id = 'arcadia-custom-css'
            style.type = 'text/css'
            style.rel = 'stylesheet'
            head.append(style)
          }
          style.href = `${config.api_base_url}/api/css/${profile.user.css_sheet_name}.css`
          // inject custom JS configured by arcadia_settings
          if (publicArcadiaSettings.custom_js_code && !document.getElementById('arcadia-custom-js')) {
            const script = document.createElement('script')
            script.id = 'arcadia-custom-js'
            script.textContent = publicArcadiaSettings.custom_js_code
            head.append(script)
          }

          // on a page load, the navigation guard runs before the user and settings are fetched
          if (isTwoFactorAuthenticationSetupNeeded(route)) {
            router.replace({ path: TWO_FACTOR_AUTHENTICATION_SETUP_PATH, query: { redirect: route.fullPath } })
          }

          return setLoggedInCookie(true).then(() => {
            appLoadingFailed.value = false
            isAppReady.value = true
            startNotificationPolling()
          })
        })
        .catch(() => {
          // the api client signs the user out itself when the token is invalid: the token is kept
          // here, as the server can also be unreachable or failing
          appLoadingFailed.value = true
        })
    } else {
      // no token is present
      // the web server serves the custom front page at / once the cookie is gone. If it was already gone
      // and the app was still served at /, there is no front page to show
      if (config.enable_custom_front_page && (window.location.pathname !== '/' || hasLoggedInCookie())) {
        return setLoggedInCookie(false).then(() => {
          window.location.href = '/'
        })
      } else {
        router.push(loginLocation())
      }
    }
  }
}

router.isReady().then(() => {
  getAppReady()
})
</script>

<style>
/* PrimeVue renders the summary even when empty, and the text gap then pushes
   the detail below the icon. */
.p-toast-summary:empty {
  display: none;
}
/* Time left before a timed toast closes. Hovering restarts the timer, so the
   bar resets too. */
.p-toast-message.toast-timed {
  position: relative;
  overflow: hidden;
}
.p-toast-message.toast-timed::after {
  content: '';
  position: absolute;
  left: 0;
  bottom: 0;
  width: 100%;
  height: 3px;
  background: currentColor;
  opacity: 0.5;
  transform-origin: left;
  animation: toast-duration var(--toast-duration) linear forwards;
}
.p-toast-message.toast-timed:hover::after {
  animation: none;
}
@keyframes toast-duration {
  to {
    transform: scaleX(0);
  }
}
.app-loading-failed {
  padding: 2rem;
  text-align: center;
}
.navbars-container {
  width: 100%;
}
/* .menu-bar and .search-bars are the roots of MenuBar.vue and SearchBars.vue, spaced here only in the navbars
   (SearchBars.vue is also in the mobile drawer) */
.menu-bar {
  margin-top: 0.5rem;
}
.search-bars {
  margin-top: 0.5rem;
  margin-bottom: 1rem;
}
@media (width < 768px) {
  .navbars-container {
    margin-bottom: 1rem;
  }
}
#footer {
  margin-top: auto;
  width: 100%;
}
</style>
