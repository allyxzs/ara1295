//! Core of ARA 1295 Small Shop Manager: process indicators, health score,
//! bottleneck detection and next actions for a small shop.

#[derive(Debug, Clone, PartialEq)]
pub struct Process {
    pub name: String,
    pub revenue: f64,
    pub cost: f64,
    pub conversion: f64, // percent of visitors/leads converted, 0..100
    pub stock_days: f64, // days of stock on hand
    pub satisfaction: f64, // 0..10
    pub tasks_done: f64,
    pub tasks_total: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    pub name: String,
    pub revenue: f64,
    pub cost: f64,
    pub conversion: f64,
    pub stock_days: f64,
    pub satisfaction: f64,
    pub tasks_done: f64,
    pub tasks_total: f64,
    pub margin_abs: f64,
    pub margin_pct: f64,
    pub task_rate: f64, // 0..1
    pub health: f64,    // 0..100
    pub status: &'static str, // thriving|stable|watch|critical
    pub bottleneck: &'static str,
    pub actions: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub total_revenue: f64,
    pub total_cost: f64,
    pub overall_margin_pct: f64,
    pub mean_health: f64,
    pub attention: usize, // watch + critical
    pub best: String,
    pub worst: String,
    pub ranking: Vec<Assessment>,
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
fn clamp01(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

pub fn margin_pct(p: &Process) -> f64 {
    round1((p.revenue - p.cost) / p.revenue * 100.0)
}

/// Normalized 0..1 components: (key, value, weight). Weights sum to 1.
pub fn components(p: &Process) -> [(&'static str, f64, f64); 5] {
    let stock = if p.stock_days < 3.0 {
        p.stock_days / 3.0 * 0.7 // stockout risk
    } else if p.stock_days <= 30.0 {
        1.0
    } else {
        clamp01(1.0 - (p.stock_days - 30.0) / 60.0) // cash trapped on shelves
    };
    [
        ("margin", clamp01(margin_pct(p) / 50.0), 0.30),
        ("conversion", clamp01(p.conversion / 40.0), 0.20),
        ("satisfaction", clamp01(p.satisfaction / 10.0), 0.25),
        ("tasks", clamp01(p.tasks_done / p.tasks_total), 0.15),
        ("stock", stock, 0.10),
    ]
}

pub fn health(p: &Process) -> f64 {
    round1(100.0 * components(p).iter().map(|(_, v, w)| v * w).sum::<f64>())
}

pub fn status(score: f64) -> &'static str {
    if score >= 75.0 {
        "thriving"
    } else if score >= 55.0 {
        "stable"
    } else if score >= 40.0 {
        "watch"
    } else {
        "critical"
    }
}

pub fn bottleneck(p: &Process) -> &'static str {
    components(p)
        .iter()
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap())
        .map(|c| c.0)
        .unwrap()
}

pub fn actions_for(bottleneck: &str) -> Vec<&'static str> {
    match bottleneck {
        "margin" => vec!["review_prices", "cut_waste", "renegotiate"],
        "conversion" => vec!["improve_display", "train_pitch", "follow_up"],
        "satisfaction" => vec!["listen_customers", "fix_complaints", "reward_loyalty"],
        "tasks" => vec!["daily_checklist", "assign_owners", "clear_backlog"],
        _ => vec!["count_stock", "markdown_slow", "reorder_fast"],
    }
}

pub fn analyze(processes: &[Process]) -> Result<Summary, String> {
    if processes.is_empty() {
        return Err("no processes".into());
    }
    let mut ranking = Vec::new();
    for p in processes {
        if p.name.is_empty() {
            return Err("process without name".into());
        }
        if p.revenue <= 0.0 || p.cost < 0.0 {
            return Err(format!("revenue must be > 0 and cost >= 0 in {}", p.name));
        }
        if !(0.0..=100.0).contains(&p.conversion) {
            return Err(format!("conversion out of 0..100 in {}", p.name));
        }
        if p.stock_days < 0.0 {
            return Err(format!("stock_days must be >= 0 in {}", p.name));
        }
        if !(0.0..=10.0).contains(&p.satisfaction) {
            return Err(format!("satisfaction out of 0..10 in {}", p.name));
        }
        if p.tasks_total <= 0.0 || p.tasks_done < 0.0 || p.tasks_done > p.tasks_total {
            return Err(format!("invalid tasks in {}", p.name));
        }
        let score = health(p);
        let bottle = bottleneck(p);
        ranking.push(Assessment {
            name: p.name.clone(),
            revenue: p.revenue,
            cost: p.cost,
            conversion: p.conversion,
            stock_days: p.stock_days,
            satisfaction: p.satisfaction,
            tasks_done: p.tasks_done,
            tasks_total: p.tasks_total,
            margin_abs: round2(p.revenue - p.cost),
            margin_pct: margin_pct(p),
            task_rate: round2(p.tasks_done / p.tasks_total),
            health: score,
            status: status(score),
            bottleneck: bottle,
            actions: actions_for(bottle),
        });
    }
    ranking.sort_by(|a, b| b.health.partial_cmp(&a.health).unwrap());
    let total_revenue = round2(ranking.iter().map(|a| a.revenue).sum());
    let total_cost = round2(ranking.iter().map(|a| a.cost).sum());
    Ok(Summary {
        count: ranking.len(),
        total_revenue,
        total_cost,
        overall_margin_pct: round1((total_revenue - total_cost) / total_revenue * 100.0),
        mean_health: round1(ranking.iter().map(|a| a.health).sum::<f64>() / ranking.len() as f64),
        attention: ranking
            .iter()
            .filter(|a| a.status == "watch" || a.status == "critical")
            .count(),
        best: ranking[0].name.clone(),
        worst: ranking[ranking.len() - 1].name.clone(),
        ranking,
    })
}

pub fn demo_processes() -> Vec<Process> {
    vec![
        Process { name: "Checkout".into(), revenue: 18400.0, cost: 12100.0, conversion: 32.0, stock_days: 12.0, satisfaction: 8.6, tasks_done: 18.0, tasks_total: 20.0 },
        Process { name: "Window display".into(), revenue: 9200.0, cost: 6100.0, conversion: 18.0, stock_days: 21.0, satisfaction: 7.8, tasks_done: 12.0, tasks_total: 16.0 },
        Process { name: "Stockroom".into(), revenue: 6400.0, cost: 5900.0, conversion: 9.0, stock_days: 68.0, satisfaction: 6.4, tasks_done: 9.0, tasks_total: 18.0 },
        Process { name: "Delivery".into(), revenue: 7800.0, cost: 5200.0, conversion: 24.0, stock_days: 9.0, satisfaction: 8.1, tasks_done: 15.0, tasks_total: 17.0 },
        Process { name: "Customer care".into(), revenue: 5400.0, cost: 3600.0, conversion: 27.0, stock_days: 5.0, satisfaction: 9.2, tasks_done: 19.0, tasks_total: 20.0 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|a| {
            let acts: Vec<String> = a.actions.iter().map(|x| format!("\"{}\"", x)).collect();
            format!(
                "{{\"process\":\"{}\",\"revenue\":{},\"cost\":{},\"conversion\":{},\"stock_days\":{},\"satisfaction\":{},\"tasks_done\":{},\"tasks_total\":{},\"margin_abs\":{},\"margin_pct\":{},\"task_rate\":{},\"health\":{},\"status\":\"{}\",\"bottleneck\":\"{}\",\"actions\":[{}]}}",
                crate::json::escape(&a.name), a.revenue, a.cost, a.conversion, a.stock_days,
                a.satisfaction, a.tasks_done, a.tasks_total, a.margin_abs, a.margin_pct,
                a.task_rate, a.health, a.status, a.bottleneck, acts.join(",")
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1295\",\"date\":\"2026-12-17\",\"count\":{},\"total_revenue\":{},\"total_cost\":{},\"overall_margin_pct\":{},\"mean_health\":{},\"attention\":{},\"best\":\"{}\",\"worst\":\"{}\",\"ranking\":[{}]}}",
        s.count, s.total_revenue, s.total_cost, s.overall_margin_pct, s.mean_health,
        s.attention, crate::json::escape(&s.best), crate::json::escape(&s.worst),
        items.join(",")
    )
}
