; Inject YAML highlighting into frontmatter
; Grammar: https://github.com/swonky/tree-sitter-cooklang
(frontmatter
  content: (metadata_content) @injection.content
  (#set! injection.language "yaml"))
