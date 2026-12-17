use ara1013::{de_json, demo_json, grafico_svg, Riscos};
use ara1013::pagina::PAGINA;
#[test] fn demo_risco() { let r=Riscos::demo(); assert_eq!(r.risco(),59.0); assert_eq!(r.nivel(),"high"); }
#[test] fn prevencao_e_semaforo() {
    let r=Riscos::demo(); assert!(r.prevencao().contains(&"containment-booms"));
    assert_eq!(Riscos::semaforo(72.0),"#ef4444"); assert_eq!(Riscos::semaforo(10.0),"#22c55e");
}
#[test] fn clamp_e_json() {
    let r=de_json("{\"derramamento\":150,\"tempestade\":10}");
    assert_eq!(r.derramamento,100.0); assert_eq!(r.tempestade,10.0);
    assert!(demo_json().contains("\"agente\":\"ara1013\""));
}
#[test] fn grafico_deterministico() { let s=grafico_svg(); assert!(s.starts_with("<svg")); assert_eq!(s,grafico_svg()); }
#[test] fn trilingue() {
    for k in KEYS { assert!(PAGINA.matches(&format!("\"{}\":",k)).count()>=3, "{}", k); }
    for s in ["data-lang=\"en\"","data-lang=\"pt\"","data-lang=\"es\"","localStorage","ara1013-lang"] { assert!(PAGINA.contains(s), "{}", s); }
}
#[test] fn readmes() {
    for f in ["README.md","README.pt-BR.md","README.es.md"] {
        let txt=std::fs::read_to_string(f).unwrap();
        for l in ["README.md","README.pt-BR.md","README.es.md","assets/demo.gif"] { assert!(txt.contains(l),"{} {}",f,l); }
    }
}
const KEYS: &[&str] = &["title", "slogan", "run", "score", "spill", "acid", "fish", "storm", "prevention", "level", "local", "limits", "demo", "matrix"];
