// Colors must come from the PrimeVue theme tokens (see main.ts), not be hardcoded
export default {
  // public/home is a standalone static page without the PrimeVue theme
  ignoreFiles: ['dist/**', 'coverage/**', 'public/home/**'],
  overrides: [{ files: ['**/*.vue'], customSyntax: 'postcss-html' }],
  rules: {
    'color-named': 'never',
    'color-no-hex': true,
    'function-disallowed-list': ['rgb', 'rgba', 'hsl', 'hsla'],
  },
}
