//! Gráfico SVG da ocupação das cadeiras no dia da demo, gerado pelo
//! próprio código do agente (determinístico byte a byte).

use crate::exemplo::agenda_demo;
use crate::nucleo::{resumo_do_dia, HOJE_DEMO, JORNADA_MIN};

pub fn grafico_svg() -> String {
    let dia = resumo_do_dia(&agenda_demo(), HOJE_DEMO).expect("resumo da demo");
    let cores = ["#b3546e", "#2e6f5e", "#c9a86a", "#7a4a2b"];
    let mut svg = String::new();
    svg.push_str(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"340\" \
         viewBox=\"0 0 820 340\">\n",
    );
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#fdf6ee\"/>\n");
    svg.push_str(
        "<text x=\"410\" y=\"36\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"22\" fill=\"#4a2c35\">ARA 504 Beleza &amp; Estética — ocupação \
         das cadeiras</text>\n",
    );
    svg.push_str(&format!(
        "<text x=\"410\" y=\"58\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"13\" fill=\"#8a6a72\">dia da demo (2026-12-15) · jornada de {}h \
         por profissional · gerado pelo próprio código</text>\n",
        JORNADA_MIN / 60
    ));
    for (i, (nome, minutos, pct)) in dia.por_profissional.iter().enumerate() {
        let y = 92 + i * 62;
        let largura = 500.0 * *minutos as f64 / JORNADA_MIN as f64;
        svg.push_str(&format!(
            "<text x=\"160\" y=\"{}\" text-anchor=\"end\" font-family=\"Georgia,serif\" \
             font-size=\"17\" fill=\"#4a2c35\">{}</text>\n",
            y + 24,
            nome
        ));
        svg.push_str(&format!(
            "<rect x=\"172\" y=\"{y}\" width=\"500\" height=\"34\" fill=\"#f0e2d4\"/>\n"
        ));
        svg.push_str(&format!(
            "<rect x=\"172\" y=\"{y}\" width=\"{largura:.1}\" height=\"34\" \
             fill=\"{}\"/>\n",
            cores[i % cores.len()]
        ));
        svg.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"Georgia,serif\" font-size=\"16\" \
             font-weight=\"bold\" fill=\"#4a2c35\">{} min ({}%)</text>\n",
            182.0 + largura,
            y + 24,
            minutos,
            format!("{pct:.1}").replace('.', ",")
        ));
    }
    svg.push_str(
        "<text x=\"410\" y=\"322\" text-anchor=\"middle\" font-family=\"Georgia,serif\" \
         font-size=\"12\" fill=\"#8a6a72\">minutos de cadeira ocupados no dia \
         (agendados + concluídos; cancelados não contam)</text>\n",
    );
    svg.push_str("</svg>\n");
    svg
}
