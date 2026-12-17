//! Catalog of the ARA 10xx family (physical world & environment).
//! Names and functions are copied exactly from the family manifests.
//! ara1001 is an older repository outside this family map: it is an honest
//! gap in the numbering and is deliberately NOT listed or invented here.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Agent {
    pub n: u32,
    pub name: &'static str,
    pub function: &'static str,
    pub theme: &'static str,
    pub theme_key: &'static str,
    pub role: &'static str,
    pub role_key: &'static str,
}

impl Agent {
    pub fn repo(&self) -> String {
        format!("ara{}", self.n)
    }
    pub fn url(&self) -> String {
        format!("https://github.com/allyxzs/ara{}", self.n)
    }
    pub fn port(&self) -> u32 {
        self.n * 10
    }
}

pub const CATALOG: &[Agent] = &[
    Agent { n: 1000, name: "Monitor de Rios", function: "acompanha indicadores e alertas de rios", theme: "Rios", theme_key: "rios", role: "Monitor", role_key: "monitor" },
    Agent { n: 1002, name: "Atlas de Rios", function: "mapeia dados e lugares de rios", theme: "Rios", theme_key: "rios", role: "Atlas", role_key: "atlas" },
    Agent { n: 1003, name: "Guardião de Rios", function: "protege e previne riscos em rios", theme: "Rios", theme_key: "rios", role: "Guardião", role_key: "guardian" },
    Agent { n: 1004, name: "Laboratório de Rios", function: "simula cenários e experimentos de rios", theme: "Rios", theme_key: "rios", role: "Laboratório", role_key: "lab" },
    Agent { n: 1005, name: "Monitor de Florestas", function: "acompanha indicadores e alertas de florestas", theme: "Florestas", theme_key: "florestas", role: "Monitor", role_key: "monitor" },
    Agent { n: 1006, name: "Guia de Florestas", function: "orienta decisões práticas sobre florestas", theme: "Florestas", theme_key: "florestas", role: "Guia", role_key: "guide" },
    Agent { n: 1007, name: "Atlas de Florestas", function: "mapeia dados e lugares de florestas", theme: "Florestas", theme_key: "florestas", role: "Atlas", role_key: "atlas" },
    Agent { n: 1008, name: "Guardião de Florestas", function: "protege e previne riscos em florestas", theme: "Florestas", theme_key: "florestas", role: "Guardião", role_key: "guardian" },
    Agent { n: 1009, name: "Laboratório de Florestas", function: "simula cenários e experimentos de florestas", theme: "Florestas", theme_key: "florestas", role: "Laboratório", role_key: "lab" },
    Agent { n: 1010, name: "Monitor de Oceanos", function: "acompanha indicadores e alertas de oceanos", theme: "Oceanos", theme_key: "oceanos", role: "Monitor", role_key: "monitor" },
    Agent { n: 1011, name: "Guia de Oceanos", function: "orienta decisões práticas sobre oceanos", theme: "Oceanos", theme_key: "oceanos", role: "Guia", role_key: "guide" },
    Agent { n: 1012, name: "Atlas de Oceanos", function: "mapeia dados e lugares de oceanos", theme: "Oceanos", theme_key: "oceanos", role: "Atlas", role_key: "atlas" },
    Agent { n: 1013, name: "Guardião de Oceanos", function: "protege e previne riscos em oceanos", theme: "Oceanos", theme_key: "oceanos", role: "Guardião", role_key: "guardian" },
    Agent { n: 1014, name: "Laboratório de Oceanos", function: "simula cenários e experimentos de oceanos", theme: "Oceanos", theme_key: "oceanos", role: "Laboratório", role_key: "lab" },
    Agent { n: 1015, name: "Monitor de Clima Urbano", function: "acompanha indicadores e alertas de clima urbano", theme: "Clima Urbano", theme_key: "clima-urbano", role: "Monitor", role_key: "monitor" },
    Agent { n: 1016, name: "Guia de Clima Urbano", function: "orienta decisões práticas sobre clima urbano", theme: "Clima Urbano", theme_key: "clima-urbano", role: "Guia", role_key: "guide" },
    Agent { n: 1017, name: "Atlas de Clima Urbano", function: "mapeia dados e lugares de clima urbano", theme: "Clima Urbano", theme_key: "clima-urbano", role: "Atlas", role_key: "atlas" },
    Agent { n: 1018, name: "Guardião de Clima Urbano", function: "protege e previne riscos em clima urbano", theme: "Clima Urbano", theme_key: "clima-urbano", role: "Guardião", role_key: "guardian" },
    Agent { n: 1019, name: "Laboratório de Clima Urbano", function: "simula cenários e experimentos de clima urbano", theme: "Clima Urbano", theme_key: "clima-urbano", role: "Laboratório", role_key: "lab" },
    Agent { n: 1020, name: "Monitor de Qualidade do Ar", function: "acompanha indicadores e alertas de qualidade do ar", theme: "Qualidade do Ar", theme_key: "qualidade-do-ar", role: "Monitor", role_key: "monitor" },
    Agent { n: 1021, name: "Guia de Qualidade do Ar", function: "orienta decisões práticas sobre qualidade do ar", theme: "Qualidade do Ar", theme_key: "qualidade-do-ar", role: "Guia", role_key: "guide" },
    Agent { n: 1022, name: "Atlas de Qualidade do Ar", function: "mapeia dados e lugares de qualidade do ar", theme: "Qualidade do Ar", theme_key: "qualidade-do-ar", role: "Atlas", role_key: "atlas" },
    Agent { n: 1023, name: "Guardião de Qualidade do Ar", function: "protege e previne riscos em qualidade do ar", theme: "Qualidade do Ar", theme_key: "qualidade-do-ar", role: "Guardião", role_key: "guardian" },
    Agent { n: 1024, name: "Laboratório de Qualidade do Ar", function: "simula cenários e experimentos de qualidade do ar", theme: "Qualidade do Ar", theme_key: "qualidade-do-ar", role: "Laboratório", role_key: "lab" },
    Agent { n: 1025, name: "Monitor de Solo", function: "acompanha indicadores e alertas de solo", theme: "Solo", theme_key: "solo", role: "Monitor", role_key: "monitor" },
    Agent { n: 1026, name: "Guia de Solo", function: "orienta decisões práticas sobre solo", theme: "Solo", theme_key: "solo", role: "Guia", role_key: "guide" },
    Agent { n: 1027, name: "Atlas de Solo", function: "mapeia dados e lugares de solo", theme: "Solo", theme_key: "solo", role: "Atlas", role_key: "atlas" },
    Agent { n: 1028, name: "Guardião de Solo", function: "protege e previne riscos em solo", theme: "Solo", theme_key: "solo", role: "Guardião", role_key: "guardian" },
    Agent { n: 1029, name: "Laboratório de Solo", function: "simula cenários e experimentos de solo", theme: "Solo", theme_key: "solo", role: "Laboratório", role_key: "lab" },
    Agent { n: 1030, name: "Monitor de Biodiversidade", function: "acompanha indicadores e alertas de biodiversidade", theme: "Biodiversidade", theme_key: "biodiversidade", role: "Monitor", role_key: "monitor" },
    Agent { n: 1031, name: "Guia de Biodiversidade", function: "orienta decisões práticas sobre biodiversidade", theme: "Biodiversidade", theme_key: "biodiversidade", role: "Guia", role_key: "guide" },
    Agent { n: 1032, name: "Atlas de Biodiversidade", function: "mapeia dados e lugares de biodiversidade", theme: "Biodiversidade", theme_key: "biodiversidade", role: "Atlas", role_key: "atlas" },
    Agent { n: 1033, name: "Guardião de Biodiversidade", function: "protege e previne riscos em biodiversidade", theme: "Biodiversidade", theme_key: "biodiversidade", role: "Guardião", role_key: "guardian" },
    Agent { n: 1034, name: "Laboratório de Biodiversidade", function: "simula cenários e experimentos de biodiversidade", theme: "Biodiversidade", theme_key: "biodiversidade", role: "Laboratório", role_key: "lab" },
    Agent { n: 1035, name: "Monitor de Energia Solar", function: "acompanha indicadores e alertas de energia solar", theme: "Energia Solar", theme_key: "energia-solar", role: "Monitor", role_key: "monitor" },
    Agent { n: 1036, name: "Guia de Energia Solar", function: "orienta decisões práticas sobre energia solar", theme: "Energia Solar", theme_key: "energia-solar", role: "Guia", role_key: "guide" },
    Agent { n: 1037, name: "Atlas de Energia Solar", function: "mapeia dados e lugares de energia solar", theme: "Energia Solar", theme_key: "energia-solar", role: "Atlas", role_key: "atlas" },
    Agent { n: 1038, name: "Guardião de Energia Solar", function: "protege e previne riscos em energia solar", theme: "Energia Solar", theme_key: "energia-solar", role: "Guardião", role_key: "guardian" },
    Agent { n: 1039, name: "Laboratório de Energia Solar", function: "simula cenários e experimentos de energia solar", theme: "Energia Solar", theme_key: "energia-solar", role: "Laboratório", role_key: "lab" },
    Agent { n: 1040, name: "Monitor de Energia Eólica", function: "acompanha indicadores e alertas de energia eólica", theme: "Energia Eólica", theme_key: "energia-eolica", role: "Monitor", role_key: "monitor" },
    Agent { n: 1041, name: "Guia de Energia Eólica", function: "orienta decisões práticas sobre energia eólica", theme: "Energia Eólica", theme_key: "energia-eolica", role: "Guia", role_key: "guide" },
    Agent { n: 1042, name: "Atlas de Energia Eólica", function: "mapeia dados e lugares de energia eólica", theme: "Energia Eólica", theme_key: "energia-eolica", role: "Atlas", role_key: "atlas" },
    Agent { n: 1043, name: "Guardião de Energia Eólica", function: "protege e previne riscos em energia eólica", theme: "Energia Eólica", theme_key: "energia-eolica", role: "Guardião", role_key: "guardian" },
    Agent { n: 1044, name: "Laboratório de Energia Eólica", function: "simula cenários e experimentos de energia eólica", theme: "Energia Eólica", theme_key: "energia-eolica", role: "Laboratório", role_key: "lab" },
    Agent { n: 1045, name: "Monitor de Água Potável", function: "acompanha indicadores e alertas de água potável", theme: "Água Potável", theme_key: "agua-potavel", role: "Monitor", role_key: "monitor" },
    Agent { n: 1046, name: "Guia de Água Potável", function: "orienta decisões práticas sobre água potável", theme: "Água Potável", theme_key: "agua-potavel", role: "Guia", role_key: "guide" },
    Agent { n: 1047, name: "Atlas de Água Potável", function: "mapeia dados e lugares de água potável", theme: "Água Potável", theme_key: "agua-potavel", role: "Atlas", role_key: "atlas" },
    Agent { n: 1048, name: "Guardião de Água Potável", function: "protege e previne riscos em água potável", theme: "Água Potável", theme_key: "agua-potavel", role: "Guardião", role_key: "guardian" },
    Agent { n: 1049, name: "Laboratório de Água Potável", function: "simula cenários e experimentos de água potável", theme: "Água Potável", theme_key: "agua-potavel", role: "Laboratório", role_key: "lab" },
    Agent { n: 1050, name: "Monitor de Resíduos", function: "acompanha indicadores e alertas de resíduos", theme: "Resíduos", theme_key: "residuos", role: "Monitor", role_key: "monitor" },
    Agent { n: 1051, name: "Guia de Resíduos", function: "orienta decisões práticas sobre resíduos", theme: "Resíduos", theme_key: "residuos", role: "Guia", role_key: "guide" },
    Agent { n: 1052, name: "Atlas de Resíduos", function: "mapeia dados e lugares de resíduos", theme: "Resíduos", theme_key: "residuos", role: "Atlas", role_key: "atlas" },
    Agent { n: 1053, name: "Guardião de Resíduos", function: "protege e previne riscos em resíduos", theme: "Resíduos", theme_key: "residuos", role: "Guardião", role_key: "guardian" },
    Agent { n: 1054, name: "Laboratório de Resíduos", function: "simula cenários e experimentos de resíduos", theme: "Resíduos", theme_key: "residuos", role: "Laboratório", role_key: "lab" },
    Agent { n: 1055, name: "Monitor de Reciclagem", function: "acompanha indicadores e alertas de reciclagem", theme: "Reciclagem", theme_key: "reciclagem", role: "Monitor", role_key: "monitor" },
    Agent { n: 1056, name: "Guia de Reciclagem", function: "orienta decisões práticas sobre reciclagem", theme: "Reciclagem", theme_key: "reciclagem", role: "Guia", role_key: "guide" },
    Agent { n: 1057, name: "Atlas de Reciclagem", function: "mapeia dados e lugares de reciclagem", theme: "Reciclagem", theme_key: "reciclagem", role: "Atlas", role_key: "atlas" },
    Agent { n: 1058, name: "Guardião de Reciclagem", function: "protege e previne riscos em reciclagem", theme: "Reciclagem", theme_key: "reciclagem", role: "Guardião", role_key: "guardian" },
    Agent { n: 1059, name: "Laboratório de Reciclagem", function: "simula cenários e experimentos de reciclagem", theme: "Reciclagem", theme_key: "reciclagem", role: "Laboratório", role_key: "lab" },
    Agent { n: 1060, name: "Monitor de Mobilidade Urbana", function: "acompanha indicadores e alertas de mobilidade urbana", theme: "Mobilidade Urbana", theme_key: "mobilidade-urbana", role: "Monitor", role_key: "monitor" },
    Agent { n: 1061, name: "Guia de Mobilidade Urbana", function: "orienta decisões práticas sobre mobilidade urbana", theme: "Mobilidade Urbana", theme_key: "mobilidade-urbana", role: "Guia", role_key: "guide" },
    Agent { n: 1062, name: "Atlas de Mobilidade Urbana", function: "mapeia dados e lugares de mobilidade urbana", theme: "Mobilidade Urbana", theme_key: "mobilidade-urbana", role: "Atlas", role_key: "atlas" },
    Agent { n: 1063, name: "Guardião de Mobilidade Urbana", function: "protege e previne riscos em mobilidade urbana", theme: "Mobilidade Urbana", theme_key: "mobilidade-urbana", role: "Guardião", role_key: "guardian" },
    Agent { n: 1064, name: "Laboratório de Mobilidade Urbana", function: "simula cenários e experimentos de mobilidade urbana", theme: "Mobilidade Urbana", theme_key: "mobilidade-urbana", role: "Laboratório", role_key: "lab" },
    Agent { n: 1065, name: "Monitor de Transporte Público", function: "acompanha indicadores e alertas de transporte público", theme: "Transporte Público", theme_key: "transporte-publico", role: "Monitor", role_key: "monitor" },
    Agent { n: 1066, name: "Guia de Transporte Público", function: "orienta decisões práticas sobre transporte público", theme: "Transporte Público", theme_key: "transporte-publico", role: "Guia", role_key: "guide" },
    Agent { n: 1067, name: "Atlas de Transporte Público", function: "mapeia dados e lugares de transporte público", theme: "Transporte Público", theme_key: "transporte-publico", role: "Atlas", role_key: "atlas" },
    Agent { n: 1068, name: "Guardião de Transporte Público", function: "protege e previne riscos em transporte público", theme: "Transporte Público", theme_key: "transporte-publico", role: "Guardião", role_key: "guardian" },
    Agent { n: 1069, name: "Laboratório de Transporte Público", function: "simula cenários e experimentos de transporte público", theme: "Transporte Público", theme_key: "transporte-publico", role: "Laboratório", role_key: "lab" },
    Agent { n: 1070, name: "Monitor de Estradas", function: "acompanha indicadores e alertas de estradas", theme: "Estradas", theme_key: "estradas", role: "Monitor", role_key: "monitor" },
    Agent { n: 1071, name: "Guia de Estradas", function: "orienta decisões práticas sobre estradas", theme: "Estradas", theme_key: "estradas", role: "Guia", role_key: "guide" },
    Agent { n: 1072, name: "Atlas de Estradas", function: "mapeia dados e lugares de estradas", theme: "Estradas", theme_key: "estradas", role: "Atlas", role_key: "atlas" },
    Agent { n: 1073, name: "Guardião de Estradas", function: "protege e previne riscos em estradas", theme: "Estradas", theme_key: "estradas", role: "Guardião", role_key: "guardian" },
    Agent { n: 1074, name: "Laboratório de Estradas", function: "simula cenários e experimentos de estradas", theme: "Estradas", theme_key: "estradas", role: "Laboratório", role_key: "lab" },
    Agent { n: 1075, name: "Monitor de Pontes", function: "acompanha indicadores e alertas de pontes", theme: "Pontes", theme_key: "pontes", role: "Monitor", role_key: "monitor" },
    Agent { n: 1076, name: "Guia de Pontes", function: "orienta decisões práticas sobre pontes", theme: "Pontes", theme_key: "pontes", role: "Guia", role_key: "guide" },
    Agent { n: 1077, name: "Atlas de Pontes", function: "mapeia dados e lugares de pontes", theme: "Pontes", theme_key: "pontes", role: "Atlas", role_key: "atlas" },
    Agent { n: 1078, name: "Guardião de Pontes", function: "protege e previne riscos em pontes", theme: "Pontes", theme_key: "pontes", role: "Guardião", role_key: "guardian" },
    Agent { n: 1079, name: "Laboratório de Pontes", function: "simula cenários e experimentos de pontes", theme: "Pontes", theme_key: "pontes", role: "Laboratório", role_key: "lab" },
    Agent { n: 1080, name: "Monitor de Prédios", function: "acompanha indicadores e alertas de prédios", theme: "Prédios", theme_key: "predios", role: "Monitor", role_key: "monitor" },
    Agent { n: 1081, name: "Guia de Prédios", function: "orienta decisões práticas sobre prédios", theme: "Prédios", theme_key: "predios", role: "Guia", role_key: "guide" },
    Agent { n: 1082, name: "Atlas de Prédios", function: "mapeia dados e lugares de prédios", theme: "Prédios", theme_key: "predios", role: "Atlas", role_key: "atlas" },
    Agent { n: 1083, name: "Guardião de Prédios", function: "protege e previne riscos em prédios", theme: "Prédios", theme_key: "predios", role: "Guardião", role_key: "guardian" },
    Agent { n: 1084, name: "Laboratório de Prédios", function: "simula cenários e experimentos de prédios", theme: "Prédios", theme_key: "predios", role: "Laboratório", role_key: "lab" },
    Agent { n: 1085, name: "Monitor de Iluminação Pública", function: "acompanha indicadores e alertas de iluminação pública", theme: "Iluminação Pública", theme_key: "iluminacao-publica", role: "Monitor", role_key: "monitor" },
    Agent { n: 1086, name: "Guia de Iluminação Pública", function: "orienta decisões práticas sobre iluminação pública", theme: "Iluminação Pública", theme_key: "iluminacao-publica", role: "Guia", role_key: "guide" },
    Agent { n: 1087, name: "Atlas de Iluminação Pública", function: "mapeia dados e lugares de iluminação pública", theme: "Iluminação Pública", theme_key: "iluminacao-publica", role: "Atlas", role_key: "atlas" },
    Agent { n: 1088, name: "Guardião de Iluminação Pública", function: "protege e previne riscos em iluminação pública", theme: "Iluminação Pública", theme_key: "iluminacao-publica", role: "Guardião", role_key: "guardian" },
    Agent { n: 1089, name: "Laboratório de Iluminação Pública", function: "simula cenários e experimentos de iluminação pública", theme: "Iluminação Pública", theme_key: "iluminacao-publica", role: "Laboratório", role_key: "lab" },
    Agent { n: 1090, name: "Monitor de Saneamento", function: "acompanha indicadores e alertas de saneamento", theme: "Saneamento", theme_key: "saneamento", role: "Monitor", role_key: "monitor" },
    Agent { n: 1091, name: "Guia de Saneamento", function: "orienta decisões práticas sobre saneamento", theme: "Saneamento", theme_key: "saneamento", role: "Guia", role_key: "guide" },
    Agent { n: 1092, name: "Atlas de Saneamento", function: "mapeia dados e lugares de saneamento", theme: "Saneamento", theme_key: "saneamento", role: "Atlas", role_key: "atlas" },
    Agent { n: 1093, name: "Guardião de Saneamento", function: "protege e previne riscos em saneamento", theme: "Saneamento", theme_key: "saneamento", role: "Guardião", role_key: "guardian" },
    Agent { n: 1094, name: "Laboratório de Saneamento", function: "simula cenários e experimentos de saneamento", theme: "Saneamento", theme_key: "saneamento", role: "Laboratório", role_key: "lab" },
    Agent { n: 1095, name: "Monitor de Agricultura Urbana", function: "acompanha indicadores e alertas de agricultura urbana", theme: "Agricultura Urbana", theme_key: "agricultura-urbana", role: "Monitor", role_key: "monitor" },
    Agent { n: 1096, name: "Guia de Agricultura Urbana", function: "orienta decisões práticas sobre agricultura urbana", theme: "Agricultura Urbana", theme_key: "agricultura-urbana", role: "Guia", role_key: "guide" },
    Agent { n: 1097, name: "Atlas de Agricultura Urbana", function: "mapeia dados e lugares de agricultura urbana", theme: "Agricultura Urbana", theme_key: "agricultura-urbana", role: "Atlas", role_key: "atlas" },
    Agent { n: 1098, name: "Guardião de Agricultura Urbana", function: "protege e previne riscos em agricultura urbana", theme: "Agricultura Urbana", theme_key: "agricultura-urbana", role: "Guardião", role_key: "guardian" },
    Agent { n: 1099, name: "Central Suprema Mundo Físico", function: "catálogo e hub da família ARA 10xx de mundo físico & ambiente", theme: "Mundo Físico", theme_key: "mundo-fisico", role: "Central", role_key: "hub" },
];

/// Lowercase + strip common Latin accents, for forgiving search.
pub fn fold(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'Á' | 'À' | 'Â' | 'Ã' => 'a',
            'é' | 'ê' | 'ë' | 'É' | 'Ê' => 'e',
            'í' | 'ï' | 'Í' => 'i',
            'ó' | 'ô' | 'õ' | 'ö' | 'Ó' | 'Ô' | 'Õ' => 'o',
            'ú' | 'ü' | 'Ú' => 'u',
            'ç' | 'Ç' => 'c',
            'ñ' | 'Ñ' => 'n',
            other => other.to_ascii_lowercase(),
        })
        .collect()
}

/// Search the catalog by free text, theme key and/or role key (all optional).
pub fn search(q: &str, theme: &str, role: &str) -> Vec<&'static Agent> {
    let q = fold(q.trim());
    CATALOG
        .iter()
        .filter(|a| theme.is_empty() || a.theme_key == theme)
        .filter(|a| role.is_empty() || a.role_key == role)
        .filter(|a| {
            q.is_empty()
                || fold(a.name).contains(&q)
                || fold(a.function).contains(&q)
                || fold(a.theme).contains(&q)
                || a.repo().contains(&q)
                || a.n.to_string() == q
        })
        .collect()
}

/// Distinct agent themes (the hub itself is not a theme), in catalog order.
pub fn themes() -> Vec<(&'static str, &'static str, usize)> {
    let mut out: Vec<(&str, &str, usize)> = Vec::new();
    for a in CATALOG.iter().filter(|a| a.role_key != "hub") {
        if let Some(e) = out.iter_mut().find(|e| e.0 == a.theme_key) {
            e.2 += 1;
        } else {
            out.push((a.theme_key, a.theme, 1));
        }
    }
    out
}

/// Distinct roles with counts, in catalog order.
pub fn roles() -> Vec<(&'static str, &'static str, usize)> {
    let mut out: Vec<(&str, &str, usize)> = Vec::new();
    for a in CATALOG {
        if let Some(e) = out.iter_mut().find(|e| e.0 == a.role_key) {
            e.2 += 1;
        } else {
            out.push((a.role_key, a.role, 1));
        }
    }
    out
}

pub fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn agent_json(a: &Agent) -> String {
    format!(
        "{{\"n\":{},\"repo\":\"{}\",\"name\":\"{}\",\"function\":\"{}\",\"theme\":\"{}\",\"theme_key\":\"{}\",\"role\":\"{}\",\"role_key\":\"{}\",\"port\":{},\"url\":\"{}\"}}",
        a.n, a.repo(), esc(a.name), esc(a.function), esc(a.theme), a.theme_key,
        esc(a.role), a.role_key, a.port(), a.url()
    )
}

pub fn catalog_json(q: &str, theme: &str, role: &str) -> String {
    let found = search(q, theme, role);
    let items: Vec<String> = found.iter().map(|a| agent_json(a)).collect();
    let themes: Vec<String> = themes()
        .iter()
        .map(|(k, label, c)| format!("{{\"key\":\"{}\",\"label\":\"{}\",\"count\":{}}}", k, esc(label), c))
        .collect();
    let roles: Vec<String> = roles()
        .iter()
        .map(|(k, label, c)| format!("{{\"key\":\"{}\",\"label\":\"{}\",\"count\":{}}}", k, esc(label), c))
        .collect();
    format!(
        "{{\"total\":{},\"count\":{},\"gap\":1001,\"themes\":[{}],\"roles\":[{}],\"agents\":[{}]}}",
        CATALOG.len(),
        found.len(),
        themes.join(","),
        roles.join(","),
        items.join(",")
    )
}

pub fn demo_json() -> String {
    catalog_json("", "", "")
}
