use ara1319::demo::DEMO_JSON;
use ara1319::grafico::grafico_svg;
use ara1319::nucleo::plan_json;
use ara1319::web::serve;
use std::process::exit;

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut lang = "en";
    let mut args: Vec<String> = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw[i] == "--lang" && i + 1 < raw.len() {
            if raw[i + 1] == "pt" || raw[i + 1] == "es" { lang = Box::leak(raw[i + 1].clone().into_boxed_str()); }
            i += 2;
        } else {
            args.push(raw[i].clone());
            i += 1;
        }
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("help");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" => println!("ara1319 1.0.0"),
            "demo" => println!("{}", plan_json(DEMO_JSON, lang)?.to_value().to_json()),
            "plan" => {
                let file = args.get(1).ok_or("usage: ara1319 plan <file.json> [--lang en|pt|es]")?;
                let src = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
                println!("{}", plan_json(&src, lang)?.to_value().to_json());
            }
            "grafico" => {
                let svg = grafico_svg();
                match args.get(1) {
                    Some(path) => std::fs::write(path, svg).map_err(|e| e.to_string())?,
                    None => print!("{svg}"),
                }
            }
            "serve" => serve().map_err(|e| e.to_string())?,
            _ => println!("ARA 1319 · Personal Archive Atelier\nusage: ara1319 demo|plan <file.json>|grafico [path]|serve|--version [--lang en|pt|es]"),
        }
        Ok(())
    })();
    if let Err(e) = result {
        eprintln!("error: {e}");
        exit(1);
    }
}
