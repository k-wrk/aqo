# Appendix C: Editor Setup & LSP

Aqo ships with a built-in Language Server (`aqo lsp`), an official Tree-sitter grammar (`editors/tree-sitter-aqo`), and a Zed editor extension (`editors/zed`).

## Language Server (`aqo lsp`)

`aqo lsp` speaks JSON-RPC 2.0 over `stdio`, publishing real-time syntax and type-checking diagnostics as you edit `.aq` files.

Verify it starts cleanly from your terminal:

```bash
aqo lsp
```

(Press `Ctrl+C` to exit.)

## Zed Editor

The repository includes a ready-to-use Zed extension under `editors/zed`:

1. Ensure `aqo` is on your `PATH`.
2. In Zed, open the **Extensions** view and choose **Install Dev Extension**.
3. Select the `editors/zed` directory inside your cloned Aqo repository.

Zed will automatically enable syntax highlighting (via Tree-sitter) and live compiler diagnostics (via `aqo lsp`) for `.aq` files.

## Formatting on Save

You can integrate `aqo fmt <file.aq>` as an external formatter in any editor (Zed, VS Code, Neovim, Helix) so your `.aq` files stay consistently formatted on every save.

---

Previous: **[Appendix B: Compiler Architecture](appendix-02-architecture.md)** · Next: **[Standard Library Reference](../stdlib/prelude.md)**
