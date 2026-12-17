use ara1319::demo::DEMO_JSON;
use ara1319::grafico::grafico_svg;
use ara1319::json::{parse, Value};
use ara1319::nucleo::{parse_input, plan, plan_json};
use ara1319::web::{handle, health_json, PAGINA};

#[test]
fn demo_selection_fills_slots_with_variety() {
    let r = plan_json(DEMO_JSON, "en").unwrap();
    assert_eq!(r.total, 9);
    assert_eq!(r.items.len(), 6);
    assert_eq!(r.unusable, 1);
    assert!(r.score >= 60, "score {}", r.score);
    assert!(r.palette.len() >= 5);
}

#[test]
fn demo_is_deterministic() {
    let a = plan_json(DEMO_JSON, "en").unwrap().to_value().to_json();
    let b = plan_json(DEMO_JSON, "en").unwrap().to_value().to_json();
    assert_eq!(a, b);
}

#[test]
fn unusable_never_selected_and_rights_warned() {
    let r = plan_json(DEMO_JSON, "en").unwrap();
    assert!(r.items.iter().all(|i| !i.title.contains("Brass key")));
    assert!(r.notes.iter().any(|n| n.contains("rights unknown") || n.contains("unusable")));
}

#[test]
fn missing_slots_alert() {
    let (slots, frags) = parse_input(
        r#"{"slots":4,"fragments":[{"title":"Only one","kind":"letter","theme":"x","era":"1950s","color":"sepia","rightsKnown":true}]}"#,
    ).unwrap();
    let r = plan(slots, &frags, "en");
    assert_eq!(r.items.len(), 1);
    assert_eq!(r.alerts, 3);
}

#[test]
fn languages_change_notes_and_details() {
    assert!(plan_json(DEMO_JSON, "pt").unwrap().notes.join(" ").contains("Paleta"));
    assert!(plan_json(DEMO_JSON, "es").unwrap().notes.join(" ").contains("Paleta"));
    assert!(plan_json(DEMO_JSON, "pt").unwrap().items[0].detail.contains("direitos"));
}

#[test]
fn invalid_input_errors() {
    assert!(plan_json("[]", "en").is_err());
    assert!(plan_json(r#"[{"kind":"letter"}]"#, "en").is_err());
    assert!(plan_json("not json", "en").is_err());
}

#[test]
fn chart_deterministic() {
    let s = grafico_svg();
    assert_eq!(s, grafico_svg());
    assert!(s.contains("<svg"));
}

#[test]
fn i18n_dictionaries_have_identical_keys() {
    let start = PAGINA.find("const I18N = ").unwrap() + "const I18N = ".len();
    let end = PAGINA[start..].find(";\nlet lang").unwrap() + start;
    let v = parse(&PAGINA[start..end]).unwrap();
    let keys = |lang: &str| -> Vec<String> {
        match v.get(lang) {
            Some(Value::Obj(pairs)) => {
                let mut k: Vec<String> = pairs.iter().map(|(k, _)| k.clone()).collect();
                k.sort();
                k
            }
            _ => panic!("missing {lang}"),
        }
    };
    assert_eq!(keys("pt"), keys("en"));
    assert_eq!(keys("es"), keys("en"));
    for frag in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                 "localStorage.getItem('ara1319-lang') || 'en'",
                 "localStorage.setItem('ara1319-lang'", "<html lang=\"en\">"] {
        assert!(PAGINA.contains(frag), "missing {frag}");
    }
}

#[test]
fn readmes_exist_and_cross_link() {
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let s = std::fs::read_to_string(format!("{root}/{f}")).unwrap();
        assert!(s.contains("README.pt-BR.md"), "{f}");
        assert!(s.contains("README.es.md"), "{f}");
        assert!(s.contains("assets/demo.gif"), "{f}");
    }
}

#[test]
fn api_health_demo_plan_404() {
    assert!(health_json().contains("\"porta\":13190"));
    let (status, _, body) = handle("GET", "/api/demo?lang=pt", "");
    assert_eq!(status, 200);
    assert!(body.contains("Paleta"));
    let (status, _, _) = handle("POST", "/api/plan", DEMO_JSON);
    assert_eq!(status, 200);
    let (status, _, _) = handle("POST", "/api/plan", "[]");
    assert_eq!(status, 400);
    let (status, _, _) = handle("GET", "/nope", "");
    assert_eq!(status, 404);
    let (status, _, body) = handle("GET", "/", "");
    assert_eq!(status, 200);
    assert!(body.contains("Personal Archive Atelier"));
}
