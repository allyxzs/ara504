//! Dados da demo = o arquivo de `exemplo/` (embutido na compilação),
//! para a demonstração ser determinística e 100% offline.

use crate::json::{self, escapar};
use crate::nucleo::{
    agenda_do_json, conflitos, fidelidade, para_reativar, resumo_do_dia, Atendimento,
    HOJE_DEMO,
};

pub const AGENDA_JSON: &str = include_str!("../exemplo/agenda.json");

pub fn agenda_demo() -> Vec<Atendimento> {
    agenda_do_json(&json::analisar(AGENDA_JSON).expect("exemplo/agenda.json válido"))
        .expect("agenda da demo")
}

/// JSON completo da demo: agenda do dia, faturamento, ocupação por
/// profissional, conflitos, fidelidade e clientes para reativar.
pub fn demo_json() -> String {
    let agenda = agenda_demo();
    let dia = resumo_do_dia(&agenda, HOJE_DEMO).expect("resumo da demo");
    let conflitos: Vec<String> = conflitos(&agenda).iter().map(|c| c.json()).collect();
    let fidelidade: Vec<String> = fidelidade(&agenda, HOJE_DEMO)
        .expect("fidelidade da demo")
        .iter()
        .map(|f| f.json())
        .collect();
    let reativar: Vec<String> = para_reativar(&agenda, HOJE_DEMO)
        .expect("reativar da demo")
        .iter()
        .map(|f| f.json())
        .collect();
    let historico: Vec<String> = agenda.iter().map(|a| a.json()).collect();
    format!(
        "{{\"hoje\":{},\"dia\":{},\"conflitos\":[{}],\"fidelidade\":[{}],\"para_reativar\":[{}],\"historico\":[{}]}}",
        escapar(HOJE_DEMO),
        dia.json(),
        conflitos.join(","),
        fidelidade.join(","),
        reativar.join(","),
        historico.join(","),
    )
}
