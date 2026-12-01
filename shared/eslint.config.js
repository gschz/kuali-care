// @ts-check

import path from 'node:path'
import { tanstackConfig } from '@tanstack/eslint-config'
import { createTypeScriptImportResolver } from 'eslint-import-resolver-typescript'

/**
 * @param {object} [options]
 * @param {string} [options.tsconfigRootDir]
 * @returns {import('eslint').Linter.Config[]}
 */
export function createSharedConfig({
  tsconfigRootDir = import.meta.dirname,
} = {}) {
  return [
    ...tanstackConfig,
    {
      name: 'kuali/shared',
      settings: {
        'import-x/resolver-next': [
          createTypeScriptImportResolver({
            project: path.resolve(tsconfigRootDir, 'tsconfig.json'),
            bun: true,
          }),
        ],
      },
      rules: {
        '@typescript-eslint/no-explicit-any': 'error',
        '@typescript-eslint/consistent-type-imports': [
          'error',
          { fixStyle: 'inline-type-imports' },
        ],
        '@typescript-eslint/no-import-type-side-effects': 'error',
        '@typescript-eslint/no-non-null-assertion': 'error',
        '@typescript-eslint/prefer-nullish-coalescing': 'error',
        '@typescript-eslint/prefer-optional-chain': 'error',
        '@typescript-eslint/no-shadow': 'error',
        '@typescript-eslint/no-unused-vars': 'off',

        'import/no-cycle': 'error',
        'import/no-self-import': 'error',
        'import/no-duplicates': 'error',
        'import/no-unresolved': 'error',

        eqeqeq: ['error', 'always', { null: 'ignore' }],
        'no-console': 'warn',
        'no-debugger': 'error',
      },
    },
    {
      name: 'kuali/ignores',
      ignores: [
        '**/dist',
        '**/node_modules',
        '**/src-tauri',
        '**/eslint.config.js',
        '**/prettier.config.js',
        '**/routeTree.gen.ts',
        '**/*.d.ts',
      ],
    },
  ]
}

export default createSharedConfig()
