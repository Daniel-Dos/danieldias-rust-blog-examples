//! Move, Copy e Clone na pratica.
//!
//! Execute com:
//!
//! ```bash
//! cargo run --bin move_copy_clone
//! ```

#[derive(Debug, Clone, Copy)]
struct Coordenada {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone)]
struct Relatorio {
    titulo: String,
}

/// Toma posse do texto. Quem chamou nao pode mais usa-lo.
fn consumir(texto: String) -> usize {
    texto.len()
}

/// Devolve a posse do texto para quem chamou.
fn devolver(texto: String) -> String {
    texto
}

fn main() {
    println!("=== Copy: tipos triviais sao copiados ===");
    let a = 10;
    let b = a;
    println!("inteiro: a = {a}, b = {b}");

    let c1 = Coordenada { x: 1, y: 2 };
    let c2 = c1;
    println!(
        "struct Copy: c1 = {c1:?}, c2 = {c2:?}, soma = {}",
        c1.x + c2.y
    );

    println!("\n=== Move: a posse muda de dono ===");
    let s1 = String::from("dados");
    let s2 = s1;
    println!("depois de let s2 = s1: s2 = {s2:?}");
    // Se tentassemos usar s1 aqui, o compilador acusaria:
    //
    //   error[E0382]: borrow of moved value: `s1`
    //   value moved here
    //   move occurs because `String` does not implement `Copy`
    //
    // println!("{s1}");

    println!("\n=== Move em funcoes e retornos ===");
    let relatorio = Relatorio {
        titulo: String::from("faturamento"),
    };
    let tamanho = consumir(relatorio.titulo);
    println!("consumir tomou posse e mediu {tamanho} bytes");
    // `relatorio.titulo` foi movido: usar `relatorio` inteiro aqui nao compila.

    let devolvido = devolver(s2);
    println!("devolver retornou a posse: {devolvido:?}");

    println!("\n=== Clone: copia profunda explicita ===");
    let original = String::from("config");
    let copia = original.clone();
    println!(
        "original = {original:?}, copia = {copia:?}, mesmo ponteiro? {}",
        original.as_ptr() == copia.as_ptr()
    );

    let r1 = Relatorio {
        titulo: String::from("base"),
    };
    let r2 = r1.clone();
    println!("clone de struct: r1 = {r1:?}, r2 = {r2:?}");
    println!("r1 e r2 sao donos independentes: mudar um nao afeta o outro");
}
