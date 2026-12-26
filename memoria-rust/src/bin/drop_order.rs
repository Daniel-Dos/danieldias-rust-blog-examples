//! Ordem de `Drop`: escopos aninhados, ordem inversa de declaracao e `drop` explicito.
//!
//! Execute com:
//!
//! ```bash
//! cargo run --bin drop_order
//! ```

struct Recurso {
    nome: &'static str,
}

impl Drop for Recurso {
    fn drop(&mut self) {
        let nome = self.nome;
        println!("drop: {nome}");
    }
}

/// Os campos de uma struct sao liberados na ordem em que foram declarados.
struct Sessao {
    _a: Recurso,
    _b: Recurso,
}

fn main() {
    println!("inicio do main");
    let _externa = Recurso { nome: "externa" };

    {
        println!("  entrando no escopo interno");
        let _interna = Recurso { nome: "interna" };
        println!("  saindo do escopo interno (interna sera liberada aqui)");
    }
    println!("depois do escopo interno");

    let _primeira = Recurso { nome: "primeira" };
    let segunda = Recurso { nome: "segunda" };
    println!("antes do drop explicito de segunda");
    drop(segunda);
    println!("depois do drop explicito de segunda");

    let _sessao = Sessao {
        _a: Recurso { nome: "campo a" },
        _b: Recurso { nome: "campo b" },
    };
    println!("fim do main (o restante e liberado em ordem inversa)");
}
