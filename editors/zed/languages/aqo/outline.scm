(fn_declaration
  "fn" @context
  name: (identifier) @name) @item

(struct_declaration
  "struct" @context
  name: (type_identifier) @name) @item

(union_declaration
  "union" @context
  name: (type_identifier) @name) @item

(test_declaration
  "test" @context
  name: (string_literal) @name) @item
