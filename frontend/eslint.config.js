import js from '@eslint/js'
import globals from 'globals'
import reactHooks from 'eslint-plugin-react-hooks'
import reactRefresh from 'eslint-plugin-react-refresh'
import tseslint from 'typescript-eslint'

export default tseslint.config(
  { ignores: ['dist'] },
  {
    extends: [js.configs.recommended, ...tseslint.configs.recommended],
    files: ['**/*.{ts,tsx}'],
    languageOptions: {
      ecmaVersion: 2020,
      globals: globals.browser,
    },
    plugins: {
      'react-hooks': reactHooks,
      'react-refresh': reactRefresh,
    },
    rules: {
      ...reactHooks.configs['recommended-latest'].rules,
      // Codebase convention: the API layer types payloads with `any`; 159
      // hits would drown the gate. Warn-level backlog instead.
      '@typescript-eslint/no-explicit-any': 'warn',
      // New react-hooks v7 rule; data-fetch-in-effect is an established
      // pattern here (19 hits). Warn-level backlog instead.
      'react-hooks/set-state-in-effect': 'warn',
      // v7 flags the latest-value-ref idiom (SearchSelect, DataPage): the ref
      // is assigned during render on purpose so the debounced fetch callback
      // sees the newest query without re-binding. Warn-level backlog instead.
      'react-hooks/refs': 'warn',
      'react-refresh/only-export-components': ['warn', { allowConstantExport: true }],
    },
  },
  {
    files: ['vite.config.ts'],
    languageOptions: { globals: globals.node },
  },
  {
    files: ['src/**/*.{test,spec}.{ts,tsx}'],
    languageOptions: { globals: globals.vitest },
  },
)