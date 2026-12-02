import pluginVue from 'eslint-plugin-vue'
import { defineConfigWithVueTs, vueTsConfigs } from '@vue/eslint-config-typescript'
import pluginVitest from '@vitest/eslint-plugin'
import pluginPlaywright from 'eslint-plugin-playwright'
import oxlint from 'eslint-plugin-oxlint'
import skipFormatting from '@vue/eslint-config-prettier/skip-formatting'
import type { AST } from 'vue-eslint-parser'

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
      'vue/component-api-style': ['error', ['script-setup']],
      'vue/block-lang': ['error', { script: { lang: 'ts' } }],
      // Request responses are typed by the generated client, assert only where a type cannot be expressed otherwise
      '@typescript-eslint/consistent-type-assertions': ['error', { assertionStyle: 'never' }],
      'no-restricted-imports': [
        'error',
        {
          paths: [{ name: 'primevue/usetoast', message: 'Use showToast from @/main instead.' }],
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
    name: 'app/shared-helpers',
    rules: {
      'no-restricted-properties': ['error', { property: '$toast', message: 'Use showToast from @/main instead.' }],
      'vue/no-restricted-syntax': [
        'error',
        {
          selector: "VElement > VExpressionContainer > CallExpression[callee.name='timeAgo']",
          message: 'Display dates with the TimeAgo component, the timeAgo helper is for text embedded in other strings.',
        },
      ],
      // Template counterpart of stylelint's color rules, which do not see inline styles and SVG attributes
      'vue/no-restricted-static-attribute': [
        'error',
        {
          key: 'style',
          value:
            '/#[0-9a-f]{3,8}\\b|\\b(rgb|hsl)a?\\(|\\b(color|background(-color)?|border(-color)?)\\s*:\\s*(?!(inherit|transparent|currentcolor|unset|initial|none)\\b)[a-z]+\\s*(;|$)/i',
          message: 'Use a theme token (var(--p-...)) instead of a hardcoded color.',
        },
        {
          key: 'style',
          value: '/\\b(margin(-[a-z]+)?|gap)\\s*:/i',
          message: 'Use primeflex spacing classes (m-*, gap-*) instead of inline margins and gaps.',
        },
        { key: 'fill', value: '/^(?!none$|currentColor$)/', message: 'Use currentColor so the icon follows the theme.' },
        { key: 'stroke', value: '/^(?!none$|currentColor$)/', message: 'Use currentColor so the icon follows the theme.' },
      ],
    },
  },

  {
    name: 'app/fixed-table-layout',
    files: ['**/*.vue'],
    // The torrent table sizes its single column from the row component
    ignores: ['src/components/title_group/TitleGroupTable.vue'],
    plugins: {
      local: {
        rules: {
          // esquery's :has does not traverse Vue template nodes, so the attribute check cannot be a no-restricted-syntax selector
          'fixed-table-layout': {
            create: (context) =>
              context.sourceCode.parserServices.defineTemplateBodyVisitor({
                "VElement[rawName='DataTable']"(node: AST.VElement) {
                  const tableStyle = node.startTag.attributes.find((a): a is AST.VAttribute => !a.directive && a.key.rawName === 'tableStyle')
                  if (!/table-layout:\s*fixed/.test(String(tableStyle?.value?.value))) {
                    context.report({
                      node: node.startTag,
                      message: 'Set tableStyle="table-layout: fixed" and column widths, so the columns do not resize with their content.',
                    })
                  }
                },
              }),
          },
        },
      },
    },
    rules: { 'local/fixed-table-layout': 'error' },
  },

  {
    name: 'app/shared-helpers-implementations',
    files: ['src/main.ts', 'src/components/TimeAgo.vue'],
    rules: { 'no-restricted-properties': 'off', 'vue/no-restricted-syntax': 'off' },
  },

  {
    name: 'app/no-await',
    files: ['src/**/*.{ts,vue}'],
    ignores: ['src/**/__tests__/**'],
    rules: {
      'no-restricted-syntax': [
        'error',
        {
          selector: 'AwaitExpression',
          message: 'Use .then() and .finally() instead of await, so a failed request cannot leave a loading state forever.',
        },
      ],
    },
  },

  {
    // The generated client and the services working around its multipart and file download bugs
    name: 'app/raw-axios-allowed',
    files: ['src/services/api/**'],
    rules: { 'no-restricted-imports': 'off', 'no-restricted-syntax': 'off' },
  },
)
