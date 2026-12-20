/// <reference types="tree-sitter-cli/dsl" />
// Tree-sitter grammar for Aqo (.aq)

module.exports = grammar({
  name: "aqo",

  extras: ($) => [/\s/, $.line_comment],

  word: ($) => $.identifier,

  conflicts: ($) => [
    [$.variant_literal],
  ],

  rules: {
    source_file: ($) => repeat($._item),

    _item: ($) =>
      choice(
        $.import_declaration,
        $.extern_fn_declaration,
        $.fn_declaration,
        $.struct_declaration,
        $.union_declaration,
        $.test_declaration
      ),

    // --- Declarations ---

    import_declaration: ($) =>
      seq(
        "import",
        optional(seq(".", "/")),
        $.identifier,
        repeat(seq("/", $.identifier)),
        ";"
      ),

    extern_fn_declaration: ($) =>
      seq(
        "extern",
        "fn",
        field("name", $.identifier),
        "(",
        commaSep($.parameter),
        ")",
        optional(seq("->", field("return_type", $._type))),
        ";"
      ),

    test_declaration: ($) =>
      seq("test", field("name", $.string_literal), field("body", $.block)),

    struct_declaration: ($) =>
      seq(
        "struct",
        field("name", $.type_identifier),
        "{",
        commaSep($.field_declaration),
        "}"
      ),

    field_declaration: ($) =>
      seq(field("name", $.identifier), ":", field("type", $._type)),

    union_declaration: ($) =>
      seq(
        "union",
        field("name", $.type_identifier),
        "{",
        commaSep($.variant_declaration),
        "}"
      ),

    variant_declaration: ($) =>
      seq(
        field("name", $.type_identifier),
        optional(
          choice(
            seq("(", $._type, ")"),
            seq("{", commaSep($.field_declaration), "}")
          )
        )
      ),

    fn_declaration: ($) =>
      seq(
        "fn",
        field("name", $.identifier),
        "(",
        commaSep($.parameter),
        ")",
        optional(seq("->", field("return_type", $._type))),
        field("body", $.block)
      ),

    parameter: ($) =>
      seq(field("name", $.identifier), ":", field("type", $._type)),

    // --- Types ---

    _type: ($) => choice($.primitive_type, $.generic_type, $.type_identifier),

    primitive_type: (_) => choice("int", "float", "bool", "string", "unit", "void"),

    generic_type: ($) =>
      seq(
        field("name", choice("Slice", "Map", "Option", "Result", $.type_identifier)),
        "[",
        commaSep1($._type),
        "]"
      ),

    // --- Blocks & Statements ---

    block: ($) => seq("{", repeat($._statement), optional($._expression), "}"),

    _statement: ($) =>
      choice(
        $.let_statement,
        $.assign_statement,
        $.if_statement,
        $.for_statement,
        $.while_statement,
        $.return_statement,
        $.expression_statement
      ),

    let_statement: ($) =>
      seq(
        "let",
        field("name", $.identifier),
        optional(seq(":", field("type", $._type))),
        "=",
        field("value", $._expression),
        ";"
      ),

    assign_statement: ($) =>
      seq(field("name", $.identifier), "=", field("value", $._expression), ";"),

    if_statement: ($) =>
      seq(
        "if",
        field("condition", $._expression),
        field("consequence", $.block),
        optional(seq("else", choice($.if_statement, $.block)))
      ),

    for_statement: ($) =>
      seq(
        "for",
        field("var", $.identifier),
        "in",
        field("iter", $._expression),
        field("body", $.block)
      ),

    while_statement: ($) =>
      seq("while", field("condition", $._expression), field("body", $.block)),

    return_statement: ($) => seq("return", optional($._expression), ";"),

    expression_statement: ($) =>
      choice(seq($._expression, ";"), prec(1, $.match_expression)),

    // --- Expressions ---

    _expression: ($) =>
      choice(
        $.pipe_expression,
        $.binary_expression,
        $.unary_expression,
        $.try_expression,
        $.lambda_expression,
        $.call_expression,
        $.field_expression,
        $.index_expression,
        $.match_expression,
        $.struct_literal,
        $.variant_literal,
        $.slice_literal,
        $.block,
        $.primary_expression
      ),

    try_expression: ($) => prec(10, seq($._expression, "?")),

    lambda_expression: ($) =>
      prec.right(
        0,
        seq("|", commaSep($.identifier), "|", field("body", $._expression))
      ),

    pipe_expression: ($) =>
      prec.left(
        1,
        seq(field("left", $._expression), "|>", field("right", $._expression))
      ),

    binary_expression: ($) =>
      choice(
        prec.left(2, seq($._expression, "||", $._expression)),
        prec.left(3, seq($._expression, "&&", $._expression)),
        prec.left(4, seq($._expression, choice("==", "!="), $._expression)),
        prec.left(5, seq($._expression, choice("<", "<=", ">", ">="), $._expression)),
        prec.left(6, seq($._expression, choice("+", "-"), $._expression)),
        prec.left(7, seq($._expression, choice("*", "/", "%"), $._expression))
      ),

    unary_expression: ($) => prec(8, seq(choice("-", "!"), $._expression)),

    call_expression: ($) =>
      prec(
        9,
        seq(
          field("function", choice($.identifier, seq($.identifier, "::", $.identifier))),
          "(",
          commaSep($._expression),
          ")"
        )
      ),

    field_expression: ($) =>
      prec.left(
        10,
        seq(field("object", $._expression), ".", field("field", $.identifier))
      ),

    index_expression: ($) =>
      prec.left(
        10,
        seq(field("object", $._expression), "[", field("index", $._expression), "]")
      ),

    struct_literal: ($) =>
      seq(
        field("name", $.type_identifier),
        "{",
        commaSep(choice($.field_initializer, $.struct_update)),
        "}"
      ),

    struct_update: ($) => seq("..", $._expression),

    field_initializer: ($) =>
      seq(field("name", $.identifier), ":", field("value", $._expression)),

    variant_literal: ($) =>
      choice(
        seq(
          field("union", $.type_identifier),
          "::",
          field("variant", $.type_identifier),
          optional(
            choice(
              seq("(", $._expression, ")"),
              seq("{", commaSep($.field_initializer), "}")
            )
          )
        ),
        seq(
          field("variant", choice("Some", "Ok", "Err")),
          "(",
          $._expression,
          ")"
        ),
        field("variant", "None")
      ),

    slice_literal: ($) => seq("[", commaSep($._expression), "]"),

    match_expression: ($) =>
      seq("match", field("scrutinee", $._expression), "{", commaSep($.match_arm), "}"),

    match_arm: ($) =>
      seq(field("pattern", $.pattern), "=>", field("body", $._expression)),

    pattern: ($) =>
      choice(
        "_",
        $.boolean_literal,
        $.integer_literal,
        $.string_literal,
        seq(
          $.type_identifier,
          "::",
          $.type_identifier,
          optional(
            choice(
              seq("(", $.identifier, ")"),
              seq("{", commaSep($.field_pattern), "}")
            )
          )
        ),
        seq(choice("Some", "Ok", "Err"), "(", $.identifier, ")"),
        "None",
        $.identifier
      ),

    field_pattern: ($) =>
      seq($.identifier, optional(seq(":", $.identifier))),

    primary_expression: ($) =>
      choice(
        $.integer_literal,
        $.float_literal,
        $.boolean_literal,
        $.string_literal,
        seq($.identifier, "::", $.identifier),
        $.identifier,
        seq("(", $._expression, ")")
      ),

    // --- Tokens ---

    line_comment: (_) => token(seq("//", /[^\n]*/)),

    string_literal: ($) =>
      seq('"', repeat(choice($.escape_sequence, /[^"\\\n]+/)), '"'),

    escape_sequence: (_) => token.immediate(seq("\\", /[nrt\\"0]/)),

    integer_literal: (_) => /[0-9][0-9_]*/,

    float_literal: (_) => /[0-9][0-9_]*\.[0-9][0-9_]*/,

    boolean_literal: (_) => choice("true", "false"),

    type_identifier: (_) => /[A-Z][a-zA-Z0-9_]*/,

    identifier: (_) => /[a-z_][a-zA-Z0-9_]*/,
  },
});

function commaSep(rule) {
  return optional(commaSep1(rule));
}

function commaSep1(rule) {
  return seq(rule, repeat(seq(",", rule)), optional(","));
}
