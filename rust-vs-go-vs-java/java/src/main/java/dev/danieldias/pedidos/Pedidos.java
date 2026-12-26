package dev.danieldias.pedidos;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

public final class Pedidos {

    private static final List<String> ORDEM_FORMAS = List.of("Pix", "Cartao", "Boleto");

    private Pedidos() {
    }

    public record LinhaInvalida(int linha, String motivo) {
    }

    public record ResumoForma(String nome, int quantidade, long totalCentavos) {
    }

    public record Carga(List<Pedido> pedidos, List<LinhaInvalida> invalidas) {
    }

    public static Carga carregar(Path caminho) throws IOException {
        List<String> linhas = Files.readAllLines(caminho);
        List<Pedido> pedidos = new ArrayList<>();
        List<LinhaInvalida> invalidas = new ArrayList<>();

        for (int i = 0; i < linhas.size(); i++) {
            int numeroLinha = i + 1;
            String linha = linhas.get(i).trim();
            if (numeroLinha == 1 || linha.isEmpty()) {
                continue;
            }

            try {
                pedidos.add(parsePedido(linha));
            } catch (IllegalArgumentException e) {
                invalidas.add(new LinhaInvalida(numeroLinha, e.getMessage()));
            }
        }
        return new Carga(pedidos, invalidas);
    }

    private static Pedido parsePedido(String linha) {
        String[] campos = linha.split(",", -1);
        if (campos.length != 5) {
            throw new IllegalArgumentException("colunas insuficientes");
        }

        int id = parseInt("id inválido", campos[0]);
        String cliente = campos[1];
        long valor = parseLong("valor inválido", campos[2]);
        if (valor < 0) {
            throw new IllegalArgumentException("valor inválido: " + campos[2]);
        }
        boolean pago = parseBoolean(campos[3]);
        Pedido.Pagamento pagamento = parsePagamento(campos[4]);

        return new Pedido(id, cliente, valor, pago, pagamento);
    }

    private static int parseInt(String mensagem, String valor) {
        try {
            return Integer.parseInt(valor.trim());
        } catch (NumberFormatException e) {
            throw new IllegalArgumentException(mensagem + ": " + valor);
        }
    }

    private static long parseLong(String mensagem, String valor) {
        try {
            return Long.parseLong(valor.trim());
        } catch (NumberFormatException e) {
            throw new IllegalArgumentException(mensagem + ": " + valor);
        }
    }

    private static boolean parseBoolean(String valor) {
        if (valor.equalsIgnoreCase("true")) {
            return true;
        }
        if (valor.equalsIgnoreCase("false")) {
            return false;
        }
        throw new IllegalArgumentException("pago inválido: " + valor);
    }

    private static Pedido.Pagamento parsePagamento(String valor) {
        String[] partes = valor.split(":", 2);
        if (partes.length != 2 || partes[1].isEmpty()) {
            throw new IllegalArgumentException("forma de pagamento inválida: " + valor);
        }

        return switch (partes[0]) {
            case "pix" -> new Pedido.Pix(partes[1]);
            case "cartao" -> new Pedido.Cartao(partes[1]);
            case "boleto" -> new Pedido.Boleto(partes[1]);
            default -> throw new IllegalArgumentException("forma de pagamento inválida: " + valor);
        };
    }

    public static long totalSequencial(List<Pedido> pedidos) {
        return pedidos.stream()
                .filter(Pedido::pago)
                .mapToLong(Pedido::valorCentavos)
                .sum();
    }

    public static long totalConcorrente(List<Pedido> pedidos)
            throws InterruptedException, ExecutionException {
        try (var executor = Executors.newVirtualThreadPerTaskExecutor()) {
            List<Future<Long>> futuros = pedidos.stream()
                    .filter(Pedido::pago)
                    .map(pedido -> executor.submit(() -> pedido.valorCentavos()))
                    .toList();

            long total = 0;
            for (var futuro : futuros) {
                total += futuro.get();
            }
            return total;
        }
    }

    public static List<ResumoForma> resumoPorForma(List<Pedido> pedidos) {
        Map<String, ResumoForma> totais = new LinkedHashMap<>();
        for (String nome : ORDEM_FORMAS) {
            totais.put(nome, new ResumoForma(nome, 0, 0));
        }

        for (Pedido pedido : pedidos) {
            if (!pedido.pago()) {
                continue;
            }
            String nome = pedido.pagamento().nome();
            ResumoForma atual = totais.get(nome);
            totais.put(nome, new ResumoForma(
                    nome,
                    atual.quantidade() + 1,
                    atual.totalCentavos() + pedido.valorCentavos()));
        }
        return List.copyOf(totais.values());
    }
}
