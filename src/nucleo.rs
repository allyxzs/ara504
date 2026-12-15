//! Núcleo do ARA 504 Beleza & Estética — agenda, procedimentos e
//! fidelização de clientes de um salão/estúdio, 100% local.
//!
//! Ressalva honesta: isto é organização de agenda e de relacionamento com
//! clientes. Não orienta, indica nem avalia procedimento estético ou de
//! saúde — isso é com o profissional responsável, presencialmente.

use crate::json::{escapar, Valor};

pub const VERSAO: &str = "1.0.0";
pub const HOJE_DEMO: &str = "2026-12-15";
pub const JORNADA_MIN: u32 = 480; // 8h de cadeira por profissional
pub const STATUS: [&str; 4] = ["agendado", "concluido", "cancelado", "faltou"];

#[derive(Debug, Clone, PartialEq)]
pub struct Atendimento {
    pub cliente: String,
    pub procedimento: String,
    pub profissional: String,
    pub data: String,
    pub inicio: String, // "HH:MM"
    pub duracao_min: u32,
    pub preco: f64,
    pub status: String,
}

impl Atendimento {
    pub fn inicio_min(&self) -> u32 {
        minutos(&self.inicio).unwrap_or(0)
    }
    pub fn fim_min(&self) -> u32 {
        self.inicio_min() + self.duracao_min
    }
    pub fn fim(&self) -> String {
        hora(self.fim_min())
    }
    /// Ocupa a cadeira: agendado ou já concluído (cancelado/faltou, não).
    pub fn ocupa(&self) -> bool {
        self.status == "agendado" || self.status == "concluido"
    }
    pub fn json(&self) -> String {
        format!(
            "{{\"cliente\":{},\"procedimento\":{},\"profissional\":{},\"data\":{},\"inicio\":{},\"fim\":{},\"duracao_min\":{},\"preco\":{},\"status\":{}}}",
            escapar(&self.cliente),
            escapar(&self.procedimento),
            escapar(&self.profissional),
            escapar(&self.data),
            escapar(&self.inicio),
            escapar(&self.fim()),
            self.duracao_min,
            fmt_dinheiro(self.preco),
            escapar(&self.status),
        )
    }
}

/// "09:30" -> 570. Erro se fora de 00:00–23:59.
pub fn minutos(hhmm: &str) -> Result<u32, String> {
    let (h, m) = hhmm
        .split_once(':')
        .ok_or_else(|| format!("hora inválida (esperado HH:MM): {hhmm:?}"))?;
    let h: u32 = h.parse().map_err(|_| format!("hora inválida: {hhmm:?}"))?;
    let m: u32 = m.parse().map_err(|_| format!("hora inválida: {hhmm:?}"))?;
    if h > 23 || m > 59 {
        return Err(format!("hora inválida: {hhmm:?}"));
    }
    Ok(h * 60 + m)
}

pub fn hora(min: u32) -> String {
    format!("{:02}:{:02}", min / 60, min % 60)
}

/// Dias desde 1970-01-01 (algoritmo civil de Howard Hinnant).
pub fn dias_desde_epoch(data: &str) -> Result<i64, String> {
    let partes: Vec<&str> = data.split('-').collect();
    if partes.len() != 3 {
        return Err(format!("data inválida (esperado AAAA-MM-DD): {data:?}"));
    }
    let ano: i64 = partes[0].parse().map_err(|_| format!("data inválida: {data:?}"))?;
    let mes: i64 = partes[1].parse().map_err(|_| format!("data inválida: {data:?}"))?;
    let dia: i64 = partes[2].parse().map_err(|_| format!("data inválida: {data:?}"))?;
    if !(1..=12).contains(&mes) || !(1..=31).contains(&dia) {
        return Err(format!("data inválida: {data:?}"));
    }
    let y = if mes <= 2 { ano - 1 } else { ano };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (mes + 9) % 12;
    let doy = (153 * mp + 2) / 5 + dia - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Ok(era * 146097 + doe - 719468)
}

pub fn fmt1(v: f64) -> String {
    format!("{v:.1}")
}

pub fn fmt_dinheiro(v: f64) -> String {
    format!("{:.2}", (v * 100.0).round() / 100.0)
}

fn texto_obrigatorio(v: &Valor, chave: &str) -> Result<String, String> {
    v.get(chave)
        .and_then(|x| x.texto())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .ok_or_else(|| format!("atendimento sem '{chave}'"))
}

pub fn atendimento_do_json(v: &Valor) -> Result<Atendimento, String> {
    let a = Atendimento {
        cliente: texto_obrigatorio(v, "cliente")?,
        procedimento: texto_obrigatorio(v, "procedimento")?,
        profissional: texto_obrigatorio(v, "profissional")?,
        data: texto_obrigatorio(v, "data")?,
        inicio: texto_obrigatorio(v, "inicio")?,
        duracao_min: v
            .get("duracao_min")
            .and_then(|x| x.numero())
            .ok_or("atendimento sem 'duracao_min'")? as u32,
        preco: v.get("preco").and_then(|x| x.numero()).unwrap_or(0.0),
        status: v
            .get("status")
            .and_then(|x| x.texto())
            .unwrap_or("agendado")
            .to_string(),
    };
    validar(&a)?;
    Ok(a)
}

pub fn validar(a: &Atendimento) -> Result<(), String> {
    dias_desde_epoch(&a.data)?;
    minutos(&a.inicio)?;
    if a.duracao_min == 0 || a.duracao_min > 12 * 60 {
        return Err(format!(
            "duração inválida para {}: {} min",
            a.cliente, a.duracao_min
        ));
    }
    if a.fim_min() > 24 * 60 {
        return Err(format!("atendimento de {} passa da meia-noite", a.cliente));
    }
    if a.preco < 0.0 {
        return Err(format!("preço negativo para {}", a.cliente));
    }
    if !STATUS.contains(&a.status.as_str()) {
        return Err(format!(
            "status inválido: {:?} (use {})",
            a.status,
            STATUS.join(", ")
        ));
    }
    Ok(())
}

pub fn agenda_do_json(v: &Valor) -> Result<Vec<Atendimento>, String> {
    let lista = match v {
        Valor::Lista(l) => l.clone(),
        _ => v
            .get("atendimentos")
            .and_then(|x| x.lista())
            .map(|l| l.to_vec())
            .ok_or("informe uma lista de atendimentos ou {atendimentos: [...]}")?,
    };
    lista.iter().map(atendimento_do_json).collect()
}

fn sobrepoe(a: &Atendimento, b: &Atendimento) -> bool {
    a.data == b.data && a.inicio_min() < b.fim_min() && b.inicio_min() < a.fim_min()
}

#[derive(Debug, Clone, PartialEq)]
pub struct Conflito {
    pub tipo: String, // "profissional" ou "cliente"
    pub quem: String,
    pub data: String,
    pub a: String, // "cliente · procedimento · HH:MM–HH:MM"
    pub b: String,
}

impl Conflito {
    pub fn json(&self) -> String {
        format!(
            "{{\"tipo\":{},\"quem\":{},\"data\":{},\"a\":{},\"b\":{}}}",
            escapar(&self.tipo),
            escapar(&self.quem),
            escapar(&self.data),
            escapar(&self.a),
            escapar(&self.b),
        )
    }
}

fn rotulo(a: &Atendimento) -> String {
    format!(
        "{} · {} · {}–{}",
        a.cliente,
        a.procedimento,
        a.inicio,
        a.fim()
    )
}

/// Conflitos de horário: mesmo profissional com dois atendimentos ao mesmo
/// tempo, ou mesma cliente em duas cadeiras ao mesmo tempo. Encostar no
/// fim do anterior (fim == início) não é conflito.
pub fn conflitos(agenda: &[Atendimento]) -> Vec<Conflito> {
    let ativos: Vec<&Atendimento> = agenda.iter().filter(|a| a.ocupa()).collect();
    let mut achados = Vec::new();
    for i in 0..ativos.len() {
        for j in (i + 1)..ativos.len() {
            let (a, b) = (ativos[i], ativos[j]);
            if !sobrepoe(a, b) {
                continue;
            }
            if a.profissional == b.profissional {
                achados.push(Conflito {
                    tipo: "profissional".into(),
                    quem: a.profissional.clone(),
                    data: a.data.clone(),
                    a: rotulo(a),
                    b: rotulo(b),
                });
            } else if a.cliente == b.cliente {
                achados.push(Conflito {
                    tipo: "cliente".into(),
                    quem: a.cliente.clone(),
                    data: a.data.clone(),
                    a: rotulo(a),
                    b: rotulo(b),
                });
            }
        }
    }
    achados.sort_by(|x, y| (&x.data, &x.quem, &x.a).cmp(&(&y.data, &y.quem, &y.a)));
    achados
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResumoDia {
    pub data: String,
    pub atendimentos: usize,
    pub concluidos: usize,
    pub agendados: usize,
    pub cancelados_ou_faltas: usize,
    pub faturamento_realizado: f64,
    pub faturamento_previsto: f64,
    pub por_profissional: Vec<(String, u32, f64)>, // nome, minutos, ocupação %
    pub agenda: Vec<Atendimento>,
}

impl ResumoDia {
    pub fn json(&self) -> String {
        let profissionais: Vec<String> = self
            .por_profissional
            .iter()
            .map(|(nome, min, pct)| {
                format!(
                    "{{\"profissional\":{},\"minutos_ocupados\":{},\"ocupacao_pct\":{}}}",
                    escapar(nome),
                    min,
                    fmt1(*pct)
                )
            })
            .collect();
        let agenda: Vec<String> = self.agenda.iter().map(|a| a.json()).collect();
        format!(
            "{{\"data\":{},\"atendimentos\":{},\"concluidos\":{},\"agendados\":{},\"cancelados_ou_faltas\":{},\"faturamento_realizado\":{},\"faturamento_previsto\":{},\"por_profissional\":[{}],\"agenda\":[{}]}}",
            escapar(&self.data),
            self.atendimentos,
            self.concluidos,
            self.agendados,
            self.cancelados_ou_faltas,
            fmt_dinheiro(self.faturamento_realizado),
            fmt_dinheiro(self.faturamento_previsto),
            profissionais.join(","),
            agenda.join(","),
        )
    }
}

pub fn resumo_do_dia(agenda: &[Atendimento], data: &str) -> Result<ResumoDia, String> {
    dias_desde_epoch(data)?;
    let do_dia: Vec<Atendimento> = agenda
        .iter()
        .filter(|a| a.data == data)
        .cloned()
        .collect();
    let mut ordenada = do_dia.clone();
    ordenada.sort_by(|a, b| {
        (a.inicio_min(), &a.profissional, &a.cliente)
            .cmp(&(b.inicio_min(), &b.profissional, &b.cliente))
    });
    let concluidos: Vec<&Atendimento> =
        do_dia.iter().filter(|a| a.status == "concluido").collect();
    let agendados: Vec<&Atendimento> =
        do_dia.iter().filter(|a| a.status == "agendado").collect();
    let mut nomes: Vec<String> = Vec::new();
    for a in do_dia.iter().filter(|a| a.ocupa()) {
        if !nomes.contains(&a.profissional) {
            nomes.push(a.profissional.clone());
        }
    }
    nomes.sort();
    let por_profissional = nomes
        .iter()
        .map(|nome| {
            let minutos: u32 = do_dia
                .iter()
                .filter(|a| a.ocupa() && &a.profissional == nome)
                .map(|a| a.duracao_min)
                .sum();
            (
                nome.clone(),
                minutos,
                (1000.0 * minutos as f64 / JORNADA_MIN as f64).round() / 10.0,
            )
        })
        .collect();
    Ok(ResumoDia {
        data: data.to_string(),
        atendimentos: concluidos.len() + agendados.len(),
        concluidos: concluidos.len(),
        agendados: agendados.len(),
        cancelados_ou_faltas: do_dia.len() - concluidos.len() - agendados.len(),
        faturamento_realizado: concluidos.iter().map(|a| a.preco).sum(),
        faturamento_previsto: agendados.iter().map(|a| a.preco).sum(),
        por_profissional,
        agenda: ordenada,
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct Fidelidade {
    pub cliente: String,
    pub visitas: usize,
    pub total_gasto: f64,
    pub pontos: u32,
    pub nivel: String,
    pub faltam_pontos: u32,
    pub ultima_visita: String,
    pub dias_sem_voltar: i64,
    pub tem_agendamento: bool,
}

impl Fidelidade {
    pub fn json(&self) -> String {
        format!(
            "{{\"cliente\":{},\"visitas\":{},\"total_gasto\":{},\"pontos\":{},\"nivel\":{},\"faltam_pontos\":{},\"ultima_visita\":{},\"dias_sem_voltar\":{},\"tem_agendamento\":{}}}",
            escapar(&self.cliente),
            self.visitas,
            fmt_dinheiro(self.total_gasto),
            self.pontos,
            escapar(&self.nivel),
            self.faltam_pontos,
            escapar(&self.ultima_visita),
            self.dias_sem_voltar,
            self.tem_agendamento,
        )
    }
}

/// Níveis do cartão fidelidade: 1 ponto por real gasto em atendimentos
/// concluídos. Bronze < 500, Prata 500–999, Ouro ≥ 1000.
pub fn nivel(pontos: u32) -> (&'static str, u32) {
    if pontos >= 1000 {
        ("Ouro", 0)
    } else if pontos >= 500 {
        ("Prata", 1000 - pontos)
    } else {
        ("Bronze", 500 - pontos)
    }
}

pub fn fidelidade(agenda: &[Atendimento], hoje: &str) -> Result<Vec<Fidelidade>, String> {
    let hoje_dias = dias_desde_epoch(hoje)?;
    let mut clientes: Vec<String> = Vec::new();
    for a in agenda {
        if !clientes.contains(&a.cliente) {
            clientes.push(a.cliente.clone());
        }
    }
    let mut saida = Vec::new();
    for cliente in clientes {
        let concluidos: Vec<&Atendimento> = agenda
            .iter()
            .filter(|a| a.cliente == cliente && a.status == "concluido")
            .collect();
        if concluidos.is_empty() {
            continue;
        }
        let total: f64 = concluidos.iter().map(|a| a.preco).sum();
        let pontos = total.round() as u32;
        let (nivel, faltam) = nivel(pontos);
        let ultima = concluidos.iter().map(|a| a.data.as_str()).max().unwrap();
        saida.push(Fidelidade {
            cliente: cliente.clone(),
            visitas: concluidos.len(),
            total_gasto: total,
            pontos,
            nivel: nivel.to_string(),
            faltam_pontos: faltam,
            ultima_visita: ultima.to_string(),
            dias_sem_voltar: hoje_dias - dias_desde_epoch(ultima)?,
            tem_agendamento: agenda.iter().any(|a| {
                a.cliente == cliente && a.status == "agendado" && a.data.as_str() >= hoje
            }),
        });
    }
    saida.sort_by(|a, b| b.pontos.cmp(&a.pontos).then(a.cliente.cmp(&b.cliente)));
    Ok(saida)
}

/// Clientes para reativar: última visita há mais de 45 dias e sem
/// agendamento futuro — um convite gentil, não uma cobrança.
pub fn para_reativar(agenda: &[Atendimento], hoje: &str) -> Result<Vec<Fidelidade>, String> {
    Ok(fidelidade(agenda, hoje)?
        .into_iter()
        .filter(|f| f.dias_sem_voltar > 45 && !f.tem_agendamento)
        .collect())
}

/// Testa um pedido novo contra a agenda: fim calculado e conflitos.
pub fn testar_agendamento(
    agenda: &[Atendimento],
    pedido: &Atendimento,
) -> Result<(String, Vec<Conflito>), String> {
    validar(pedido)?;
    let mut com_pedido: Vec<Atendimento> = agenda.to_vec();
    com_pedido.push(pedido.clone());
    let achados: Vec<Conflito> = conflitos(&com_pedido)
        .into_iter()
        .filter(|c| c.a.contains(&pedido.cliente) || c.b.contains(&pedido.cliente))
        .collect();
    Ok((pedido.fim(), achados))
}
