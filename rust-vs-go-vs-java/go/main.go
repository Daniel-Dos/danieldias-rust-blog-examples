package main

import (
	"fmt"
	"os"
)

func main() {
	if err := executar(); err != nil {
		fmt.Fprintf(os.Stderr, "erro: %v\n", err)
		os.Exit(1)
	}
}

func executar() error {
	caminho := "data/pedidos.csv"
	if len(os.Args) > 1 {
		caminho = os.Args[1]
	}

	pedidos, invalidas, err := CarregarPedidos(caminho)
	if err != nil {
		return err
	}

	for _, invalida := range invalidas {
		fmt.Fprintf(os.Stderr, "linha %d: %s\n", invalida.Linha, invalida.Motivo)
	}

	totalSequencial := TotalSequencial(pedidos)
	totalConcorrente := TotalConcorrente(pedidos)
	if totalSequencial != totalConcorrente {
		return fmt.Errorf("total concorrente (%d) difere do sequencial (%d)", totalConcorrente, totalSequencial)
	}

	pagos := 0
	for _, pedido := range pedidos {
		if pedido.Pago {
			pagos++
		}
	}

	fmt.Printf("Pedidos válidos: %d\n", len(pedidos))
	fmt.Printf("Pedidos pagos: %d\n", pagos)
	fmt.Printf("Linhas inválidas: %d\n", len(invalidas))
	fmt.Println()
	fmt.Println("Pedidos pagos:")
	for _, pedido := range pedidos {
		if !pedido.Pago {
			continue
		}
		fmt.Printf("  #%d %s - %s (%s)\n", pedido.ID, pedido.Cliente, formatarReais(pedido.ValorCentavos), pedido.Pagamento.Descricao())
	}
	fmt.Println()
	fmt.Println("Resumo por forma de pagamento:")
	for _, resumo := range ResumoPorForma(pedidos) {
		fmt.Printf("  %s: %d pedido(s), %s\n", resumo.Nome, resumo.Quantidade, formatarReais(resumo.TotalCentavos))
	}
	fmt.Println()
	fmt.Printf("Total pago (sequencial): %s\n", formatarReais(totalSequencial))
	fmt.Printf("Total pago (concorrente): %s\n", formatarReais(totalConcorrente))
	return nil
}

func formatarReais(centavos int64) string {
	return fmt.Sprintf("R$ %d,%02d", centavos/100, centavos%100)
}
