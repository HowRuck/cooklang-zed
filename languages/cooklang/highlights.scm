; Cooklang syntax highlighting queries for Zed

; Comments
(comment) @comment
(block_comment) @comment

; Recipe notes (user-facing, distinct from comments)
(recipe_note ">" @punctuation.special)
(recipe_note text: (recipe_note_text) @string)

; Sections
(section_name) @title

; Metadata
(metadata key: (metadata_key) @keyword)
(metadata ":" @punctuation.delimiter)
(metadata value: (metadata_value) @string)

; Frontmatter
(frontmatter "---" @punctuation.delimiter)
(frontmatter_content) @string

; Ingredients
"@" @punctuation.special
(ingredient name: (ingredient_name) @variable)
(ingredient name: (recipe_reference) @string.special)

; Cookware
"#" @punctuation.special
(cookware name: (cookware_name) @variable)

; Timer
"~" @punctuation.special
(timer name: (timer_name) @variable)

; Amounts
(quantity_value) @number
(quantity_unit) @type
(percent_separator) @operator

; Preparations (e.g., "diced" in @tomato{2}(diced))
(preparation "(" @punctuation.bracket)
(preparation ")" @punctuation.bracket)
(preparation content: (preparation_content) @string)

; Quantity opening brace (the closing brace is a hidden external token
; and cannot be captured in a query)
(quantity "{" @punctuation.bracket)
