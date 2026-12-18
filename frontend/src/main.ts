import { createApp, toRaw } from 'vue'
import App from './App.vue'
import { referrerPolicy } from './services/helpers'
import PrimeVue from 'primevue/config'
import 'primeicons/primeicons.css'
import 'virtual:custom-icons.css'
import 'primeflex/primeflex.css'
import Aura from '@primeuix/themes/aura'
import { createPinia } from 'pinia'
import router from './router'
import './assets/main.css'
import Tooltip from 'primevue/tooltip'
import { scrollShadows } from './directives/scrollShadows'
import DataTable from 'primevue/datatable'
import ToastService from 'primevue/toastservice'
import ConfirmationService from 'primevue/confirmationservice'
import type { ToastMessageOptions } from 'primevue/toast'
import { definePreset } from '@primeuix/themes'
import { createI18n } from 'vue-i18n'
import en from './i18n/en.json'
import fr from './i18n/fr.json'

const app = createApp(App)
// called by the referrerpolicy bindings the templates get at build time (vite-plugins/referrer-policy.ts)
app.config.globalProperties.$referrerPolicy = referrerPolicy

const CustomThemePreset = definePreset(Aura, {
  semantic: {
    // Aura's dark scheme uses 400 as the primary color, 300 on hover and 200 when active
    primary: {
      50: '#eefcf6',
      100: '#d8f8eb',
      200: '#b6f1d9',
      300: '#8be9c2',
      400: '#5fe1ab',
      500: '#29d68e',
      600: '#21b074',
      700: '#22875d',
      800: '#1b6a49',
      900: '#15563b',
      950: '#0c3122',
    },
    colorScheme: {
      dark: {
        // 800 is the page background and 900 the container/content background
        surface: {
          0: '#ffffff',
          50: '{neutral.50}',
          100: '{neutral.100}',
          200: '{neutral.200}',
          300: '{neutral.300}',
          400: '{neutral.400}',
          500: '{neutral.500}',
          600: '{neutral.600}',
          700: '#3f3f3f',
          800: '#2f2f2f',
          900: '#1d1d1d',
          950: '#121212',
        },
        // Aura's default zinc 900, kept so accordions, tabs, tables... stay distinct from the 900 containers inside them
        content: {
          background: '{zinc.900}',
        },
        // Aura's dialogs are 900 like the containers they hold, 800 keeps those visible
        overlay: {
          modal: {
            background: '{surface.800}',
          },
        },
      },
    },
  },
  components: {
    button: {
      colorScheme: {
        dark: {
          root: {
            // Aura's secondary buttons are 800 like the page background, shifted one step lighter to stand out from it
            secondary: {
              background: '{surface.700}',
              hoverBackground: '{surface.600}',
              activeBackground: '{surface.500}',
              borderColor: '{surface.700}',
              hoverBorderColor: '{surface.600}',
              activeBorderColor: '{surface.500}',
            },
          },
        },
      },
    },
  },
})
const i18n = createI18n({
  locale: 'en',
  fallbackLocale: 'en', // Fallback if a translation is missing
  messages: {
    en,
    fr,
  },
})

app.use(createPinia())
app.use(PrimeVue, {
  theme: {
    preset: CustomThemePreset,
    options: {
      darkModeSelector: '.dark-theme',
    },
  },
})
app.use(router)
app.use(i18n)
app.use(ToastService)
app.use(ConfirmationService)
app.directive('tooltip', Tooltip)
app.directive('scroll-shadows', scrollShadows)

// clicking a column that isn't the sorted one sorts it descending first, on every table.
// DataTable only takes this as a per-table prop, so the default of its base component's prop is changed instead
Reflect.get(DataTable, 'extends').props.defaultSortOrder.default = -1

// PrimeVue can only pause its life timer on hover, not restart it, so timed
// toasts close through our own timer instead (`duration`, not `life`). The
// Toast in App.vue restarts it on hover and draws the progress bar.
type TimedToast = ToastMessageOptions & { duration?: number }
const toastTimers = new Map<TimedToast, ReturnType<typeof setTimeout>>()

// Also the <Toast> mouseleave handler, hence the event shape.
export function startToastTimer({ message }: { message: TimedToast }): void {
  message = toRaw(message)
  stopToastTimer({ message })
  if (!message.duration) return
  toastTimers.set(
    message,
    setTimeout(() => {
      toastTimers.delete(message)
      app.config.globalProperties.$toast.remove(message)
    }, message.duration),
  )
}

export function stopToastTimer({ message }: { message: TimedToast }): void {
  clearTimeout(toastTimers.get(toRaw(message)))
}

export function showToast(title: string, detail: string, severity: string, life?: number, closable: boolean = true, group: string = 'tr'): void {
  const message: TimedToast = { severity, summary: title, detail, duration: life, closable, group }
  app.config.globalProperties.$toast.add(message)
  startToastTimer({ message })
}

export function removeToastGroup(group: string): void {
  app.config.globalProperties.$toast.removeGroup(group)
}

export { i18n }

app.mount('#app')
