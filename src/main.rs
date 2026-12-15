//! CLI do ARA 504 Beleza & Estética: demo, agenda, fidelidade, grafico, serve.

use std::process::ExitCode;

use ara504::exemplo::demo_json;
use ara504::grafico::grafico_svg;
use ara504::json;
use ara504::nucleo::{
    agenda_do_json, conflitos, fidelidade, fmt_dinheiro, para_reativar, resumo_do_dia,
    HOJE_DEMO, VERSAO,
};
use ara504::web::{servir, PORTA_PADRAO};

const AJUDA: &str = "\
ARA 504 · Beleza & Estética — o espelho de camarim do salão
Agenda de procedimentos, conflitos de horário, fidelização e faturamento, 100% local.

Uso:
  ara504 demo                    demonstração determinística offline (JSON)
  ara504 agenda <arquivo.json> [--data AAAA-MM-DD]
                                 agenda do dia, faturamento e conflitos
  ara504 fidelidade <arquivo.json> [--hoje AAAA-MM-DD]
                                 pontos, níveis e clientes para reativar
  ara504 grafico [caminho]       gera o SVG de ocupação (padrão: assets/grafico.svg)
  ara504 serve [porta]           espelho de camarim em http://127.0.0.1:5040/
  ara504 --version | --help

Exemplos:
  ara504 agenda exemplo/agenda.json --data 2026-12-15
  ara504 fidelidade exemplo/agenda.json --hoje 2026-12-15

Ressalva: organização de agenda e clientes — não orienta procedimento
estético ou de saúde. Nada sai da sua máquina; sem crates externas.";

fn erro(msg: &str) -> ExitCode {
    eprintln!("erro: {msg}");
    ExitCode::FAILURE
}

fn ler_agenda(caminho: &str) -> Result<Vec<ara504::nucleo::Atendimento>, String> {
    let texto = std::fs::read_to_string(caminho)
        .map_err(|e| format!("não li {caminho}: {e}"))?;
    agenda_do_json(&json::analisar(&texto)?)
}

fn opcao(args: &[String], nome: &str) -> Option<String> {
    args.windows(2)
        .find(|j| j[0] == nome)
        .map(|j| j[1].clone())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let comando = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match comando {
        "demo" => {
            println!("{}", demo_json());
            ExitCode::SUCCESS
        }
        "--version" | "-V" | "version" => {
            println!("ara504 {VERSAO}");
            ExitCode::SUCCESS
        }
        "--help" | "-h" | "help" => {
            println!("{AJUDA}");
            ExitCode::SUCCESS
        }
        "grafico" => {
            let caminho = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            match std::fs::write(caminho, grafico_svg()) {
                Ok(()) => {
                    println!("gráfico gravado em {caminho}");
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&format!("não gravei {caminho}: {e}")),
            }
        }
        "serve" => {
            let porta: u16 = args
                .get(1)
                .map(|s| s.parse().unwrap_or(PORTA_PADRAO))
                .unwrap_or(PORTA_PADRAO);
            match servir(porta) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => erro(&e),
            }
        }
        "agenda" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara504 agenda <arquivo.json> [--data AAAA-MM-DD]");
            };
            let data = opcao(&args, "--data").unwrap_or_else(|| HOJE_DEMO.to_string());
            let resultado = ler_agenda(caminho).and_then(|agenda| {
                resumo_do_dia(&agenda, &data).map(|dia| (agenda, dia))
            });
            match resultado {
                Ok((agenda, dia)) => {
                    println!(
                        "Agenda de {}: {} atendimentos ({} concluídos, {} agendados, {} cancelados/faltas)",
                        dia.data, dia.atendimentos, dia.concluidos, dia.agendados,
                        dia.cancelados_ou_faltas
                    );
                    for a in &dia.agenda {
                        println!(
                            "  {}–{} {} · {} com {} · R$ {} [{}]",
                            a.inicio,
                            a.fim(),
                            a.cliente,
                            a.procedimento,
                            a.profissional,
                            fmt_dinheiro(a.preco).replace('.', ","),
                            a.status
                        );
                    }
                    println!(
                        "faturamento realizado R$ {} · previsto R$ {}",
                        fmt_dinheiro(dia.faturamento_realizado).replace('.', ","),
                        fmt_dinheiro(dia.faturamento_previsto).replace('.', ",")
                    );
                    for (nome, minutos, pct) in &dia.por_profissional {
                        println!(
                            "  cadeira de {nome}: {minutos} min ({}% da jornada)",
                            format!("{pct:.1}").replace('.', ",")
                        );
                    }
                    for c in conflitos(&agenda).iter().filter(|c| c.data == data) {
                        println!("⚠ conflito de {} ({}): {} × {}", c.tipo, c.quem, c.a, c.b);
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        "fidelidade" => {
            let Some(caminho) = args.get(1) else {
                return erro("uso: ara504 fidelidade <arquivo.json> [--hoje AAAA-MM-DD]");
            };
            let hoje = opcao(&args, "--hoje").unwrap_or_else(|| HOJE_DEMO.to_string());
            let resultado = ler_agenda(caminho).and_then(|agenda| {
                Ok((
                    fidelidade(&agenda, &hoje)?,
                    para_reativar(&agenda, &hoje)?,
                ))
            });
            match resultado {
                Ok((ranking, reativar)) => {
                    println!("Cartão fidelidade (1 ponto por real em concluídos):");
                    for f in &ranking {
                        println!(
                            "  {} — {} ({} visitas, {} pontos{})",
                            f.cliente,
                            f.nivel,
                            f.visitas,
                            f.pontos,
                            if f.faltam_pontos > 0 {
                                format!(", faltam {} para o próximo nível", f.faltam_pontos)
                            } else {
                                String::new()
                            }
                        );
                    }
                    for f in &reativar {
                        println!(
                            "✉ convidar de volta: {} ({} dias sem voltar, última visita {})",
                            f.cliente, f.dias_sem_voltar, f.ultima_visita
                        );
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => erro(&e),
            }
        }
        outro => erro(&format!("comando desconhecido: {outro} (tente --help)")),
    }
}
