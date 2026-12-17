use ara1295::grafico::chart_svg;
use ara1295::json::parse_processes;
use ara1295::nucleo::{analyze, bottleneck, demo_processes, health, margin_pct, status, summary_json, Process};
use ara1295::web::PAGE;

#[test]
fn demo_ranking() {
    let s = analyze(&demo_processes()).unwrap();
    assert_eq!(s.count, 5);
    assert_eq!(s.best, "Checkout");
    assert_eq!(s.worst, "Stockroom");
    assert_eq!(s.total_revenue, 47200.0);
    assert_eq!(s.total_cost, 32900.0);
    assert_eq!(s.overall_margin_pct, 30.3);
    assert_eq!(s.attention, 1);
    assert!(s.ranking[0].health > s.ranking[4].health);
    assert_eq!(s.ranking[4].status, "critical");
    assert_eq!(s.ranking[4].bottleneck, "margin");
    assert!(s.ranking[4].actions.contains(&"review_prices"));
}

#[test]
fn health_and_status() {
    let perfect = Process {
        name: "x".into(), revenue: 1000.0, cost: 500.0, conversion: 40.0,
        stock_days: 14.0, satisfaction: 10.0, tasks_done: 10.0, tasks_total: 10.0,
    };
    assert_eq!(margin_pct(&perfect), 50.0);
    assert_eq!(health(&perfect), 100.0);
    assert_eq!(status(80.0), "thriving");
    assert_eq!(status(60.0), "stable");
    assert_eq!(status(45.0), "watch");
    assert_eq!(status(20.0), "critical");
}

#[test]
fn bottleneck_detection() {
    let stuck_stock = Process {
        name: "x".into(), revenue: 1000.0, cost: 600.0, conversion: 30.0,
        stock_days: 90.0, satisfaction: 9.0, tasks_done: 9.0, tasks_total: 10.0,
    };
    assert_eq!(bottleneck(&stuck_stock), "stock");
    let backlog = Process { tasks_done: 1.0, stock_days: 10.0, ..stuck_stock.clone() };
    assert_eq!(bottleneck(&backlog), "tasks");
}

#[test]
fn errors() {
    assert!(analyze(&[]).is_err());
    let base = demo_processes()[0].clone();
    assert!(analyze(&[Process { revenue: 0.0, ..base.clone() }]).is_err());
    assert!(analyze(&[Process { conversion: 101.0, ..base.clone() }]).is_err());
    assert!(analyze(&[Process { satisfaction: 11.0, ..base.clone() }]).is_err());
    assert!(analyze(&[Process { tasks_done: 99.0, ..base }]).is_err());
    assert!(parse_processes("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/loja.json").unwrap();
    let processes = parse_processes(&raw).unwrap();
    assert_eq!(processes.len(), 5);
    let s = analyze(&processes).unwrap();
    let json = summary_json(&s);
    assert!(json.contains("\"best\":\"Checkout\""));
    assert!(json.contains("\"overall_margin_pct\":30.3"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_processes()), chart_svg(&demo_processes()));
    assert!(chart_svg(&demo_processes()).contains("Checkout"));
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1295-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Same key set in all three dictionaries: each key appears exactly 3 times.
    for key in [
        "title", "subtitle", "window", "shelf", "detail", "try", "tryhint", "analyze",
        "limits", "revenue", "cost", "margin", "conversion", "stock", "satisfaction",
        "tasks", "health", "thriving", "stable", "watch", "critical", "best",
        "attention", "overall_margin", "bottleneck", "review_prices", "cut_waste",
        "renegotiate", "improve_display", "train_pitch", "follow_up", "listen_customers",
        "fix_complaints", "reward_loyalty", "daily_checklist", "assign_owners",
        "clear_backlog", "count_stock", "markdown_slow", "reorder_fast", "ok", "err",
    ] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
