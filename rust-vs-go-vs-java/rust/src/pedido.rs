use std::sync::Arc;

#[derive(Debug)]
pub struct Pedido {
    pub id: i32,
    pub cliente: String,
    pub valor_centavos: i64,
    pub pago: bool,
    pub pagamento: Pagamento,
}

#[derive(Debug)]
pub enum Pagamento {
    Pix(String),
    Cartao(String),
    Boleto(String),
}

impl Pagamento {
    pub fn nome(&self) -> &'static str {
        match self {
            Pagamento::Pix(_) => "Pix",
            Pagamento::Cartao(_) => "Cartao",
            Pagamento::Boleto(_) => "Boleto",
        }
    }

    pub fn descricao(&self) -> String {
        match self {
            Pagamento::Pix(chave) => format!("Pix: {chave}"),
            Pagamento::Cartao(final_cartao) => format!("Cartao: {final_cartao}"),
            Pagamento::Boleto(codigo) => format!("Boleto: {codigo}"),
        }
    }
}

#[derive(Debug)]
pub struct LinhaInvalida {
    pub linha: usize,
    pub motivo: String,
}

pub struct Carga {
    pub pedidos: Vec<Pedido>,
    pub invalidas: Vec<LinhaInvalida>,
}

pub struct ResumoForma {
    pub nome: &'static str,
    pub quantidade: usize,
    pub total_centavos: i64,
}

pub fn carregar(caminho: &str) -> Result<Carga, String> {
    let conteudo =
        std::fs::read_to_string(caminho).map_err(|erro| format!("abrir {caminho}: {erro}"))?;

    let mut pedidos = Vec::new();
    let mut invalidas = Vec::new();

    for (indice, linha) in conteudo.lines().enumerate() {
        let numero_linha = indice + 1;
        let linha = linha.trim();
        if numero_linha == 1 || linha.is_empty() {
            continue;
        }

        match parse_pedido(linha) {
            Ok(pedido) => pedidos.push(pedido),
            Err(motivo) => invalidas.push(LinhaInvalida {
                linha: numero_linha,
                motivo,
            }),
        }
    }

    Ok(Carga { pedidos, invalidas })
}

fn parse_pedido(linha: &str) -> Result<Pedido, String> {
    let campos: Vec<&str> = linha.split(',').collect();
    if campos.len() != 5 {
        return Err("colunas insuficientes".to_string());
    }

    let id = campos[0]
        .trim()
        .parse::<i32>()
        .map_err(|_| format!("id inválido: {}", campos[0]))?;

    let valor_centavos = campos[2]
        .trim()
        .parse::<i64>()
        .map_err(|_| format!("valor inválido: {}", campos[2]))?;
    if valor_centavos < 0 {
        return Err(format!("valor inválido: {}", campos[2]));
    }

    let pago = match campos[3].trim() {
        "true" => true,
        "false" => false,
        outro => return Err(format!("pago inválido: {outro}")),
    };

    let pagamento = parse_pagamento(campos[4].trim())?;

    Ok(Pedido {
        id,
        cliente: campos[1].to_string(),
        valor_centavos,
        pago,
        pagamento,
    })
}

fn parse_pagamento(valor: &str) -> Result<Pagamento, String> {
    let Some((tipo, dado)) = valor.split_once(':') else {
        return Err(format!("forma de pagamento inválida: {valor}"));
    };
    if dado.is_empty() {
        return Err(format!("forma de pagamento inválida: {valor}"));
    }

    match tipo {
        "pix" => Ok(Pagamento::Pix(dado.to_string())),
        "cartao" => Ok(Pagamento::Cartao(dado.to_string())),
        "boleto" => Ok(Pagamento::Boleto(dado.to_string())),
        _ => Err(format!("forma de pagamento inválida: {valor}")),
    }
}

pub fn total_sequencial(pedidos: &[Pedido]) -> i64 {
    pedidos
        .iter()
        .filter(|pedido| pedido.pago)
        .map(|pedido| pedido.valor_centavos)
        .sum()
}

pub async fn total_concorrente(pedidos: Arc<Vec<Pedido>>) -> i64 {
    let mut tarefas = Vec::new();

    for pedido in pedidos.iter().filter(|pedido| pedido.pago) {
        let valor = pedido.valor_centavos;
        tarefas.push(tokio::spawn(async move { valor }));
    }

    let mut total = 0;
    for tarefa in tarefas {
        total += tarefa.await.expect("tarefa falhou");
    }
    total
}

pub fn resumo_por_forma(pedidos: &[Pedido]) -> Vec<ResumoForma> {
    let ordem = ["Pix", "Cartao", "Boleto"];

    ordem
        .iter()
        .map(|&nome| {
            let mut quantidade = 0;
            let mut total_centavos = 0;

            for pedido in pedidos
                .iter()
                .filter(|pedido| pedido.pago && pedido.pagamento.nome() == nome)
            {
                quantidade += 1;
                total_centavos += pedido.valor_centavos;
            }

            ResumoForma {
                nome,
                quantidade,
                total_centavos,
            }
        })
        .collect()
}
