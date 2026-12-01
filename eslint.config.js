// @ts-check

import { createSharedConfig } from '@kuali/shared/eslint'

export default [
  ...createSharedConfig({ tsconfigRootDir: import.meta.dirname }),
  {
    name: 'kuali/root-parser',
    files: ['**/*.ts', '**/*.tsx'],
    languageOptions: {
      parserOptions: {
        project: ['./tsconfig.json', './tsconfig.node.json'],
      },
    },
  },
  {
    name: 'kuali/root-ignores',
    ignores: ['src-tauri/**', 'web/**', 'api/**', 'shared/**', 'scripts/**'],
  },
]
