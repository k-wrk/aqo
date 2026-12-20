; Comments
(line_comment) @comment

; Keywords
[
  "import"
  "extern"
  "test"
  "fn"
  "struct"
  "union"
  "let"
  "if"
  "else"
  "for"
  "in"
  "while"
  "return"
  "match"
] @keyword

; Types
(primitive_type) @type.builtin
(type_identifier) @type
(generic_type
  name: _ @type.builtin)

; Functions
(fn_declaration
  name: (identifier) @function)

(extern_fn_declaration
  name: (identifier) @function)

(call_expression
  function: _ @function)

; Fields & Parameters
(parameter
  name: (identifier) @variable.parameter)

(field_declaration
  name: (identifier) @property)

(field_initializer
  name: (identifier) @property)

(field_expression
  field: (identifier) @property)

; Variants / Constructors
(variant_declaration
  name: (type_identifier) @constructor)

(variant_literal
  variant: _ @constructor)

; Literals
(string_literal) @string
(test_declaration
  name: (string_literal) @variable.parameter)
(escape_sequence) @string.escape
(integer_literal) @number
(float_literal) @number
(boolean_literal) @boolean

; Operators
[
  "|>"
  "->"
  "=>"
  "::"
  ".."
  "?"
  "|"
  "+"
  "-"
  "*"
  "/"
  "%"
  "="
  "=="
  "!="
  "<"
  "<="
  ">"
  ">="
  "&&"
  "||"
  "!"
] @operator

; Punctuation
[
  "("
  ")"
  "{"
  "}"
  "["
  "]"
] @punctuation.bracket

[
  ","
  ":"
  ";"
  "."
] @punctuation.delimiter
