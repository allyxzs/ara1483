use ara1483::grafico::chart_svg;
use ara1483::json::{get_number, get_string};
use ara1483::nucleo::{demo_filter, filter, result_json, stats, Filter};
use ara1483::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn demo(lang: &str) {
    let list = filter(&demo_filter());
    let st = stats(&list);
    let title = match lang {
        "pt" => "ARA 1483 — Atlas de Telescópios Espaciais (demo, 2026-12-18)",
        "es" => "ARA 1483 — Atlas de Telescopios Espaciales (demo, 2026-12-18)",
        _ => "ARA 1483 — Space Telescope Atlas (demo, 2026-12-18)",
    };
    println!("{}", title);
    for t in list.iter().take(6) {
        println!("- {:<14} {:>4.2} m  {:<11} {}  {} ({})", t.name, t.aperture_m, t.band, t.launch, t.agency, t.status);
    }
    println!("{} telescopes · {} active · largest {} ({} m) · launches {}-{}",
        st.total, st.active, st.largest_name, st.largest_aperture_m, st.oldest_launch, st.newest_launch);
}

fn parse_filter(body: &str) -> Filter {
    Filter {
        band: get_string(body, "band"),
        status: get_string(body, "status"),
        query: get_string(body, "query"),
        min_aperture: get_number(body, "min_aperture"),
    }
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:14830").expect("bind 127.0.0.1:14830");
    println!("ARA 1483 Space Telescope Atlas at http://127.0.0.1:14830");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        let body = req.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json", "{\"ok\":true,\"agente\":\"ara1483\",\"porta\":14830}");
        } else if first.starts_with("GET /api/demo") {
            respond(&mut stream, "200 OK", "application/json", &result_json(&demo_filter()));
        } else if first.starts_with("POST /api/filter") {
            respond(&mut stream, "200 OK", "application/json", &result_json(&parse_filter(&body)));
        } else if first.starts_with("GET / ") || first.starts_with("GET / HTTP") {
            respond(&mut stream, "200 OK", "text/html", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang").map(|w| w[1].as_str()).unwrap_or("en");
    let cmd = args.iter().find(|a| !a.starts_with("--") && *a != lang).map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1483 1.0.0"),
        "serve" => serve(),
        "grafico" => {
            let out = args.iter().skip_while(|a| *a != "grafico").nth(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg()).expect("write grafico");
            println!("wrote {}", out);
        }
        "filter" => {
            let path = args.iter().skip_while(|a| *a != "filter").nth(1).expect("filter <file.json>");
            let body = std::fs::read_to_string(path).expect("read filter file");
            println!("{}", result_json(&parse_filter(&body)));
        }
        _ => demo(lang),
    }
}
