---
hide:
  - toc
---

<div class="aqo-hero">
  <img src="assets/logo-dark.png" alt="Aqo Logo" class="aqo-hero__logo" />
  <div class="aqo-version-pill">v0.1.0 · Alpha — Em desenvolvimento ativo</div>
  <h1 class="aqo-hero__title">Aqo</h1>
  <p class="aqo-hero__subtitle">
    Uma linguagem minimalista e explícita com núcleo funcional para
    <strong>ETL, processamento de dados em lote e CLIs nativas</strong> —
    compilada para binário único sem Garbage Collector.
  </p>
  <div class="aqo-hero__actions">
    <a href="guide/basic-types/" class="aqo-btn aqo-btn--primary">Começar o Guia</a>
  </div>
</div>

<div class="aqo-grid">
  <div class="aqo-card">
    <h3>Explícita como Go</h3>
    <p>Assinaturas sempre explícitas em funções, inferência apenas local em <code>let</code> e zero mágica escondida.</p>
  </div>
  <div class="aqo-card">
    <h3>Funcional como Elixir</h3>
    <p>Dados imutáveis por padrão, <code>union</code> com <code>match</code> exaustivo e operador pipe (<code>|&gt;</code>) para fluxos claros.</p>
  </div>
  <div class="aqo-card">
    <h3>Nativa e Enxuta</h3>
    <p>Compila para binário único nativo com <code>Slice[T]</code> e <code>string</code> em contagem de referências e Copy-on-Write.</p>
  </div>
</div>

## Em 10 segundos

```rust
fn greet(name: string) -> string {
    return "Hello from " + name + "!";
}

fn main() {
    "Aqo" |> greet |> println;
}
```

Execute com a CLI:

```bash
aqo run hello.aq
# Hello from Aqo!
```
