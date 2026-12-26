package dev.danieldias.pedidos;

public record Pedido(
        int id,
        String cliente,
        long valorCentavos,
        boolean pago,
        Pagamento pagamento) {

    public sealed interface Pagamento permits Pix, Cartao, Boleto {
        String nome();

        String descricao();
    }

    public record Pix(String chave) implements Pagamento {
        @Override
        public String nome() {
            return "Pix";
        }

        @Override
        public String descricao() {
            return "Pix: " + chave;
        }
    }

    public record Cartao(String finalCartao) implements Pagamento {
        @Override
        public String nome() {
            return "Cartao";
        }

        @Override
        public String descricao() {
            return "Cartao: " + finalCartao;
        }
    }

    public record Boleto(String codigo) implements Pagamento {
        @Override
        public String nome() {
            return "Boleto";
        }

        @Override
        public String descricao() {
            return "Boleto: " + codigo;
        }
    }
}
