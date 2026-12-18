use ara1483::grafico::chart_svg;
use ara1483::json::{get_number, get_string};
use ara1483::nucleo::{filter, result_json, stats, Filter, CATALOG};
use ara1483::web::PAGE;
use std::collections::BTreeSet;

#[test]
fn catalog_complete() {
    assert_eq!(CATALOG.len(), 16);
    assert!(CATALOG.iter().any(|t| t.name == "Hubble"));
    assert!(CATALOG.iter().any(|t| t.name == "JWST"));
    for t in CATALOG {
        assert!(!t.highlight_en.is_empty() && !t.highlight_pt.is_empty() && !t.highlight_es.is_empty());
    }
}

#[test]
fn filter_by_band_and_status() {
    let x = filter(&Filter { band: "xray".into(), ..Default::default() });
    assert_eq!(x.len(), 4);
    assert!(x.iter().all(|t| t.band == "xray"));
    let act = filter(&Filter { status: "active".into(), ..Default::default() });
    assert!(act.iter().all(|t| t.status == "active"));
    assert_eq!(act.len(), 10);
}

#[test]
fn filter_query_and_aperture() {
    let esa = filter(&Filter { query: "esa".into(), ..Default::default() });
    assert!(esa.len() >= 5);
    let big = filter(&Filter { min_aperture: 2.0, ..Default::default() });
    assert_eq!(big.len(), 3); // JWST, Herschel, Hubble
    assert_eq!(big[0].name, "JWST");
}

#[test]
fn stats_correct() {
    let all = filter(&Filter::default());
    let st = stats(&all);
    assert_eq!(st.total, 16);
    assert_eq!(st.active + st.retired, 16);
    assert_eq!(st.largest_name, "JWST");
    assert_eq!(st.oldest_launch, 1990);
    assert_eq!(st.newest_launch, 2023);
}

#[test]
fn json_and_chart() {
    let j = result_json(&Filter::default());
    assert!(j.contains("\"JWST\"") && j.contains("\"total\":16"));
    assert_eq!(chart_svg(), chart_svg());
    assert!(chart_svg().contains("JWST"));
    assert_eq!(get_string("{\"band\":\"xray\"}", "band"), "xray");
    assert_eq!(get_number("{\"min_aperture\":1.5}", "min_aperture"), 1.5);
}

fn dict_keys(lang: &str, next: Option<&str>) -> BTreeSet<String> {
    let start = PAGE.find(&format!("\"{}\": {{", lang)).unwrap_or_else(|| PAGE.find(&format!("\"{}\":{{", lang)).unwrap());
    let seg = &PAGE[start..];
    let end = next.map(|n| seg.find(&format!("\"{}\":", n)).unwrap()).unwrap_or(seg.len());
    let seg = &seg[..end];
    let mut keys = BTreeSet::new();
    let bytes: Vec<char> = seg.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut s = String::new();
            while j < bytes.len() && bytes[j] != '"' { s.push(bytes[j]); j += 1; }
            if j + 1 < bytes.len() && bytes[j + 1] == ':' && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                keys.insert(s);
            }
            i = j + 1;
        } else { i += 1; }
    }
    keys.remove(lang);
    keys
}

#[test]
fn trilingual_page() {
    let en = dict_keys("en", Some("pt"));
    let pt = dict_keys("pt", Some("es"));
    let es = dict_keys("es", None);
    assert!(en.len() >= 15, "en keys: {:?}", en);
    assert_eq!(en, pt);
    assert_eq!(en, es);
    for token in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "ara-lang"] {
        assert!(PAGE.contains(token), "missing {}", token);
    }
}

#[test]
fn readmes_linked() {
    let root = env!("CARGO_MANIFEST_DIR");
    let en = std::fs::read_to_string(format!("{}/README.md", root)).unwrap();
    let pt = std::fs::read_to_string(format!("{}/README.pt-BR.md", root)).unwrap();
    let es = std::fs::read_to_string(format!("{}/README.es.md", root)).unwrap();
    assert!(en.contains("README.pt-BR.md") && en.contains("README.es.md"));
    assert!(pt.contains("README.md") && es.contains("README.md"));
    for d in [&en, &pt, &es] {
        assert!(d.contains("assets/demo.gif") && d.contains("127.0.0.1:14830"));
    }
}
