# ARA 504 — Beleza & Estética

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo do ARA 504: espelho de camarim com lâmpadas">

**O espelho de camarim do salão: agenda, procedimentos e fidelização.**

Agente de domínio de beleza e estética da família ARA: a agenda do dia
com duração de cada procedimento, conflitos de horário detectados antes
de virarem constrangimento, cartão fidelidade das clientes e o
faturamento do dia — rodando na sua máquina, sem conta e sem nuvem. Seus
dados são um arquivo JSON seu.

> **Ressalva honesta:** o ARA 504 é organização de agenda e de
> relacionamento com clientes. Ele **não orienta, indica nem avalia
> procedimento estético ou de saúde** — isso é com o profissional
> responsável, presencialmente.

![print da interface](assets/print.png)

## O que ele faz

- **Agenda com duração**: cada atendimento tem cliente, procedimento,
  profissional, data, início, duração em minutos, preço e status
  (agendado, concluído, cancelado, faltou). O fim é calculado, não chutado.
- **Conflitos de horário**: mesmo profissional com dois atendimentos ao
  mesmo tempo — ou a mesma cliente em duas cadeiras ao mesmo tempo.
  Encostar no fim do atendimento anterior não é conflito; cancelado e
  falta não ocupam a cadeira.
- **Faturamento do dia**: realizado (concluídos) separado do previsto
  (agendados), sem misturar promessa com caixa.
- **Ocupação das cadeiras**: minutos ocupados por profissional contra a
  jornada de 8h — quem está sobrecarregada e quem tem buraco na agenda.
- **Cartão fidelidade**: 1 ponto por real gasto em atendimentos
  concluídos; Bronze abaixo de 500, Prata de 500 a 999, Ouro a partir de
  1000 — com visitas, total gasto e quantos pontos faltam para o próximo
  nível.
- **Clientes para reativar**: última visita há mais de 45 dias e sem
  agendamento futuro, para um convite gentil (quem já tem horário marcado
  fica fora da lista).

## Exemplo real (demo determinística, 2026-12-15)

O salão da demo tem 3 profissionais (Lívia, Camila e Rafa) e um histórico
de **28 atendimentos**. Hoje são **8 atendimentos** (2 concluídos, 6
agendados, 1 cancelado): faturamento **realizado de R$ 210,00** e
**previsto de R$ 920,00**. A cadeira da Lívia está em **240 min (50% da
jornada)**, a da Camila em **180 min (37,5%)** e a da Rafa em **75 min
(15,6%)**.

E a agenda acende um alerta real: **Renata Alves (hidratação, 11:30–12:30
com a Lívia) sobrepõe a coloração da Júlia Prado (10:00–12:00)** — conflito
de profissional detectado antes de as duas chegarem.

No cartão fidelidade, **Júlia Prado** lidera com **940 pontos (Prata, 3
visitas — faltam 60 para o Ouro)**, seguida de **Marina Costa** com **890
pontos (Prata, 5 visitas)**. Para convidar de volta: **Vera Lúcia** (84
dias sem voltar) e **Marta Vieira** (63 dias) — Sofia Melo e Renata Alves
também sumiram, mas têm horário hoje, então ficam fora da lista.

![ocupação das cadeiras no dia da demo](assets/grafico.svg)

O gráfico acima é gerado pelo próprio código do agente
(`./bin/ara504 grafico`) e conferido byte a byte no CI.

## Como rodar

Só Rust (cargo) da biblioteca padrão — nenhuma crate externa.

```bash
./bin/ara504 demo                                   # demonstração offline
./bin/ara504 serve                                  # interface web local
./bin/ara504 agenda exemplo/agenda.json --data 2026-12-15
./bin/ara504 fidelidade exemplo/agenda.json --hoje 2026-12-15
./bin/ara504 grafico assets/grafico.svg
make test                                           # 13 testes, 100% offline
```

## Interface web

`./bin/ara504 serve` sobe um **espelho de camarim com lâmpadas ao redor**
em <http://127.0.0.1:5040> (só localhost): a agenda do dia refletida no
espelho (concluídos em verde, cancelado riscado, conflito destacado), o
interruptor que acende e apaga as lâmpadas, os **cartões de procedimento**
com duração e preço, o **cartão fidelidade** com nível de cada cliente e
a ficha para testar um horário novo chamando a API local.

## API JSON (local)

| rota | o que devolve |
|---|---|
| `GET /api/health` | `{"ok": true, "agente": "ara504", "porta": 5040, ...}` |
| `GET /api/demo` | demo completa: dia, conflitos, fidelidade, reativar |
| `POST /api/agendar` | atendimento → `{livre, fim, conflitos}` contra a agenda da demo |

## Formato dos seus dados

Um JSON `{atendimentos: [...]}` (ou a lista direto), cada item com
cliente, procedimento, profissional, data, inicio (`HH:MM`),
duracao_min, preco e status — veja `exemplo/agenda.json`. Copie, troque
pelas suas clientes e aponte a CLI para o seu arquivo.

## Privacidade

Tudo local e privado: o servidor escuta só em `127.0.0.1`, não há rede
externa, telemetria nem crates além da biblioteca padrão do Rust. Nenhum
nome de cliente ou valor sai da sua máquina.

## Testes

```bash
make test    # cargo test: agenda, conflitos, fidelidade, reativar, servidor
make check   # testes + demo + agenda do exemplo + gráfico byte a byte
```

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
