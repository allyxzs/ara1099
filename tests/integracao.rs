use ara1099::catalogo::{catalog_json, roles, search, themes, CATALOG};
use ara1099::grafico::chart_svg;
use ara1099::web::PAGE;

fn dict_keys(lang: &str) -> Vec<String> {
    let start = PAGE.find(&format!("\n{}:{{", lang)).unwrap() + lang.len() + 3;
    let end = [PAGE[start..].find("},\n"), PAGE[start..].find("}};")]
        .into_iter()
        .flatten()
        .min()
        .unwrap()
        + start;
    // keys are `identifier:"` at start or right after a comma (values may
    // contain commas, but never `,identifier:"`)
    let seg = &PAGE[start..end];
    let bytes = seg.as_bytes();
    let mut keys = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if i == 0 || bytes[i - 1] == b',' {
            let mut j = i;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            if j > i && j + 1 < bytes.len() && bytes[j] == b':' && bytes[j + 1] == b'"' {
                keys.push(seg[i..j].to_string());
                i = j;
                continue;
            }
        }
        i += 1;
    }
    keys
}

#[test]
fn catalog_has_99_entries_and_honest_gap() {
    assert_eq!(CATALOG.len(), 99);
    assert!(CATALOG.iter().all(|a| a.n != 1001), "ara1001 must stay out");
    assert_eq!(CATALOG.first().unwrap().n, 1000);
    assert_eq!(CATALOG.last().unwrap().n, 1099);
    assert_eq!(CATALOG.last().unwrap().name, "Central Suprema Mundo Físico");
    // strictly increasing, covering 1000..=1099 minus 1001
    for w in CATALOG.windows(2) {
        assert!(w[1].n > w[0].n);
    }
    for n in 1000..=1099u32 {
        assert_eq!(CATALOG.iter().any(|a| a.n == n), n != 1001, "n={}", n);
    }
}

#[test]
fn themes_and_roles_counted() {
    let t = themes();
    assert_eq!(t.len(), 20);
    assert_eq!(t.iter().map(|x| x.2).sum::<usize>(), 98);
    assert_eq!(t.iter().find(|x| x.0 == "rios").unwrap().2, 4); // no Guia (1001 gap)
    assert_eq!(t.iter().find(|x| x.0 == "agricultura-urbana").unwrap().2, 4); // hub takes 1099
    assert_eq!(t.iter().find(|x| x.0 == "oceanos").unwrap().2, 5);
    let r = roles();
    let get = |k: &str| r.iter().find(|x| x.0 == k).unwrap().2;
    assert_eq!(get("monitor"), 20);
    assert_eq!(get("guide"), 19);
    assert_eq!(get("atlas"), 20);
    assert_eq!(get("guardian"), 20);
    assert_eq!(get("lab"), 19);
    assert_eq!(get("hub"), 1);
    assert_eq!(r.iter().map(|x| x.2).sum::<usize>(), 99);
}

#[test]
fn search_filters_work() {
    assert_eq!(search("", "", "").len(), 99);
    assert_eq!(search("", "pontes", "").len(), 5);
    assert_eq!(search("", "", "atlas").len(), 20);
    assert_eq!(search("oceanos", "", "guide").len(), 1);
    assert_eq!(search("1099", "", "").len(), 1);
    assert_eq!(search("saneamento", "", "").len(), 5);
    assert_eq!(search("xyzzy", "", "").len(), 0);
    let one = search("", "rios", "monitor");
    assert_eq!(one[0].url(), "https://github.com/allyxzs/ara1000");
    assert_eq!(one[0].port(), 10000);
}

#[test]
fn catalog_json_shape() {
    let j = catalog_json("", "", "");
    assert!(j.contains("\"total\":99"));
    assert!(j.contains("\"gap\":1001"));
    assert!(j.contains("https://github.com/allyxzs/ara1099"));
    assert!(!j.contains("ara1001\""));
    assert!(catalog_json("", "pontes", "").contains("\"count\":5"));
}

#[test]
fn chart_is_deterministic() {
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("Agricultura Urbana"));
}

#[test]
fn trilingual_page_and_readmes() {
    let (en, pt, es) = (dict_keys("en"), dict_keys("pt"), dict_keys("es"));
    assert_eq!(en, pt);
    assert_eq!(en, es);
    assert!(en.len() == 39);
    assert!(PAGE.contains("data-lang=\"en\"") && PAGE.contains("localStorage"));
    assert!(PAGE.contains("ara1099-lang"));
    let root = env!("CARGO_MANIFEST_DIR");
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(format!("{}/{}", root, f)).unwrap();
        assert!(text.contains("README.pt-BR.md") && text.contains("README.es.md"), "{}", f);
        assert!(text.contains("assets/demo.gif"), "{}", f);
    }
}
