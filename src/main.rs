use ara1295::grafico::chart_svg;
use ara1295::json::parse_processes;
use ara1295::nucleo::{analyze, demo_processes, summary_json, Summary};
use ara1295::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1295 — Gestor de Pequenas Lojas (demo, 2026-12-17)",
        "es" => "ARA 1295 — Gestor de Pequeñas Tiendas (demo, 2026-12-17)",
        _ => "ARA 1295 — Small Shop Manager (demo, 2026-12-17)",
    };
    println!("{}", title);
    for a in &s.ranking {
        println!(
            "- {:<16} health {:>5.1} {:<9} margin {:>5.1}% conv {:>4.0}% sat {:.1} tasks {}/{} stock {:.0}d -> {}: {}",
            a.name, a.health, a.status, a.margin_pct, a.conversion, a.satisfaction,
            a.tasks_done, a.tasks_total, a.stock_days, a.bottleneck,
            a.actions.join(", ")
        );
    }
    println!(
        "{} processes · revenue ${:.0} · cost ${:.0} · overall margin {:.1}% · mean health {:.1} · {} need attention · best {} · worst {}",
        s.count, s.total_revenue, s.total_cost, s.overall_margin_pct, s.mean_health,
        s.attention, s.best, s.worst
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:12950").expect("bind 127.0.0.1:12950");
    println!("ARA 1295 Small Shop Manager at http://127.0.0.1:12950");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1295\",\"porta\":12950}",
            );
        } else if first.starts_with("GET /api/demo") {
            let s = analyze(&demo_processes()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/analyze") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_processes(body).and_then(|p| analyze(&p)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1295 1.0.0"),
        "demo" => show(&analyze(&demo_processes()).unwrap(), lang),
        "analyze" | "analisar" => {
            let path = args.get(1).expect("usage: ara1295 analyze exemplo/loja.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let processes = parse_processes(&raw).expect("parse processes");
            show(&analyze(&processes).expect("analyze"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_processes())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | analyze <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
