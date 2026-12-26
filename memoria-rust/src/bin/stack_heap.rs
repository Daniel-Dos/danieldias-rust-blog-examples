//! Layout de `String`, `Box` e `Vec`: o que fica na stack e o que vai para o heap.
//!
//! Execute com:
//!
//! ```bash
//! cargo run --bin stack_heap
//! ```

use std::mem::size_of;

fn main() {
    println!("=== tamanhos dos tipos (em bytes, em uma maquina de 64 bits) ===");
    println!("size_of::<i32>()      = {}", size_of::<i32>());
    println!("size_of::<usize>()    = {}", size_of::<usize>());
    println!("size_of::<String>()   = {}", size_of::<String>());
    println!("size_of::<&str>()     = {}", size_of::<&str>());
    println!("size_of::<Box<u8>>()  = {}", size_of::<Box<u8>>());
    println!("size_of::<Vec<i32>>() = {}", size_of::<Vec<i32>>());

    // A variavel fica na stack. O conteudo dela aponta para o heap.
    // O endereco exibido muda a cada execucao: ele nao faz parte do contrato.
    let mut texto = String::from("Rust");

    println!("\n=== String ===");
    println!("conteudo = {texto:?}");
    println!("na stack: aponta para o heap em {:p}", texto.as_ptr());
    println!("len      = {} bytes (tamanho do texto)", texto.len());
    println!(
        "capacity = {} bytes (espaco reservado no heap)",
        texto.capacity()
    );
    println!("bytes no heap: {:?}", texto.as_bytes());

    texto.push_str(" sem GC");
    println!("\ndepois de push_str(\" sem GC\"):");
    println!("conteudo = {texto:?}");
    println!("len      = {}", texto.len());
    println!("capacity = {}", texto.capacity());

    // Box guarda um unico valor no heap; na stack fica so o ponteiro.
    let numero = Box::new(42_i32);
    println!("\n=== Box ===");
    println!("valor    = {numero}");
    println!("endereco do valor no heap: {:p}", &*numero as *const i32);
    println!("size_of::<Box<i32>>() = {}", size_of::<Box<i32>>());

    // Vec guarda os elementos no heap; na stack ficam ponteiro, len e capacity.
    let mut lista = Vec::with_capacity(4);
    lista.push(10);
    lista.push(20);
    println!("\n=== Vec ===");
    println!("valores  = {lista:?}");
    println!("len      = {}", lista.len());
    println!("capacity = {}", lista.capacity());
    println!("endereco dos elementos no heap: {:p}", lista.as_ptr());

    // Um &str e um ponteiro + tamanho (fatia). O texto pode estar em qualquer lugar.
    let fatia: &str = &texto[0..4];
    println!("\n=== &str ===");
    println!("fatia    = {fatia:?}");
    println!("len      = {}", fatia.len());

    println!(
        "\nRepare: String, &str, Box e Vec ocupam poucos bytes na stack, \
         mas o conteudo que eles apontam vive no heap."
    );
}
