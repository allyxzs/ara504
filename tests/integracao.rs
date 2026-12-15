use ara504::exemplo::{agenda_demo, demo_json, AGENDA_JSON};
use ara504::grafico::grafico_svg;
use ara504::json;
use ara504::nucleo::{
    agenda_do_json, conflitos, dias_desde_epoch, fidelidade, hora, minutos, nivel,
    para_reativar, resumo_do_dia, testar_agendamento, Atendimento, HOJE_DEMO,
};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

fn atendimento(cliente: &str, profissional: &str, inicio: &str, dur: u32) -> Atendimento {
    Atendimento {
        cliente: cliente.into(),
        procedimento: "escova".into(),
        profissional: profissional.into(),
        data: HOJE_DEMO.into(),
        inicio: inicio.into(),
        duracao_min: dur,
        preco: 90.0,
        status: "agendado".into(),
    }
}

#[test]
fn horas_e_datas() {
    assert_eq!(minutos("09:30").unwrap(), 570);
    assert_eq!(hora(570), "09:30");
    assert!(minutos("24:00").is_err());
    assert!(minutos("9h30").is_err());
    assert_eq!(
        dias_desde_epoch("2026-12-15").unwrap() - dias_desde_epoch("2026-09-22").unwrap(),
        84
    );
    assert!(dias_desde_epoch("15/12/2026").is_err());
}

#[test]
fn agenda_da_demo() {
    let agenda = agenda_demo();
    assert_eq!(agenda.len(), 28);
    let dia = resumo_do_dia(&agenda, HOJE_DEMO).unwrap();
    assert_eq!((dia.atendimentos, dia.concluidos, dia.agendados), (8, 2, 6));
    assert_eq!(dia.cancelados_ou_faltas, 1);
    assert_eq!(dia.faturamento_realizado, 210.0);
    assert_eq!(dia.faturamento_previsto, 920.0);
    let ocupacao: Vec<(&str, u32, f64)> = dia
        .por_profissional
        .iter()
        .map(|(n, m, p)| (n.as_str(), *m, *p))
        .collect();
    assert_eq!(
        ocupacao,
        vec![("Camila", 180, 37.5), ("Lívia", 240, 50.0), ("Rafa", 75, 15.6)]
    );
}

#[test]
fn conflito_da_demo_e_da_livia() {
    let achados = conflitos(&agenda_demo());
    assert_eq!(achados.len(), 1);
    assert_eq!(achados[0].tipo, "profissional");
    assert_eq!(achados[0].quem, "Lívia");
    assert!(achados[0].a.contains("Júlia Prado"));
    assert!(achados[0].b.contains("Renata Alves"));
}

#[test]
fn encostar_no_fim_nao_e_conflito() {
    // Marina termina 10:00 com a Lívia; Júlia começa 10:00: sem conflito.
    let agenda = vec![
        atendimento("Marina Costa", "Lívia", "09:00", 60),
        atendimento("Júlia Prado", "Lívia", "10:00", 120),
    ];
    assert!(conflitos(&agenda).is_empty());
}

#[test]
fn conflito_de_cliente_em_duas_cadeiras() {
    let agenda = vec![
        atendimento("Ana Beatriz", "Lívia", "14:00", 60),
        atendimento("Ana Beatriz", "Camila", "14:30", 45),
    ];
    let achados = conflitos(&agenda);
    assert_eq!(achados.len(), 1);
    assert_eq!(achados[0].tipo, "cliente");
}

#[test]
fn cancelado_nao_ocupa_cadeira() {
    let mut cancelado = atendimento("Carla Nunes", "Lívia", "15:00", 45);
    cancelado.status = "cancelado".into();
    let agenda = vec![cancelado, atendimento("Outra", "Lívia", "15:15", 45)];
    assert!(conflitos(&agenda).is_empty());
    let dia = resumo_do_dia(&agenda, HOJE_DEMO).unwrap();
    assert_eq!(dia.por_profissional[0].1, 45);
}

#[test]
fn niveis_do_cartao() {
    assert_eq!(nivel(0), ("Bronze", 500));
    assert_eq!(nivel(500), ("Prata", 500));
    assert_eq!(nivel(940), ("Prata", 60));
    assert_eq!(nivel(1000), ("Ouro", 0));
}

#[test]
fn fidelidade_da_demo() {
    let ranking = fidelidade(&agenda_demo(), HOJE_DEMO).unwrap();
    assert_eq!(ranking[0].cliente, "Júlia Prado");
    assert_eq!((ranking[0].visitas, ranking[0].pontos), (3, 940));
    assert_eq!(ranking[0].nivel, "Prata");
    assert_eq!(ranking[1].cliente, "Marina Costa");
    assert_eq!((ranking[1].visitas, ranking[1].pontos), (5, 890));
    // quem só tem agendamento (sem concluído) não entra no cartão
    assert!(!ranking.iter().any(|f| f.cliente == "Fernanda Dias"));
}

#[test]
fn para_reativar_da_demo() {
    let lista = para_reativar(&agenda_demo(), HOJE_DEMO).unwrap();
    let nomes: Vec<(&str, i64)> = lista
        .iter()
        .map(|f| (f.cliente.as_str(), f.dias_sem_voltar))
        .collect();
    assert_eq!(nomes, vec![("Vera Lúcia", 84), ("Marta Vieira", 63)]);
    // Sofia e Renata também sumiram, mas têm horário hoje: fora da lista.
    assert!(!lista.iter().any(|f| f.cliente == "Sofia Melo"));
}

#[test]
fn testar_horario_livre_e_ocupado() {
    let agenda = agenda_demo();
    let (fim, achados) =
        testar_agendamento(&agenda, &atendimento("Nova", "Rafa", "12:00", 45)).unwrap();
    assert_eq!(fim, "12:45");
    assert!(achados.is_empty());
    // 11:00–12:00 com a Lívia bate na Júlia (10:00–12:00) e na Renata
    // (11:30–12:30): dois conflitos, não um.
    let (_, achados) =
        testar_agendamento(&agenda, &atendimento("Nova", "Lívia", "11:00", 60)).unwrap();
    assert_eq!(achados.len(), 2);
}

#[test]
fn atendimento_invalido_e_erro() {
    let v = json::analisar(
        r#"[{"cliente":"X","procedimento":"corte","profissional":"Rafa",
             "data":"2026-12-15","inicio":"10:00","duracao_min":45,
             "preco":110,"status":"voando"}]"#,
    )
    .unwrap();
    assert!(agenda_do_json(&v).is_err());
    let mut tarde = atendimento("X", "Rafa", "23:30", 60);
    tarde.status = "agendado".into();
    assert!(testar_agendamento(&[], &tarde).is_err());
}

#[test]
fn demo_e_grafico_deterministicos() {
    assert_eq!(demo_json(), demo_json());
    assert!(demo_json().contains("\"faturamento_previsto\":920.00"));
    let svg = grafico_svg();
    assert_eq!(svg, grafico_svg());
    let asset = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/grafico.svg"
    ))
    .unwrap();
    assert_eq!(svg, asset);
    // o exemplo embutido é o arquivo de exemplo/
    assert!(AGENDA_JSON.contains("Marina Costa"));
}

struct Servidor(Child, u16);

impl Drop for Servidor {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

fn subir_servidor() -> Servidor {
    let porta = 15040 + (std::process::id() % 400) as u16;
    let filho = Command::new(env!("CARGO_BIN_EXE_ara504"))
        .args(["serve", &porta.to_string()])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("subir servidor");
    for _ in 0..50 {
        if TcpStream::connect(("127.0.0.1", porta)).is_ok() {
            return Servidor(filho, porta);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    panic!("servidor não subiu na porta {porta}");
}

fn requisitar(porta: u16, pedido: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", porta)).unwrap();
    stream.write_all(pedido.as_bytes()).unwrap();
    let mut resposta = String::new();
    stream.read_to_string(&mut resposta).unwrap();
    resposta
}

#[test]
fn servidor_health_pagina_demo_e_post() {
    let servidor = subir_servidor();
    let porta = servidor.1;

    let health = requisitar(porta, "GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("200 OK"), "{health}");
    assert!(health.contains("\"agente\":\"ara504\""));
    assert!(health.contains("\"porta\":5040"));

    let pagina = requisitar(porta, "GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(pagina.contains("espelho de camarim"));
    assert!(pagina.contains("Cartão fidelidade"));

    let demo = requisitar(porta, "GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("\"faturamento_realizado\":210.00"));

    let corpo = r#"{"cliente":"Nova","procedimento":"escova","profissional":"Lívia","data":"2026-12-15","inicio":"11:00","duracao_min":60,"preco":90,"status":"agendado"}"#;
    let post = requisitar(
        porta,
        &format!(
            "POST /api/agendar HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
            corpo.len(),
            corpo
        ),
    );
    assert!(post.contains("\"livre\":false"), "{post}");
}
