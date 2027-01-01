# Cooklang for Zed

A [Zed](https://zed.dev) extension that adds support for the [Cooklang](https://cooklang.org) recipe markup language.

## Features

- Syntax highlighting via [tree-sitter-cooklang](https://github.com/swonky/tree-sitter-cooklang)
- Language Server Protocol (LSP) integration via [`cookcli`](https://github.com/cooklang/cookcli) (`cook lsp`)
  - Real-time diagnostics (missing braces, invalid syntax)
  - Auto-completion for ingredients (`@`), cookware (`#`), timers (`~`), and units (`%`)
  - Semantic syntax highlighting
- YAML frontmatter injection support
- Code folding for frontmatter and block comments
- Auto-closing brackets for `{}` and `()`
- Task runner integration: start `cook server`, query API endpoints, and preview recipes from the command palette
- Snippets: 16 built-in snippets for common Cooklang patterns (type prefix + Tab to expand)
- Model Context Protocol (MCP) server: the official [`@cookmd/mcp`](https://github.com/cook-md/cook-mcp) exposes recipe tools to Zed's AI agent (search, parse, scale, shopping lists, pantry, meal planning, reports)

## Prerequisites

The extension automatically downloads and installs everything:

- The `cook` command-line interface (CLI), downloaded from [cooklang/cookcli releases](https://github.com/cooklang/cookcli/releases). Pinned to v0.45.0.
- The `@cookmd/mcp` package, installed via Zed's managed npm and Node.js runtime. Pinned to v0.2.5.

Both versions are pinned in `src/lib.rs` (`COOK_CLI_VERSION` and `COOKMD_VERSION` constants). Update these constants to upgrade. Old versions are cleaned up automatically.

### Known issue: LSP positions after non-ASCII characters

cookcli v0.45.0 bundles `cooklang-language-server` 0.7.2, which ignores LSP position-encoding negotiation. It emits and expects UTF-8 byte offsets but never declares `positionEncoding` in its initialize response, so clients fall back to the spec default of UTF-16 (Zed offers only UTF-16). As a result, every diagnostic, hover, completion, and semantic token after a multibyte character (`é`, `ü`, `ñ`, …) shifts by the byte/character difference. The LSP also reports its own crate version in the editor (for example, "0.7.2"), which is versioned independently from the cookcli binary version.

The upstream crate fixed this in `cooklang-language-server` 0.8.0, but no cookcli release bundles it yet, so bumping `COOK_CLI_VERSION` can't pick up the fix. Until a fixed cookcli release exists, you can build cookcli from source with the dependency bumped and drop the binary into the extension cache. The extension skips its download when the cached binary exists:

```bash
# 1. Use the release source tarball (git clones lack the prebuilt web assets
#    the build script requires)
curl -L -o cook-src.tar.gz https://github.com/cooklang/cookcli/releases/download/v0.45.0/cook-0.45.0-source.tar.gz
tar xzf cook-src.tar.gz && cd cookcli-0.45.0

# 2. Bump the LSP crate and build
sed -i 's/cooklang-language-server = { version = "0.7.2"/cooklang-language-server = { version = "0.8"/' Cargo.toml
cargo build --release

# 3. Install into the extension cache (Linux path; differs on macOS/Windows).
#    Back up the original first; if it is running, mv a new file over it.
cp target/release/cook ~/.local/share/zed/extensions/work/cooklang/cookcli-0.45.0/cook
```

Restart Zed (or the language server) afterwards. The stopgap lives in the `cookcli-0.45.0` cache directory: once `COOK_CLI_VERSION` is bumped, the extension uses a fresh directory and downloads the official binary again, so the stopgap disappears on its own when a fixed cookcli release is pinned.

## Installation

### From Zed extensions (coming soon)

Once published, search for "Cooklang" in Zed's extension marketplace.

### Install the extension manually (development)

1. Clone this repository:

   ```bash
   git clone https://github.com/HowRuck/cooklang-zed.git
   cd cooklang-zed
   ```

2. In Zed, open the command palette (`cmd+shift+p` on macOS or `ctrl+shift+p` on Linux/Windows) and run:

   ```
   extension: install dev extension
   ```

3. Select the `cooklang-zed` directory.

## Usage

Create a new file with a `.cook` extension, or open an existing Cooklang recipe:

```cooklang
---
title: Pancakes
servings: 4
---

= Batter

Mix @flour{200%g}, @milk{300%ml}, @eggs{2} and @sugar{2%tbsp} in a #bowl{}.

Heat #frying pan{} over medium heat and add @butter{1%tbsp}.

Pour the batter and cook for ~{2%minutes} on each side.

> Serve with maple syrup and fresh berries.
```

### Syntax reference

| Element       | Syntax                 | Example                     |
| ------------- | ---------------------- | --------------------------- |
| Ingredient    | `@name{quantity%unit}` | `@flour{200%g}`             |
| Cookware      | `#name{quantity}`      | `#pot{1}`                   |
| Timer         | `~name{quantity%unit}` | `~{10%minutes}`             |
| Preparation   | `(content)`            | `@tomato{2}(diced)`         |
| Comment       | `-- comment`           | `-- This is a comment`      |
| Block comment | `[- comment -]`        | `[- Multi-line\ncomment -]` |
| Section       | `= Section name`       | `= Dry ingredients`         |
| Recipe note   | `> note text`          | `> Serve hot`               |
| Metadata      | `key: value`           | `servings: 4`               |
| Frontmatter   | `---\nyaml\n---`       | See the preceding example   |

### Snippets

Type the prefix and press Tab to expand. Tab stops (`$1`, `$2`, ...) let you jump between placeholders.

| Prefix | Snippet | Expands to |
|--------|---------|------------|
| `fm` | Frontmatter | `---\ntitle: ...\nservings: ...\n---` |
| `ing` | Ingredient | `@name{amount%unit}` |
| `ingn` | Ingredient (no quantity) | `@name` |
| `ingp` | Ingredient with preparation | `@name{amount%unit}(diced)` |
| `cw` | Cookware | `#name{}` |
| `cwq` | Cookware with quantity | `#name{amount}` |
| `timer` | Timer | `~name{10%minutes}` |
| `timern` | Timer (anonymous) | `~{10%minutes}` |
| `sec` | Section | `= Section Name` |
| `note` | Recipe note | `> note text` |
| `meta` | Metadata | `key: value` |
| `cm` | Comment | `// comment` |
| `bcm` | Block comment | `/* comment */` |
| `ref` | Recipe reference | `@Recipe Name{amount%unit}` |
| `recipe` | Full recipe template | Complete recipe skeleton |
| `step` | Step with ingredients | `Mix @ing{...} and @ing{...} in a #bowl{}.` |

### Tasks (command palette)

With a `.cook` file open, press `cmd+shift+p` (macOS) or `ctrl+shift+p` (Linux/Windows), then type `task: spawn` to see all available Cooklang tasks.

#### Server management

| Task                                               | Description                      |
| -------------------------------------------------- | -------------------------------- |
| `cook: Start server`                               | Start `cook server` on port 9080 |
| `cook: Start server and open browser`              | Start server and open the web UI |
| `cook: Start server on port 8080`                  | Start server on a custom port    |
| `cook: Start server on port 8080 and open browser` | Custom port + open browser       |

#### CLI commands

| Task | Command | Description |
|------|---------|-------------|
| `cook: Parse current recipe` | `cook recipe <file>` | Human-readable recipe output |
| `cook: Parse current recipe (JSON)` | `cook recipe --format json <file>` | Recipe as JSON |
| `cook: Scale current recipe x2` | `cook recipe --scale 2 <file>` | Double all quantities |
| `cook: Scale current recipe x0.5` | `cook recipe --scale 0.5 <file>` | Halve all quantities |
| `cook: Shopping list from current recipe` | `cook shopping-list <file>` | Generate shopping list |
| `cook: Search recipes (uses selection)` | `cook search <text>` | Search recipes by keyword |
| `cook: Validate all recipes (doctor)` | `cook doctor validate <dir>` | Check all recipes for issues |
| `cook: Seed sample recipes` | `cook seed <dir>` | Create example recipes |
| `cook: List pantry items` | `cook pantry list` | Show pantry inventory |
| `cook: Import recipe from URL (uses clipboard)` | `cook import <url>` | Import from Schema.org markup |

#### API endpoints (requires server running)

| Task                                        | Endpoint                         | Description                   |
| ------------------------------------------- | -------------------------------- | ----------------------------- |
| `cook: API - List all recipes`              | `GET /api/recipes`               | Recipe directory tree         |
| `cook: API - Get current recipe (JSON)`     | `GET /api/recipes/{path}`        | Parsed recipe as JSON         |
| `cook: API - Get current recipe (raw text)` | `GET /api/recipes/raw/{path}`    | Raw `.cook` file contents     |
| `cook: API - Search recipes (uses selection)` | `GET /api/search?q=...`        | Search using selected text    |
| `cook: API - Server stats`                  | `GET /api/stats`                 | Server statistics             |
| `cook: API - List menus`                    | `GET /api/menus`                 | Available menus               |
| `cook: API - Shopping list items`           | `GET /api/shopping_list/items`   | Current shopping list         |
| `cook: API - Shopping list (checked items)` | `GET /api/shopping_list/checked` | Checked off items             |
| `cook: API - Pantry contents`               | `GET /api/pantry`                | Pantry inventory              |
| `cook: API - Pantry expiring items`         | `GET /api/pantry/expiring`       | Items nearing expiration      |
| `cook: API - Pantry depleted items`         | `GET /api/pantry/depleted`       | Out-of-stock items            |
| `cook: API - Reload recipes from disk`      | `POST /api/reload`               | Force re-read of recipe files |
| `cook: API - Sync status`                   | `GET /api/sync/status`           | Cook Cloud sync status        |

#### Browser

| Task                             | Description                                        |
| -------------------------------- | -------------------------------------------------- |
| `cook: Open web UI in browser`   | Open `http://localhost:9080/`                      |
| `cook: Open API docs in browser` | Open `http://localhost:9080/api-docs` (Swagger UI) |

### MCP server (AI agent integration)

The extension integrates the official [`@cookmd/mcp`](https://github.com/cook-md/cook-mcp) server, maintained by the Cooklang team. It exposes recipe tools to Zed's AI agent panel. Once enabled, you can ask the agent things like:

- "What recipes do I have with chicken?"
- "Scale the pancake recipe for 8 people"
- "Generate a shopping list for pasta and garlic bread"
- "Plan meals for this week"
- "What can I cook with what's in my pantry?"
- "Validate all my recipes"

#### Installation

The MCP server installs automatically using Zed's managed Node.js runtime and npm. Enable it in Zed's context server settings:

```json
{
  "context_servers": {
    "cookmd-mcp": {
      "enabled": true
    }
  }
}
```

Or search for "Cook MCP Server" in Zed's settings UI under context servers.

#### Capabilities

The official server provides tools for:

- Recipes: read, write, search, validate, scale `.cook` files
- Meal planning: create and edit `.menu` meal plans
- Shopping lists: grouped by aisle, pantry-aware
- Pantry tracking: stock levels, expiry dates, "what can I cook?"
- Reports: Jinja template rendering
- Import: from URLs, photos, social links (some features need Cook Basic/Pro)
- Nutrition: analysis and goals (needs Cook Basic/Pro)

### Agent skills (cooklang-skills)

The [cooklang-skills](https://github.com/cooklang/cooklang-skills) plugin provides 14 step-by-step guides that AI agents follow for working with recipes. Install them with a task:

| Task | What it does |
|------|-------------|
| `cook: Install agent skills (npx skills add)` | Installs via `npx skills add cooklang/cooklang-skills` |
| `cook: Install agent skills (git clone to .agents/skills)` | Downloads and copies skills to `.agents/skills/` |

#### The 14 skills

| Skill | Use it for |
|-------|------------|
| `cooklang-editing` | Write or edit `.cook` files |
| `cooklang-validation` | Check recipes for errors and broken references |
| `metadata` | Add or fix YAML frontmatter |
| `recipe-import` | Import recipes from URLs, photos, or text |
| `recipe-search` | Find recipes by ingredient, tag, or phrase |
| `scale-recipe` | Adjust servings up or down |
| `export-recipe` | Convert to Markdown, JSON, HTML, etc. |
| `organize-collection` | Folder layout and library audits |
| `meal-planning` | Build `.menu` meal plans |
| `shopping-list` | Shopping lists grouped by aisle |
| `pantry` | Track stock, expiry, and low items |
| `report-authoring` | Custom Jinja reports |
| `nutrition-goals` | Set and track nutrition targets |
| `nutrition-reports` | Generate nutrition analysis |

## Development

### Project structure

```
cooklang-zed/
├── extension.toml              # Extension manifest
├── Cargo.toml                  # Rust project configuration
├── src/
│   └── lib.rs                  # Extension entry point (LSP + MCP + download)
├── snippets/
│   └── cooklang.json           # Code snippets (16 snippets)
├── languages/
│   └── cooklang/
│       ├── config.toml         # Language configuration
│       ├── highlights.scm      # Syntax highlighting queries
│       ├── folds.scm           # Code folding queries
│       ├── injections.scm      # Language injection queries
│       └── tasks.json          # Task runner integration (cook server + API + CLI)
└── README.md
```

### Building

```bash
# Build the extension (WebAssembly)
cargo build --release --target wasm32-wasip2
```

### Testing

1. Install the extension in development mode (see the preceding section).
2. Open a `.cook` file.
3. Check that syntax highlighting works.
4. Check that LSP features (completions, diagnostics) are active.
5. Run `task: spawn` from the command palette to see Cooklang tasks.
6. Enable the Cook MCP Server in settings, then ask the AI agent about recipes.

## License

[MIT](LICENSE)

## Links

- [Cooklang Specification](https://cooklang.org/docs/spec/)
- [CookCLI Documentation](https://cooklang.org/cli/)
- [CookCLI Server API Reference](https://cooklang.org/cli/commands/api/)
- [Cooklang Skills (agent plugin)](https://github.com/cooklang/cooklang-skills)
- [Cook MCP Server](https://github.com/cook-md/cook-mcp)
- [Tree-sitter Cooklang Grammar](https://github.com/swonky/tree-sitter-cooklang)
- [Zed Extension Documentation](https://zed.dev/docs/extensions)
