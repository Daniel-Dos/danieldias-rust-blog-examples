//! Exemplos do artigo "Como Rust gerencia memoria sem Garbage Collector?".
//!
//! A biblioteca existe principalmente para os *doctests*: cada bloco marcado
//! com `compile_fail` mostra um erro que o compilador do Rust impede antes de
//! o programa rodar. Os exemplos executaveis ficam em `src/bin/`.

/// Mede o tamanho de um texto em bytes UTF-8 sem tomar posse dele.
///
/// ```
/// use memoria_rust::tamanho_em_bytes;
///
/// let texto = String::from("Rust");
/// assert_eq!(tamanho_em_bytes(&texto), 4);
///
/// // O emprestimo terminou: `texto` continua dono da String.
/// assert!(texto.capacity() >= 4);
/// ```
pub fn tamanho_em_bytes(texto: &str) -> usize {
    texto.len()
}

/// Acrescenta um sufixo a um texto usando emprestimo mutavel.
///
/// ```
/// use memoria_rust::adicionar_sufixo;
///
/// let mut mensagem = String::from("ok");
/// adicionar_sufixo(&mut mensagem, "!");
///
/// assert_eq!(mensagem, "ok!");
/// ```
pub fn adicionar_sufixo(texto: &mut String, sufixo: &str) {
    texto.push_str(sufixo);
}

/// Usar um valor depois de um `move` nao compila (E0382).
///
/// ```compile_fail,E0382
/// let s1 = String::from("dados");
/// let s2 = s1; // a posse foi transferida para s2
/// println!("{s1}"); // erro: borrow of moved value `s1`
/// ```
pub fn _doc_uso_apos_move() {}

/// Emprestar como imutavel e tentar mutar enquanto o emprestimo esta ativo
/// nao compila (E0502).
///
/// ```compile_fail,E0502
/// let mut nomes = vec![String::from("Ana")];
/// let primeiro = &nomes[0]; // emprestimo imutavel ativo
/// nomes.push(String::from("Bia")); // erro: nao pode emprestar como mutavel
/// println!("{primeiro}");
/// ```
pub fn _doc_emprestimo_imutavel_e_mutavel() {}

/// Dois emprestimos mutaveis simultaneos nao compilam (E0499).
///
/// ```compile_fail,E0499
/// let mut nomes = vec![String::from("Ana")];
/// let a = &mut nomes;
/// let b = &mut nomes; // erro: segundo emprestimo mutavel
/// a.push(String::from("Bia"));
/// b.push(String::from("Caio"));
/// ```
pub fn _doc_dois_emprestimos_mutaveis() {}

/// Devolver uma referencia para um valor local nao compila (E0515).
///
/// ```compile_fail,E0515
/// fn cria() -> &'static String {
///     let local = String::from("local");
///     &local // erro: nao pode devolver referencia para variavel local
/// }
/// ```
pub fn _doc_referencia_para_local() {}
