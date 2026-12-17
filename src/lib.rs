//! ARA 1013 Ocean Guardian core: risk matrix + prevention (no external crates).
pub const PORTA: u16 = 10130;
pub const VERSAO: &str = "1.0.0";
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Riscos { pub derramamento: f64, pub acidificacao: f64, pub sobrepesca: f64, pub tempestade: f64 }
impl Riscos {
    pub fn demo() -> Self { Self { derramamento: 72.0, acidificacao: 55.0, sobrepesca: 64.0, tempestade: 38.0 } }
    fn clamp(v: f64) -> f64 { v.clamp(0.0, 100.0) }
    pub fn normalizado(self) -> Self { Self { derramamento: Self::clamp(self.derramamento), acidificacao: Self::clamp(self.acidificacao), sobrepesca: Self::clamp(self.sobrepesca), tempestade: Self::clamp(self.tempestade) } }
    pub fn risco(&self) -> f64 {
        let r = self.normalizado();
        ((r.derramamento*0.30 + r.acidificacao*0.25 + r.sobrepesca*0.25 + r.tempestade*0.20)*10.0).round()/10.0
    }
    pub fn nivel(&self) -> &'static str { let s=self.risco(); if s>=70.0 {"critical"} else if s>=50.0 {"high"} else if s>=30.0 {"moderate"} else {"low"} }
    pub fn semaforo(v: f64) -> &'static str { if v>=70.0 {"#ef4444"} else if v>=45.0 {"#f59e0b"} else {"#22c55e"} }
    pub fn prevencao(&self) -> Vec<&'static str> {
        let r=self.normalizado(); let mut p=Vec::new();
        if r.derramamento>=45.0 { p.push("containment-booms"); p.push("port-inspection"); }
        if r.acidificacao>=45.0 { p.push("co2-monitoring"); p.push("shellfish-refuges"); }
        if r.sobrepesca>=45.0 { p.push("quota-review"); p.push("marine-reserve"); }
        if r.tempestade>=45.0 { p.push("storm-shelters"); p.push("fleet-warning"); }
        if p.is_empty() { p.push("routine-monitoring"); }
        p
    }
    pub fn json(&self) -> String {
        let r=self.normalizado();
        format!("{{\"agente\":\"ara1013\",\"referencia\":\"2026-12-17\",\"entrada\":{{\"derramamento\":{},\"acidificacao\":{},\"sobrepesca\":{},\"tempestade\":{}}},\"risco\":{},\"nivel\":\"{}\",\"semaforos\":{{\"derramamento\":\"{}\",\"acidificacao\":\"{}\",\"sobrepesca\":\"{}\",\"tempestade\":\"{}\"}},\"prevencao\":[{}]}}",
            num(r.derramamento),num(r.acidificacao),num(r.sobrepesca),num(r.tempestade),num(self.risco()),self.nivel(),
            Self::semaforo(r.derramamento),Self::semaforo(r.acidificacao),Self::semaforo(r.sobrepesca),Self::semaforo(r.tempestade),
            self.prevencao().iter().map(|p|format!("\"{}\"",p)).collect::<Vec<_>>().join(","))
    }
}
pub fn num(v: f64) -> String { if v.fract()==0.0 { format!("{}", v as i64) } else { format!("{:.1}", v) } }
pub fn extrair(json: &str, chave: &str, padrao: f64) -> f64 {
    let pat = format!("\"{}\"", chave);
    if let Some(i) = json.find(&pat) {
        let resto = &json[i+pat.len()..];
        if let Some(j) = resto.find(':') {
            let s: String = resto[j+1..].chars().skip_while(|c| c.is_whitespace())
                .take_while(|c| c.is_ascii_digit() || *c=='.' || *c=='-').collect();
            if let Ok(v) = s.parse::<f64>() { return v; }
        }
    }
    padrao
}
pub fn de_json(json: &str) -> Riscos {
    let d = Riscos::demo();
    Riscos { derramamento: extrair(json,"derramamento",d.derramamento),
             acidificacao: extrair(json,"acidificacao",d.acidificacao),
             sobrepesca: extrair(json,"sobrepesca",d.sobrepesca),
             tempestade: extrair(json,"tempestade",d.tempestade) }.normalizado()
}
pub fn demo_json() -> String { Riscos::demo().json() }
pub fn grafico_svg() -> String {
    let r = Riscos::demo();
    let itens = [("Spill",r.derramamento),("Acidification",r.acidificacao),("Overfishing",r.sobrepesca),("Storm",r.tempestade)];
    let mut s = String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 640 350\"><rect width=\"640\" height=\"350\" fill=\"#12060a\"/><text x=\"60\" y=\"40\" fill=\"#eef2ff\" font-family=\"sans-serif\" font-size=\"22\" font-weight=\"bold\">Ocean risk matrix (0-100)</text>");
    for (i,(nome,v)) in itens.iter().enumerate() {
        let h = (240.0*v/100.0).round() as i64; let x = 60 + i*140;
        s += &format!("<rect x=\"{}\" y=\"{}\" width=\"80\" height=\"{}\" rx=\"8\" fill=\"{}\"/><text x=\"{}\" y=\"325\" text-anchor=\"middle\" fill=\"#eef2ff\" font-family=\"sans-serif\" font-size=\"14\">{}</text><text x=\"{}\" y=\"{}\" text-anchor=\"middle\" fill=\"#fecdd3\" font-family=\"sans-serif\" font-size=\"14\">{}</text>",
            x, 300-h, h, Riscos::semaforo(*v), x+40, nome, x+40, 290-h, num(*v));
    }
    s += "</svg>\n"; s
}

pub mod pagina;
