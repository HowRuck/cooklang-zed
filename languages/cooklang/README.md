# Cooklang language queries

This directory contains Tree-sitter query files (`.scm`) and language configuration for Cooklang support in Zed.

## Files

| File | Origin | Purpose |
|------|--------|---------|
| `config.toml` | Written for this extension | Language configuration: file extensions (`.cook`, `.menu`), comment syntax (`--` line, `[- ... -]` inline block), bracket pairs (`{}`, `()`, `[]`), autoclose behavior |
| `highlights.scm` | Adapted from [swonky/tree-sitter-cooklang](https://github.com/swonky/tree-sitter-cooklang/blob/main/queries/highlights.scm) | Syntax highlighting: maps grammar nodes to Zed highlight groups |
| `folds.scm` | Written for this extension | Code folding regions (frontmatter, sections) |
| `injections.scm` | Written for this extension | Injects YAML language into frontmatter content for nested highlighting |
| `tasks.json` | Written for this extension | Task runner integration: `cook server`, CLI commands, API endpoint queries |

## Grammar source

- Repository: [`swonky/tree-sitter-cooklang`](https://github.com/swonky/tree-sitter-cooklang)
- Pinned commit: `c261245bd206a2cfd541a13b927ea38fe2828c86`

Zed fetches and compiles this grammar to WebAssembly (WASM) automatically. The `.scm` query files in this directory are loaded alongside the compiled grammar.

This grammar was chosen over the official `cooklang/tree-sitter-cooklang` because it exposes the quantity closing brace `}` as a visible token. The official grammar consumes the brace through a hidden external-scanner token (`_quantity_close`), so you can't capture it in a query. This grammar also provides a richer node taxonomy (integer, decimal, and fractional quantities, units, step and section references, and directives).

> [!NOTE]
> This is a small, unaffiliated, single-maintainer project. If it becomes unmaintained, switching grammars requires rewriting the query files against the other grammar's node names.

## Why `highlights.scm` is adapted

The upstream `highlights.scm` uses Neovim capture names (`@markup.heading`, `@nospell`, `@keyword.modifier`, ...) that Zed doesn't recognize. The adaptation maps the same nodes to Zed capture names (`@title`, `@comment`, `@keyword`, ...).

Unlike the previous grammar, both the opening `{` and closing `}` braces are captured as `@punctuation.bracket`, so quantity braces highlight consistently across ingredients, cookware, and timers.
