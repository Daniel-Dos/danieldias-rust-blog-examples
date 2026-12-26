package dev.danieldias.pedidos;

import java.nio.file.Path;

public final class Main {

    private Main() {
    }

    public static void main(String[] args) {
        try {
            executar(args);
        } catch (Exception e) {
            System.err.println("erro: " + e.getMessage());
            System.exit(1);
        }
    }

    private static void executar(String[] args) throws Exception {
        Path caminho = Path.of(args.length > 0 ? args[0] : "data/pedidos.csv");
        Pedidos.Carga carga = Pedidos.carregar(caminho);

        for (Pedidos.LinhaInvalida invalida : carga.invalidas()) {
            System.err.printf("linha %d: %s%n", invalida.linha(), invalida.motivo());
        }

        long totalSequencial = Pedidos.totalSequencial(carga.pedidos());
        long totalConcorrente = Pedidos.totalConcorrente(carga.pedidos());
        if (totalSequencial != totalConcorrente) {
            throw new IllegalStateException(
                    "total concorrente (%d) difere do sequencial (%d)"
                            .formatted(totalConcorrente, totalSequencial));
        }

        long pagos = carga.pedidos().stream().filter(Pedido::pago).count();

        System.out.printf("Pedidos válidos: %d%n", carga.pedidos().size());
        System.out.printf("Pedidos pagos: %d%n", pagos);
        System.out.printf("Linhas inválidas: %d%n", carga.invalidas().size());
        System.out.println();
        System.out.println("Pedidos pagos:");
        for (Pedido pedido : carga.pedidos()) {
            if (pedido.pago()) {
                System.out.printf(
                        "  #%d %s - %s (%s)%n",
                        pedido.id(),
                        pedido.cliente(),
                        formatarReais(pedido.valorCentavos()),
                        pedido.pagamento().descricao());
            }
        }
        System.out.println();
        System.out.println("Resumo por forma de pagamento:");
        for (Pedidos.ResumoForma resumo : Pedidos.resumoPorForma(carga.pedidos())) {
            System.out.printf(
                    "  %s: %d pedido(s), %s%n",
                    resumo.nome(),
                    resumo.quantidade(),
                    formatarReais(resumo.totalCentavos()));
        }
        System.out.println();
        System.out.printf("Total pago (sequencial): %s%n", formatarReais(totalSequencial));
        System.out.printf("Total pago (concorrente): %s%n", formatarReais(totalConcorrente));
    }

    private static String formatarReais(long centavos) {
        return "R$ %d,%02d".formatted(centavos / 100, centavos % 100);
    }
}
