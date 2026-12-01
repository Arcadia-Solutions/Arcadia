import pluginVue from 'eslint-plugin-vue'
import { defineConfigWithVueTs, vueTsConfigs } from '@vue/eslint-config-typescript'
import pluginVitest from '@vitest/eslint-plugin'
import pluginPlaywright from 'eslint-plugin-playwright'
import oxlint from 'eslint-plugin-oxlint'
import skipFormatting from '@vue/eslint-config-prettier/skip-formatting'

// To allow more languages other than `ts` in `.vue` files, uncomment the following lines:
// import { configureVueProject } from '@vue/eslint-config-typescript'
// configureVueProject({ scriptLangs: ['ts', 'tsx'] })
// More info at https://github.com/vuejs/eslint-config-typescript/#advanced-setup

export default defineConfigWithVueTs(
  {
    name: 'app/files-to-lint',
    files: ['**/*.{ts,mts,tsx,vue}'],
  },

  {
    name: 'app/files-to-ignore',
    ignores: ['**/dist/**', '**/dist-ssr/**', '**/coverage/**', 'src/services/api-schema/**'],
  },

  pluginVue.configs['flat/essential'],
  vueTsConfigs.recommended,

  {
    ...pluginVitest.configs.recommended,
    files: ['src/**/__tests__/*'],
  },

  {
    ...pluginPlaywright.configs['flat/recommended'],
    files: ['e2e/**/*.{test,spec}.{js,ts,jsx,tsx}'],
  },
  ...oxlint.configs['flat/recommended'],
  skipFormatting,

  {
    rules: {
      'vue/no-reserved-component-names': 'off',
      // Only the router components are registered globally, everything else must be imported.
      'vue/no-undef-components': ['error', { ignorePatterns: ['^Router(Link|View)$', '^router-(link|view)$'] }],
      'no-restricted-imports': [
        'error',
        {
          patterns: [
            {
              regex: '(^|/)services/api/api(\\.ts)?$',
              message: 'Call the generated function from @/services/api-schema instead of the raw axios instance.',
            },
          ],
        },
      ],
    },
  },

  {
    // The generated client and the services working around its multipart and file download bugs
    name: 'app/raw-axios-allowed',
    files: ['src/services/api/**'],
    rules: { 'no-restricted-imports': 'off' },
  },
)
