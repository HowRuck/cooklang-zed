# Examples

Sample Cooklang files for testing the extension and learning the syntax.

| File                   | Demonstrates                                                        |
| ---------------------- | ------------------------------------------------------------------- |
| `pancakes.cook`        | Basic recipe, plus `--` line and `[- ... -]` block comments         |
| `carbonara.cook`       | Sections (`= `), recipe notes (`> `), multi-step preparation        |
| `stir-fry.cook`        | Ingredient preparation notes (`(diced)`), anonymous cookware (`{}`) |
| `berry-pancakes.cook`  | Recipe references inside a recipe (`@./pancakes{2}`, scaled)        |
| `weekly-menu.menu`     | Menu files: recipe references and dated sections (`= Monday (2027-01-04)`) |
| `config/pantry.conf`   | Pantry inventory (TOML): sections, quantities, expiry, low stock    |
| `config/aisle.conf`    | Shopping-list aisles: categories and ingredient synonyms (`\|`)     |

## Pantry

`config/pantry.conf` is auto-discovered by `cook` (local `config/` dir first,
then `~/.config/cook/`). It is TOML: each table is a storage location, and
items are either a simple quantity string or an inline table with `quantity`,
`bought`, `expire` (DD.MM.YYYY) and `low` (low-stock threshold) attributes.
Keys with spaces must be quoted.

Stock matching is *unit-strict*: a recipe that asks for `125%g` flour isn't
covered by a pantry entry in `kg`. `cook` warns about the mismatch. The
example quantities therefore use the same units as the recipes; `sea salt`
(`pinch`) and `butter` (`knob`) intentionally mismatch to show the warning.
`stir-fry.cook` uses spoon/cup units (tbsp, tsp, cups) against the metric
pantry, so its shopping list shows several more mismatch warnings. The same
rule applies.

Try from this directory:

```sh
cook pantry list                  # all items by section
cook pantry expiring              # expired + expiring within 7 days
cook pantry depleted              # out of stock / below low threshold
cook pantry recipes               # recipes fully cookable from stock
cook pantry recipes --partial     # + recipes missing a few ingredients
cook shopping-list pancakes.cook  # only what isn't already in stock
```

## References and dated menus

`berry-pancakes.cook` references another recipe with `@./pancakes{2}`. The
scale factor multiplies the referenced recipe (its `servings: 2` becomes 4).
References expand when building shopping lists, so the pancakes ingredients
merge into the list (and are deducted against the pantry):

```sh
cook shopping-list berry-pancakes.cook
```

`weekly-menu.menu` uses dated sections, for example `= Monday (2027-01-04)`.
The first `YYYY-MM-DD` in the section name is the day. `cook shopping-list`
can narrow a menu to a date range:

```sh
cook shopping-list weekly-menu.menu                        # whole week
cook shopping-list weekly-menu.menu --from 2027-01-04 --to 2027-01-06   # Mon-Wed only
cook shopping-list weekly-menu.menu --from today           # from today on
```

## Aisles

`config/aisle.conf` groups ingredients into shopping-list categories. Format:
`[category]` headers, one ingredient per line, synonyms separated by `|` (the
first name is the one shown in lists), `//` comments. Lookup is
case-insensitive and each name may appear only once in the file. The Language
Server Protocol (LSP) server loads it too (workspace `config/` dir or root)
and offers its names and synonyms in `@` completion.

```sh
cook shopping-list pancakes.cook  # list grouped by aisle category
```

## Images

The `.png` files demonstrate the [Cooklang picture conventions](https://github.com/cooklang/spec/blob/main/conventions.md#adding-pictures), which tools like the `cook server` web interface use:

| File            | Convention                                                          |
| --------------- | ------------------------------------------------------------------- |
| `pancakes.png`  | Recipe picture: same name as the recipe file, supported extension    |
| `carbonara.png` | Recipe picture (matching is case-sensitive)                         |
| `stir-fry.png`  | Recipe picture                                                      |
| `stir-fry.1.png`| Step picture: recipe name + step number (1-based) before extension  |
| `folder.png`    | Folder picture: a file named `folder` gives the directory an icon    |

These are generated placeholders. Replace them with real photos, and keep the
exact filenames. Supported extensions: `.jpg`, `.jpeg`, `.png`, `.webp`, and
`.heic`.

## Usage

Open any `.cook` file in Zed with this extension installed to see syntax highlighting, snippets, and LSP features in action.

To try the `cook` commands, open the command palette and run `task: spawn` to see the available Cooklang tasks. Run `cook: Start server` to browse the recipes with their pictures in the web interface.
