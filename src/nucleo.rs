use crate::json::{parse, Value};
use std::collections::BTreeSet;

#[derive(Debug, Clone)]
pub struct Fragment {
    pub id: String, pub title: String, pub kind: String, pub theme: String,
    pub era: String, pub color: String, pub rights_known: bool, pub usable: bool,
}

#[derive(Debug, Clone)]
pub struct Item { pub id: String, pub title: String, pub detail: String, pub score: i64 }

#[derive(Debug, Clone)]
pub struct Resultado {
    pub total: usize, pub score: i64, pub alerts: usize,
    pub items: Vec<Item>, pub notes: Vec<String>,
    pub palette: Vec<String>, pub slots: usize, pub unusable: usize,
}

impl Resultado {
    pub fn to_value(&self) -> Value {
        Value::Obj(vec![
            ("agente".into(), Value::Str("ara1319".into())),
            ("total".into(), Value::Num(self.total as f64)),
            ("score".into(), Value::Num(self.score as f64)),
            ("alerts".into(), Value::Num(self.alerts as f64)),
            ("slots".into(), Value::Num(self.slots as f64)),
            ("unusable".into(), Value::Num(self.unusable as f64)),
            ("palette".into(), Value::Arr(self.palette.iter().cloned().map(Value::Str).collect())),
            ("items".into(), Value::Arr(self.items.iter().map(|i| Value::Obj(vec![
                ("id".into(), Value::Str(i.id.clone())),
                ("title".into(), Value::Str(i.title.clone())),
                ("detail".into(), Value::Str(i.detail.clone())),
                ("score".into(), Value::Num(i.score as f64)),
            ])).collect())),
            ("notes".into(), Value::Arr(self.notes.iter().cloned().map(Value::Str).collect())),
        ])
    }
}

fn str_field(v: &Value, key: &str, default: &str) -> String {
    v.get(key).and_then(|x| x.as_str()).unwrap_or(default).to_string()
}

pub fn parse_input(src: &str) -> Result<(usize, Vec<Fragment>), String> {
    let v = parse(src)?;
    let (slots, arr) = match &v {
        Value::Arr(a) => (6usize, a.clone()),
        Value::Obj(_) => {
            let slots = v.get("slots").and_then(|x| x.as_num()).unwrap_or(6.0);
            let arr = v.get("fragments").and_then(|x| x.as_arr()).cloned()
                .ok_or("expected {\"slots\": N, \"fragments\": [...]}")?;
            (slots.max(1.0) as usize, arr)
        }
        _ => return Err("expected an array of fragments or {slots, fragments}".into()),
    };
    if arr.is_empty() { return Err("no fragments given".into()); }
    let mut out = Vec::new();
    for (i, f) in arr.iter().enumerate() {
        let title = f.get("title").and_then(|x| x.as_str())
            .ok_or_else(|| format!("fragment {i}: missing title"))?;
        out.push(Fragment {
            id: str_field(f, "id", &format!("frag-{}", i + 1)),
            title: title.to_string(),
            kind: str_field(f, "kind", "misc"),
            theme: str_field(f, "theme", "misc"),
            era: str_field(f, "era", "unknown"),
            color: str_field(f, "color", "neutral"),
            rights_known: f.get("rightsKnown").and_then(|x| x.as_bool()).unwrap_or(false),
            usable: f.get("usable").and_then(|x| x.as_bool()).unwrap_or(true),
        });
    }
    Ok((slots, out))
}

struct Strs {
    rights_ok: &'static str, rights_bad: &'static str,
    palette: &'static str, kinds: &'static str, warn_rights: &'static str,
    warn_slots: &'static str, unusable: &'static str,
    step1: &'static str, step2: &'static str, step3: &'static str,
}

fn strs(lang: &str) -> Strs {
    match lang {
        "pt" => Strs {
            rights_ok: "direitos conhecidos", rights_bad: "direitos DESCONHECIDOS",
            palette: "Paleta da seleção", kinds: "Tipos na mesa",
            warn_rights: "{t}: direitos desconhecidos — confirme antes de expor ou vender a peça.",
            warn_slots: "Faltam fragmentos utilizáveis para {c} espaço(s); catalogue mais itens ou reduza os espaços.",
            unusable: "{c} fragmento(s) marcados como não utilizáveis ficaram fora da seleção.",
            step1: "1. Digitalize ou fotocopie os fragmentos selecionados; trabalhe só com cópias.",
            step2: "2. Monte a composição a seco, fotografando cada arranjo antes de colar.",
            step3: "3. Cole do fundo para a frente e anote no verso a origem de cada fragmento.",
        },
        "es" => Strs {
            rights_ok: "derechos conocidos", rights_bad: "derechos DESCONOCIDOS",
            palette: "Paleta de la selección", kinds: "Tipos en la mesa",
            warn_rights: "{t}: derechos desconocidos: confírmalos antes de exponer o vender la pieza.",
            warn_slots: "Faltan fragmentos utilizables para {c} hueco(s); cataloga más elementos o reduce los huecos.",
            unusable: "{c} fragmento(s) marcados como no utilizables quedaron fuera de la selección.",
            step1: "1. Escanea o fotocopia los fragmentos seleccionados; trabaja solo con copias.",
            step2: "2. Monta la composición en seco, fotografiando cada arreglo antes de pegar.",
            step3: "3. Pega del fondo hacia el frente y anota al dorso el origen de cada fragmento.",
        },
        _ => Strs {
            rights_ok: "rights known", rights_bad: "rights UNKNOWN",
            palette: "Selection palette", kinds: "Kinds on the table",
            warn_rights: "{t}: rights unknown — confirm before exhibiting or selling the piece.",
            warn_slots: "Not enough usable fragments for {c} slot(s); catalogue more items or reduce the slots.",
            unusable: "{c} fragment(s) marked unusable were left out of the selection.",
            step1: "1. Scan or photocopy the selected fragments; work with copies only.",
            step2: "2. Arrange the composition dry, photographing each layout before gluing.",
            step3: "3. Glue back to front and note each fragment's origin on the back.",
        },
    }
}

pub fn plan(slots: usize, fragments: &[Fragment], lang: &str) -> Resultado {
    let t = strs(lang);
    let mut kinds = BTreeSet::new();
    let mut themes = BTreeSet::new();
    let mut colors = BTreeSet::new();
    let mut eras = BTreeSet::new();
    let mut chosen: Vec<(Fragment, i64)> = Vec::new();
    let mut pool: Vec<Fragment> = fragments.iter().filter(|f| f.usable).cloned().collect();
    let unusable = fragments.len() - pool.len();
    while chosen.len() < slots && !pool.is_empty() {
        let gain = |f: &Fragment| -> i64 {
            (if kinds.contains(&f.kind) { 0 } else { 30 })
                + (if themes.contains(&f.theme) { 0 } else { 30 })
                + (if colors.contains(&f.color) { 0 } else { 15 })
                + (if eras.contains(&f.era) { 0 } else { 15 })
                + (if f.rights_known { 10 } else { 0 })
        };
        pool.sort_by(|a, b| gain(b).cmp(&gain(a)).then(a.title.cmp(&b.title)));
        let f = pool.remove(0);
        let g = gain(&f);
        kinds.insert(f.kind.clone());
        themes.insert(f.theme.clone());
        colors.insert(f.color.clone());
        eras.insert(f.era.clone());
        chosen.push((f, g.min(100)));
    }
    let items: Vec<Item> = chosen.iter().map(|(f, g)| Item {
        id: f.id.clone(), title: f.title.clone(), score: *g,
        detail: format!("{} · {} · {} · {} · {}",
            f.kind, f.theme, f.era, f.color,
            if f.rights_known { t.rights_ok } else { t.rights_bad }),
    }).collect();
    let unknown: Vec<&Fragment> = chosen.iter().map(|(f, _)| f).filter(|f| !f.rights_known).collect();
    let missing = slots.saturating_sub(chosen.len());
    let mut notes = vec![
        format!("{}: {}.", t.palette, colors.iter().cloned().collect::<Vec<_>>().join(", ")),
        format!("{}: {}.", t.kinds, kinds.iter().cloned().collect::<Vec<_>>().join(", ")),
    ];
    for f in &unknown {
        notes.push(t.warn_rights.replace("{t}", &f.title));
    }
    if missing > 0 {
        notes.push(t.warn_slots.replace("{c}", &missing.to_string()));
    }
    if unusable > 0 {
        notes.push(t.unusable.replace("{c}", &unusable.to_string()));
    }
    notes.push(t.step1.into());
    notes.push(t.step2.into());
    notes.push(t.step3.into());
    let score = if items.is_empty() { 0 } else {
        items.iter().map(|i| i.score).sum::<i64>() / items.len() as i64
    };
    Resultado {
        total: fragments.len(), score, alerts: unknown.len() + missing,
        items, notes, palette: colors.into_iter().collect(), slots, unusable,
    }
}

pub fn plan_json(src: &str, lang: &str) -> Result<Resultado, String> {
    let (slots, fragments) = parse_input(src)?;
    Ok(plan(slots, &fragments, lang))
}
