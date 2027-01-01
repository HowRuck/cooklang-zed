# Cooklang language queries

This directory contains Tree-sitter query files (`.scm`) and language configuration for Cooklang support in Zed.

## Files

| File | Origin | Purpose |
|------|--------|---------|
| `config.toml` | Written for this extension | Language configuration: file extensions (`.cook`, `.menu`), comment syntax, bracket pairs (`{}`, `()`), autoclose behavior |
| `highlights.scm` | Adapted from [cooklang/tree-sitter-cooklang](https://github.com/cooklang/tree-sitter-cooklang/blob/master/queries/highlights.scm) | Syntax highlighting: maps grammar nodes to Zed highlight groups |
| `folds.scm` | Copied from [cooklang/tree-sitter-cooklang](https://github.com/cooklang/tree-sitter-cooklang/blob/master/queries/folds.scm) | Code folding regions (frontmatter, block comments) |
| `injections.scm` | Copied from [cooklang/tree-sitter-cooklang](https://github.com/cooklang/tree-sitter-cooklang/blob/master/queries/injections.scm) | Injects YAML language into frontmatter blocks for nested highlighting |
| `tasks.json` | Written for this extension | Task runner integration: `cook server`, CLI commands, API endpoint queries |

## Why `highlights.scm` is adapted

The upstream `highlights.scm` uses standard Tree-sitter capture names designed for Neovim and other editors. Zed uses its own highlight group conventions that map to theme colors. Only two changes were needed:

| Upstream capture | Zed capture | Reason |
|-----------------|-------------|--------|
| `@constant` | `@variable` | Zed themes style `@variable` for identifiers; `@constant` is reserved for true constants |
| `@tag` | `@title` | Zed uses `@title` for heading-like elements (sections in Cooklang) |

All other captures (`@string`, `@keyword`, `@number`, `@type`, `@operator`, `@comment`, `@punctuation.*`) are identical to upstream.

Additional improvements over upstream:

- Scoped bracket highlighting: `(` `)` within `preparation` nodes, `{` `}` within `quantity` nodes (upstream uses global matches).
- Scoped `---` delimiter highlighting within `frontmatter` nodes (upstream uses global match).
- Added `{` `}` bracket highlighting for quantities (not in upstream).

## Grammar source

The Tree-sitter grammar comes from the official Cooklang organization:

- Repository: [`cooklang/tree-sitter-cooklang`](https://github.com/cooklang/tree-sitter-cooklang)
- Pinned commit: `e156545d31b807ebd765f60f17eab968c94e2964`

Zed fetches and compiles this grammar to WebAssembly (WASM) automatically. The `.scm` query files in this directory are loaded alongside the compiled grammar.
