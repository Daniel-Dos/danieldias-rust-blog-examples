package main

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
	"sync"
)

type Pedido struct {
	ID            int
	Cliente       string
	ValorCentavos int64
	Pago          bool
	Pagamento     Pagamento
}

type Pagamento interface {
	Nome() string
	Descricao() string
}

type Pix struct{ Chave string }

func (Pix) Nome() string { return "Pix" }

func (p Pix) Descricao() string { return "Pix: " + p.Chave }

type Cartao struct{ Final string }

func (Cartao) Nome() string { return "Cartao" }

func (c Cartao) Descricao() string { return "Cartao: " + c.Final }

type Boleto struct{ Codigo string }

func (Boleto) Nome() string { return "Boleto" }

func (b Boleto) Descricao() string { return "Boleto: " + b.Codigo }

type LinhaInvalida struct {
	Linha  int
	Motivo string
}

type ResumoForma struct {
	Nome          string
	Quantidade    int
	TotalCentavos int64
}

func CarregarPedidos(caminho string) ([]Pedido, []LinhaInvalida, error) {
	arquivo, err := os.Open(caminho)
	if err != nil {
		return nil, nil, fmt.Errorf("abrir %s: %w", caminho, err)
	}
	defer arquivo.Close()

	var pedidos []Pedido
	var invalidas []LinhaInvalida

	scanner := bufio.NewScanner(arquivo)
	numeroLinha := 0
	for scanner.Scan() {
		numeroLinha++
		linha := strings.TrimSpace(scanner.Text())
		if numeroLinha == 1 || linha == "" {
			continue
		}

		pedido, err := parsePedido(linha)
		if err != nil {
			invalidas = append(invalidas, LinhaInvalida{Linha: numeroLinha, Motivo: err.Error()})
			continue
		}
		pedidos = append(pedidos, pedido)
	}

	if err := scanner.Err(); err != nil {
		return nil, nil, fmt.Errorf("ler %s: %w", caminho, err)
	}
	return pedidos, invalidas, nil
}

func parsePedido(linha string) (Pedido, error) {
	campos := strings.Split(linha, ",")
	if len(campos) != 5 {
		return Pedido{}, fmt.Errorf("colunas insuficientes")
	}

	id, err := strconv.Atoi(campos[0])
	if err != nil {
		return Pedido{}, fmt.Errorf("id inválido: %s", campos[0])
	}

	valor, err := strconv.ParseInt(campos[2], 10, 64)
	if err != nil || valor < 0 {
		return Pedido{}, fmt.Errorf("valor inválido: %s", campos[2])
	}

	pago, err := strconv.ParseBool(campos[3])
	if err != nil {
		return Pedido{}, fmt.Errorf("pago inválido: %s", campos[3])
	}

	pagamento, err := parsePagamento(campos[4])
	if err != nil {
		return Pedido{}, err
	}

	return Pedido{
		ID:            id,
		Cliente:       campos[1],
		ValorCentavos: valor,
		Pago:          pago,
		Pagamento:     pagamento,
	}, nil
}

func parsePagamento(valor string) (Pagamento, error) {
	partes := strings.SplitN(valor, ":", 2)
	if len(partes) != 2 || partes[1] == "" {
		return nil, fmt.Errorf("forma de pagamento inválida: %s", valor)
	}

	switch partes[0] {
	case "pix":
		return Pix{Chave: partes[1]}, nil
	case "cartao":
		return Cartao{Final: partes[1]}, nil
	case "boleto":
		return Boleto{Codigo: partes[1]}, nil
	default:
		return nil, fmt.Errorf("forma de pagamento inválida: %s", valor)
	}
}

func TotalSequencial(pedidos []Pedido) int64 {
	var total int64
	for _, pedido := range pedidos {
		if pedido.Pago {
			total += pedido.ValorCentavos
		}
	}
	return total
}

func TotalConcorrente(pedidos []Pedido) int64 {
	valores := make(chan int64, len(pedidos))

	var workers sync.WaitGroup
	for _, pedido := range pedidos {
		if !pedido.Pago {
			continue
		}

		workers.Add(1)
		go func(valor int64) {
			defer workers.Done()
			valores <- valor
		}(pedido.ValorCentavos)
	}

	workers.Wait()
	close(valores)

	var total int64
	for valor := range valores {
		total += valor
	}
	return total
}

func ResumoPorForma(pedidos []Pedido) []ResumoForma {
	ordem := []string{"Pix", "Cartao", "Boleto"}
	totais := make(map[string]*ResumoForma, len(ordem))
	for _, nome := range ordem {
		totais[nome] = &ResumoForma{Nome: nome}
	}

	for _, pedido := range pedidos {
		if !pedido.Pago {
			continue
		}
		resumo := totais[pedido.Pagamento.Nome()]
		resumo.Quantidade++
		resumo.TotalCentavos += pedido.ValorCentavos
	}

	resultado := make([]ResumoForma, 0, len(ordem))
	for _, nome := range ordem {
		resultado = append(resultado, *totais[nome])
	}
	return resultado
}
