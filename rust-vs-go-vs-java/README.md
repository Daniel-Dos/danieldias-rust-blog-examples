# Rust vs Go vs Java: o mesmo problema nas três linguagens

Exemplo didático do artigo **Rust vs Go vs Java: entendendo as diferenças além da sintaxe**.

As três implementações leem o mesmo arquivo `data/pedidos.csv`, validam os pedidos, filtram os pagos, calculam o total e imprimem a mesma saída. O objetivo é comparar modelo de dados, tratamento de erros, coleções e concorrência — não ganhar um benchmark.

## O problema

Cada linha do CSV representa um pedido:

```csv
id,cliente,valor_centavos,pago,forma_pagamento
1,Ana,12990,true,pix:ana@example.com
```

- `valor_centavos` evita diferenças de ponto flutuante entre as linguagens.
- `pago` indica se o pedido foi pago.
- `forma_pagamento` usa o formato `tipo:identificador` (`pix`, `cartao` ou `boleto`).
- O arquivo inclui linhas inválidas de propósito para exercitar o tratamento de erros.

O programa:

1. Lê e valida todos os pedidos.
2. Exibe as linhas inválidas no `stderr`.
3. Lista os pedidos pagos e resume os valores por forma de pagamento.
4. Calcula o total pago de forma sequencial.
5. Calcula o total pago de forma concorrente e confere que os dois valores são iguais.

## Requisitos

| Ferramenta | Versão usada no exemplo |
|---|---|
| Go | 1.27 |
| Java + Maven | JDK 26 + Maven 3.9 |
| Rust + Cargo | Rust estável instalado (`rustc`/`cargo` do `PATH`) |

Os exemplos não fixam versão em `rust-toolchain.toml` e usam a toolchain Rust estável já instalada na máquina.

Para o Java, aponte o `JAVA_HOME` para o JDK 26 antes de rodar o Maven:

```bash
export JAVA_HOME=/caminho/para/jdk-26
export PATH="$JAVA_HOME/bin:$PATH"
```

## Como rodar

Execute os comandos a partir da pasta `rust-vs-go-vs-java/`.

### Go

```bash
cd go
go run . ../data/pedidos.csv
```

### Java

```bash
mvn -q -f java/pom.xml package
java -jar java/target/pedidos.jar data/pedidos.csv
```

### Rust

```bash
cargo run --manifest-path rust/Cargo.toml -- data/pedidos.csv
```

## Saída esperada

```text
Pedidos válidos: 8
Pedidos pagos: 6
Linhas inválidas: 3

Pedidos pagos:
  #1 Ana - R$ 129,90 (Pix: ana@example.com)
  #3 Carla - R$ 89,90 (Cartao: 1234)
  #4 Diego - R$ 150,00 (Pix: diego@example.com)
  #6 Felipe - R$ 73,00 (Boleto: 341910001)
  #7 Gabi - R$ 100,00 (Pix: gabi@example.com)
  #11 Lia - R$ 64,00 (Pix: lia@example.com)

Resumo por forma de pagamento:
  Pix: 4 pedido(s), R$ 443,90
  Cartao: 1 pedido(s), R$ 89,90
  Boleto: 1 pedido(s), R$ 73,00

Total pago (sequencial): R$ 606,80
Total pago (concorrente): R$ 606,80
```

No `stderr`, as linhas inválidas aparecem assim:

```text
linha 9: valor inválido: -100
linha 10: valor inválido: abc
linha 11: forma de pagamento inválida: dinheiro
```

## O que comparar em cada linguagem

| Tema | Go | Java | Rust |
|---|---|---|---|
| Dados | `struct` + interface `Pagamento` | `record` + `sealed interface` | `struct` + `enum` |
| Erros | retorno `error` com `%w` | exceção para linha inválida | `Result` com `?` |
| Coleções | `for` explícito | Stream | Iterator + closures |
| Concorrência | goroutines + channel | virtual threads + executor | Tokio + tasks |
| Build | `go build` | Maven + JAR | `cargo build` |

## Estrutura

```text
rust-vs-go-vs-java/
├── data/pedidos.csv
├── go/                 # módulo Go sem dependências externas
├── java/               # projeto Maven com Java 26
└── rust/               # crate Rust com Tokio
```

## Observação sobre performance

Os dados são pequenos de propósito. O tempo de execução deste exemplo serve apenas para ilustrar as APIs de concorrência e **não deve ser usado como benchmark** entre as linguagens.
