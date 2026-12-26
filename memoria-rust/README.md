# memoria-rust

Exemplos do artigo [Como Rust gerencia memória sem Garbage Collector?](https://daniel-dos.github.io/danieldias/blog-rust/como-rust-gerencia-memoria-sem-garbage-collector).

Crate didática, sem dependências externas, com quatro binários e doctests que mostram o que o compilador impede.

## Estrutura

```text
memoria-rust/
├── Cargo.toml
├── README.md
└── src/
    ├── lib.rs
    └── bin/
        ├── stack_heap.rs
        ├── move_copy_clone.rs
        ├── drop_order.rs
        └── smart_pointers.rs
```

## Comandos

```bash
# Atalho: roda o binário padrão (stack_heap)
cargo run

# Layout de String, Box, Vec e &str na stack e no heap
cargo run --bin stack_heap

# Move, Copy e Clone
cargo run --bin move_copy_clone

# Ordem de Drop, escopos e drop explícito
cargo run --bin drop_order

# Rc, RefCell, Arc, Mutex e Weak
cargo run --bin smart_pointers

# Doctests (inclui os blocos compile_fail)
cargo test --doc

# Qualidade
cargo fmt --check
cargo clippy --all-targets -- -D warnings
```

## Saídas esperadas (resumo)

`stack_heap`: mostra `size_of::<String>() = 24`, `size_of::<&str>() = 16`, `size_of::<Box<u8>>() = 8` e `size_of::<Vec<i32>>() = 24` em máquinas de 64 bits. Os endereços de heap variam a cada execução.

`move_copy_clone`: inteiros e structs `Copy` continuam utilizáveis após a atribuição; a `String` movida deixa de ser acessível; `clone()` cria uma cópia com ponteiro diferente.

`drop_order`: a variável do escopo interno é liberada ao sair do bloco; `drop(segunda)` aparece no ponto da chamada; no fim do `main`, os campos da struct caem em ordem de declaração (`campo a`, depois `campo b`), seguidos das demais variáveis em ordem inversa de declaração (`primeira`, depois `externa`).

`smart_pointers`: `Rc::strong_count` vai de 3 para 1 após os drops; `RefCell` permite leituras simultâneas e uma escrita exclusiva; o contador com `Arc<Mutex<i32>>` termina em 4; com `Weak`, o filho deixa de enxergar o pai depois de `drop(pai)`.

`cargo test --doc` executa 2 doctests positivos e 4 blocos `compile_fail` (E0382, E0502, E0499 e E0515).

## Requisitos

Rust estável já instalado na máquina (`rustc`/`cargo` do `PATH`), com suporte a `edition = "2024"`.

O projeto não inclui `rust-toolchain.toml`, não configura `rustup override` e não precisa baixar toolchains nem dependências externas.
