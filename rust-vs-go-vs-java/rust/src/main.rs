mod pedido;

use std::process::ExitCode;
use std::sync::Arc;

use pedido::{carregar, resumo_por_forma, total_concorrente, total_sequencial};

#[tokio::main]
async fn main() -> ExitCode {
    match executar().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(erro) => {
            eprintln!("erro: {erro}");
            ExitCode::FAILURE
        }
    }
}

async fn executar() -> Result<(), String> {
    let caminho = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "data/pedidos.csv".to_string());
    let carga = carregar(&caminho)?;

    for invalida in &carga.invalidas {
        eprintln!("linha {}: {}", invalida.linha, invalida.motivo);
    }

    let pedidos = Arc::new(carga.pedidos);
    let total_sequencial = total_sequencial(pedidos.as_slice());
    let total_concorrente = total_concorrente(Arc::clone(&pedidos)).await;

    if total_sequencial != total_concorrente {
        return Err(format!(
            "total concorrente ({total_concorrente}) difere do sequencial ({total_sequencial})"
        ));
    }

    let pagos = pedidos.iter().filter(|pedido| pedido.pago).count();

    println!("Pedidos válidos: {}", pedidos.len());
    println!("Pedidos pagos: {pagos}");
    println!("Linhas inválidas: {}", carga.invalidas.len());
    println!();
    println!("Pedidos pagos:");
    for pedido in pedidos.iter().filter(|pedido| pedido.pago) {
        println!(
            "  #{} {} - {} ({})",
            pedido.id,
            pedido.cliente,
            formatar_reais(pedido.valor_centavos),
            pedido.pagamento.descricao()
        );
    }
    println!();
    println!("Resumo por forma de pagamento:");
    for resumo in resumo_por_forma(pedidos.as_slice()) {
        println!(
            "  {}: {} pedido(s), {}",
            resumo.nome,
            resumo.quantidade,
            formatar_reais(resumo.total_centavos)
        );
    }
    println!();
    println!(
        "Total pago (sequencial): {}",
        formatar_reais(total_sequencial)
    );
    println!(
        "Total pago (concorrente): {}",
        formatar_reais(total_concorrente)
    );
    Ok(())
}

fn formatar_reais(centavos: i64) -> String {
    format!("R$ {},{:02}", centavos / 100, centavos % 100)
}
