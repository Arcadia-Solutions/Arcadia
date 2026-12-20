// Colors must come from the PrimeVue theme tokens (see main.ts), not be hardcoded
export default {
  // public/home is a standalone static page without the PrimeVue theme
  ignoreFiles: ['dist/**', 'coverage/**', 'public/home/**'],
  overrides: [{ files: ['**/*.vue'], customSyntax: 'postcss-html' }],
  rules: {
    'color-named': 'never',
    'color-no-hex': true,
    'function-disallowed-list': ['rgb', 'rgba', 'hsl', 'hsla'],
    // margins and gaps follow the primeflex spacing scale (m-1..m-6, gap-1..gap-6)
    'declaration-property-value-allowed-list': {
      '/^margin/': ['/^(0|auto|-?(0\\.25|0\\.5|1|1\\.5|2|3)rem)( (0|auto|-?(0\\.25|0\\.5|1|1\\.5|2|3)rem)){0,3}$/'],
      '/gap$/': ['/^(0|(0\\.25|0\\.5|1|1\\.5|2|3)rem)( (0|(0\\.25|0\\.5|1|1\\.5|2|3)rem))?$/'],
    },
    // font sizes in rem follow the user's browser font size
    'declaration-property-unit-disallowed-list': { 'font-size': ['px'] },
    // media queries use the range syntax and the primeflex breakpoints (sm, md, lg, xl)
    'media-feature-range-notation': 'context',
    'media-feature-name-value-allowed-list': { width: ['576px', '768px', '992px', '1200px'] },
  },
}
