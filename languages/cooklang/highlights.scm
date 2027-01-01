; Cooklang syntax highlighting queries for Zed
; Grammar: https://github.com/swonky/tree-sitter-cooklang
; Adapted from the grammar's own queries/highlights.scm, using Zed capture names.

; Comments (line: `--`, inline block: `[- ... -]`)
(comment) @comment
(comment_line) @comment

; Frontmatter
(metadata_start) @punctuation.delimiter
(metadata_end) @punctuation.delimiter
(metadata_content) @string

; Sections (the heading node includes its `=` prefix; capture the name only)
(heading name: (text) @title)

; Recipe notes (the note node spans a trailing newline; capture the text only)
(note (text) @string.special)

; Ingredients, cookware, timers
(ingredient name: (identifier) @variable)
(ingredient target: (identifier) @string.special)
(cookware name: (identifier) @variable)
(timer name: (identifier) @variable)

; Amounts
(integer) @number
(decimal) @number
(unit) @type
(string) @string
(scale) @type

; Step and section references
(step_reference) @string.special
(section_reference) @string.special

; Directives and metadata
(directive ">>" @keyword)
(metadata key: (identifier) @property)
(mode key: (identifier) @keyword)

; Element markers
"@" @punctuation.special
"#" @punctuation.special
"~" @punctuation.special
">" @punctuation.special

; Modifiers
["?" "+" "&"] @keyword

; Brackets — both braces are visible tokens in this grammar
["{" "}" "}(" "(" ")" "[" "]"] @punctuation.bracket

; Delimiters
["%" "|" ":" "/" "-"] @punctuation.delimiter
