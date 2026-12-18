//! Space Telescope Atlas core: catalogue, filtering and statistics.

#[derive(Clone, Debug)]
pub struct Telescope {
    pub name: &'static str,
    pub agency: &'static str,
    pub launch: u32,
    pub orbit: &'static str,
    pub band: &'static str,
    pub aperture_m: f64,
    pub status: &'static str,
    pub highlight_en: &'static str,
    pub highlight_pt: &'static str,
    pub highlight_es: &'static str,
}

pub const CATALOG: &[Telescope] = &[
    Telescope { name: "Hubble", agency: "NASA/ESA", launch: 1990, orbit: "LEO 540 km", band: "optical", aperture_m: 2.4, status: "active", highlight_en: "The icon that measured the accelerating universe.", highlight_pt: "O ícone que mediu o universo em aceleração.", highlight_es: "El icono que midió el universo en aceleración." },
    Telescope { name: "JWST", agency: "NASA/ESA/CSA", launch: 2021, orbit: "Sun-Earth L2", band: "infrared", aperture_m: 6.5, status: "active", highlight_en: "First galaxies and exoplanet atmospheres in the infrared.", highlight_pt: "Primeiras galáxias e atmosferas de exoplanetas no infravermelho.", highlight_es: "Primeras galaxias y atmósferas de exoplanetas en el infrarrojo." },
    Telescope { name: "Chandra", agency: "NASA", launch: 1999, orbit: "High elliptical", band: "xray", aperture_m: 1.2, status: "active", highlight_en: "Sharpest X-ray eyes ever flown.", highlight_pt: "Os olhos de raios X mais nítidos já lançados.", highlight_es: "Los ojos de rayos X más nítidos jamás lanzados." },
    Telescope { name: "XMM-Newton", agency: "ESA", launch: 1999, orbit: "High elliptical", band: "xray", aperture_m: 0.7, status: "active", highlight_en: "Europe's X-ray workhorse with three telescopes.", highlight_pt: "O cavalo de batalha europeu de raios X, com três telescópios.", highlight_es: "El caballo de batalla europeo de rayos X, con tres telescopios." },
    Telescope { name: "Spitzer", agency: "NASA", launch: 2003, orbit: "Heliocentric", band: "infrared", aperture_m: 0.85, status: "retired", highlight_en: "Warm-mission infrared pioneer, retired in 2020.", highlight_pt: "Pioneiro infravermelho de missão quente, aposentado em 2020.", highlight_es: "Pionero infrarrojo de misión cálida, retirado en 2020." },
    Telescope { name: "Herschel", agency: "ESA", launch: 2009, orbit: "Sun-Earth L2", band: "infrared", aperture_m: 3.5, status: "retired", highlight_en: "Largest infrared mirror flown in its era.", highlight_pt: "O maior espelho infravermelho de sua era.", highlight_es: "El mayor espejo infrarrojo de su era." },
    Telescope { name: "Planck", agency: "ESA", launch: 2009, orbit: "Sun-Earth L2", band: "microwave", aperture_m: 1.5, status: "retired", highlight_en: "Mapped the cosmic microwave background.", highlight_pt: "Mapeou a radiação cósmica de fundo.", highlight_es: "Mapeó el fondo cósmico de microondas." },
    Telescope { name: "Kepler", agency: "NASA", launch: 2009, orbit: "Heliocentric", band: "optical", aperture_m: 0.95, status: "retired", highlight_en: "Found thousands of exoplanets by transits.", highlight_pt: "Achou milhares de exoplanetas por trânsitos.", highlight_es: "Halló miles de exoplanetas por tránsitos." },
    Telescope { name: "TESS", agency: "NASA", launch: 2018, orbit: "High elliptical", band: "optical", aperture_m: 0.1, status: "active", highlight_en: "All-sky transit survey of nearby stars.", highlight_pt: "Varredura de trânsitos em todo o céu de estrelas próximas.", highlight_es: "Barrido de tránsitos en todo el cielo de estrellas cercanas." },
    Telescope { name: "Gaia", agency: "ESA", launch: 2013, orbit: "Sun-Earth L2", band: "optical", aperture_m: 1.45, status: "retired", highlight_en: "Billion-star astrometry of the Milky Way.", highlight_pt: "Astrometria de bilhões de estrelas da Via Láctea.", highlight_es: "Astrometría de miles de millones de estrellas de la Vía Láctea." },
    Telescope { name: "Fermi", agency: "NASA", launch: 2008, orbit: "LEO 535 km", band: "gamma", aperture_m: 0.0, status: "active", highlight_en: "Gamma-ray sky survey with the LAT.", highlight_pt: "Varredura do céu em raios gama com o LAT.", highlight_es: "Barrido del cielo en rayos gamma con el LAT." },
    Telescope { name: "Swift", agency: "NASA", launch: 2004, orbit: "LEO 600 km", band: "gamma", aperture_m: 0.3, status: "active", highlight_en: "Chases gamma-ray bursts in minutes.", highlight_pt: "Persegue explosões de raios gama em minutos.", highlight_es: "Persigue estallidos de rayos gamma en minutos." },
    Telescope { name: "NuSTAR", agency: "NASA", launch: 2012, orbit: "LEO 600 km", band: "xray", aperture_m: 0.38, status: "active", highlight_en: "First focusing hard X-ray telescope.", highlight_pt: "Primeiro telescópio focalizador de raios X duros.", highlight_es: "Primer telescopio focalizador de rayos X duros." },
    Telescope { name: "IXPE", agency: "NASA/ASI", launch: 2021, orbit: "LEO 600 km", band: "xray", aperture_m: 0.3, status: "active", highlight_en: "X-ray polarimetry of extreme objects.", highlight_pt: "Polarimetria de raios X de objetos extremos.", highlight_es: "Polarimetría de rayos X de objetos extremos." },
    Telescope { name: "GALEX", agency: "NASA", launch: 2003, orbit: "LEO 690 km", band: "ultraviolet", aperture_m: 0.5, status: "retired", highlight_en: "Ultraviolet all-sky survey.", highlight_pt: "Varredura ultravioleta de todo o céu.", highlight_es: "Barrido ultravioleta de todo el cielo." },
    Telescope { name: "Euclid", agency: "ESA", launch: 2023, orbit: "Sun-Earth L2", band: "optical", aperture_m: 1.2, status: "active", highlight_en: "Dark-energy map of billions of galaxies.", highlight_pt: "Mapa da energia escura com bilhões de galáxias.", highlight_es: "Mapa de la energía oscura con miles de millones de galaxias." }
];

#[derive(Default, Clone, Debug)]
pub struct Filter {
    pub band: String,
    pub status: String,
    pub query: String,
    pub min_aperture: f64,
}

pub fn filter(f: &Filter) -> Vec<&'static Telescope> {
    let q = f.query.to_lowercase();
    let mut out: Vec<&Telescope> = CATALOG.iter().filter(|t| {
        (f.band.is_empty() || t.band == f.band)
            && (f.status.is_empty() || t.status == f.status)
            && t.aperture_m >= f.min_aperture
            && (q.is_empty() || t.name.to_lowercase().contains(&q) || t.agency.to_lowercase().contains(&q))
    }).collect();
    out.sort_by(|a, b| b.aperture_m.partial_cmp(&a.aperture_m).unwrap());
    out
}

#[derive(Debug, PartialEq)]
pub struct Stats {
    pub total: usize,
    pub active: usize,
    pub retired: usize,
    pub largest_aperture_m: f64,
    pub largest_name: String,
    pub oldest_launch: u32,
    pub newest_launch: u32,
}

pub fn stats(list: &[&Telescope]) -> Stats {
    let largest = list.iter().max_by(|a, b| a.aperture_m.partial_cmp(&b.aperture_m).unwrap());
    Stats {
        total: list.len(),
        active: list.iter().filter(|t| t.status == "active").count(),
        retired: list.iter().filter(|t| t.status == "retired").count(),
        largest_aperture_m: largest.map(|t| t.aperture_m).unwrap_or(0.0),
        largest_name: largest.map(|t| t.name.to_string()).unwrap_or_default(),
        oldest_launch: list.iter().map(|t| t.launch).min().unwrap_or(0),
        newest_launch: list.iter().map(|t| t.launch).max().unwrap_or(0),
    }
}

fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }

pub fn result_json(f: &Filter) -> String {
    let list = filter(f);
    let st = stats(&list);
    let items: Vec<String> = list.iter().map(|t| format!(
        "{{\"name\":\"{}\",\"agency\":\"{}\",\"launch\":{},\"orbit\":\"{}\",\"band\":\"{}\",\"aperture_m\":{},\"status\":\"{}\",\"highlight\":{{\"en\":\"{}\",\"pt\":\"{}\",\"es\":\"{}\"}}}}",
        esc(t.name), esc(t.agency), t.launch, esc(t.orbit), t.band, t.aperture_m, t.status,
        esc(t.highlight_en), esc(t.highlight_pt), esc(t.highlight_es))).collect();
    format!("{{\"stats\":{{\"total\":{},\"active\":{},\"retired\":{},\"largest_aperture_m\":{},\"largest_name\":\"{}\",\"oldest_launch\":{},\"newest_launch\":{}}},\"telescopes\":[{}]}}",
        st.total, st.active, st.retired, st.largest_aperture_m, esc(&st.largest_name),
        st.oldest_launch, st.newest_launch, items.join(","))
}

pub fn demo_filter() -> Filter { Filter::default() }
