//! Smart pointers: `Rc`, `RefCell`, `Arc`, `Mutex` e `Weak`.
//!
//! Execute com:
//!
//! ```bash
//! cargo run --bin smart_pointers
//! ```

use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::{Arc, Mutex};
use std::thread;

struct Pai {
    nome: &'static str,
    filho: RefCell<Option<Rc<Filho>>>,
}

struct Filho {
    nome: &'static str,
    pai: RefCell<Weak<Pai>>,
}

fn main() {
    println!("=== Rc: varios donos na mesma thread ===");
    let compartilhado = Rc::new(String::from("config compartilhada"));
    let copia1 = Rc::clone(&compartilhado);
    let copia2 = Rc::clone(&compartilhado);
    println!(
        "strong_count com 3 donos = {}",
        Rc::strong_count(&compartilhado)
    );
    println!("copia1 = {copia1}");
    drop(copia1);
    drop(copia2);
    println!(
        "strong_count depois dos drops = {}",
        Rc::strong_count(&compartilhado)
    );

    println!("\n=== RefCell: mutabilidade interior ===");
    let celula = RefCell::new(vec![1, 2, 3]);
    {
        let leitura = celula.borrow();
        println!("leitura = {leitura:?}");
        // Duas leituras simultaneas sao permitidas em runtime.
        let outra_leitura = celula.borrow();
        println!("outra leitura = {outra_leitura:?}");
    }
    {
        let mut escrita = celula.borrow_mut();
        escrita.push(4);
    }
    println!("depois do borrow_mut = {:?}", celula.borrow());
    // Em runtime, um `borrow_mut()` enquanto existe `borrow()` ativo entra em panic.

    println!("\n=== Arc + Mutex: varios donos entre threads ===");
    let contador = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..4 {
        let contador = Arc::clone(&contador);
        handles.push(thread::spawn(move || {
            let mut guard = contador.lock().expect("mutex envenenado");
            *guard += 1;
        }));
    }

    for handle in handles {
        handle.join().expect("thread falhou");
    }

    let total = *contador.lock().expect("mutex envenenado");
    println!("contador final = {total}");

    println!("\n=== Weak: quebrando um ciclo de referencias ===");
    let pai = Rc::new(Pai {
        nome: "pai",
        filho: RefCell::new(None),
    });
    let filho = Rc::new(Filho {
        nome: "filho",
        pai: RefCell::new(Weak::new()),
    });

    // O pai aponta para o filho com Rc (posse forte).
    *pai.filho.borrow_mut() = Some(Rc::clone(&filho));
    // O filho aponta para o pai com Weak (nao conta como posse).
    *filho.pai.borrow_mut() = Rc::downgrade(&pai);

    println!(
        "pai {}: strong = {}, weak = {}",
        pai.nome,
        Rc::strong_count(&pai),
        Rc::weak_count(&pai)
    );
    println!(
        "filho {}: strong = {}",
        filho.nome,
        Rc::strong_count(&filho)
    );
    println!(
        "o filho consegue acessar o pai? {}",
        filho.pai.borrow().upgrade().is_some()
    );

    // Se o filho usasse Rc<Pai> em vez de Weak<Pai>, os dois ficariam vivos
    // para sempre (ciclo) e strong_count nunca chegaria a zero.
    drop(pai);
    println!(
        "depois de drop(pai), o filho ainda enxerga o pai? {}",
        filho.pai.borrow().upgrade().is_some()
    );
    println!("filho ainda vivo: strong = {}", Rc::strong_count(&filho));
}
