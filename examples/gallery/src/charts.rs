//! Charts over time, with sample data made up from the clock, so the live chart moves.

use std::time::{SystemTime, UNIX_EPOCH};

use askama::Template;
use axum::response::Response;
use portal::{Chart, Page, PortalCx, Series};

const FIGURE_CODE: &str = r#"<!-- The page: a figure that names the chart and says where its data is. -->
<figure class="chart" data-src="/data/charts/cpu.json" data-refresh="10">
  <figcaption>CPU by host, last 30 minutes</figcaption>
</figure>

<!-- Taller or shorter than the default 15rem: -->
<figure class="chart" data-src="/data/charts/memory.json" style="--chart-height: 12rem">"#;

const HANDLER_CODE: &str = r#"// The handler: times in Unix seconds, then a series for each thing measured.
async fn cpu(State(state): State<AppState>) -> Result<Chart, PortalError> {
    let samples = state.cpu_since(Duration::from_secs(30 * 60)).await?;

    Ok(Chart::over_time(samples.times())
        .unit("%")
        .range(0.0, 100.0)
        .series(Series::line("bastion", samples.host("bastion")))
        .series(Series::line("forge", samples.host("forge"))))
}

// Memory: an area, with values in bytes shown as MiB and GiB.
Chart::over_time(times).bytes().series(Series::area("nas", used))

// Requests: a bar for each hour.
Chart::over_time(hours).unit("req").series(Series::bars("Requests", counts))"#;

#[derive(Template)]
#[template(path = "data/charts.html")]
struct Charts {
    figure_code: &'static str,
    handler_code: &'static str,
}

pub(crate) async fn page(cx: PortalCx) -> Response {
    cx.page(
        Page::new("Charts").crumb("Data"),
        Charts {
            figure_code: FIGURE_CODE,
            handler_code: HANDLER_CODE,
        },
    )
}

/// CPU for each host every 10 seconds over the last 30 minutes.
pub(crate) async fn cpu() -> Chart {
    let times = steps(10, 180);
    let hosts = [
        ("bastion", 6.0, 3.0),
        ("forge", 72.0, 14.0),
        ("nas", 18.0, 8.0),
        ("media", 34.0, 20.0),
    ];

    hosts.into_iter().enumerate().fold(
        Chart::over_time(times.clone()).unit("%").range(0.0, 100.0),
        |chart, (n, (host, base, swing))| {
            let values = times.iter().map(|&t| {
                let wave = ((t as f64) / 240.0 + n as f64).sin() * swing * 0.6;
                (base + wave + noise(n as u64, t) * swing * 0.4).clamp(0.0, 100.0)
            });
            chart.series(Series::line(host, values))
        },
    )
}

/// The NAS's memory in use every 5 minutes over the last day, climbing until its daily cache
/// flush.
pub(crate) async fn memory() -> Chart {
    let times = steps(300, 288);
    const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

    let used = times.iter().map(|&t| {
        let into_day = (t.rem_euclid(86_400)) as f64 / 86_400.0;
        (2.6 + into_day * 2.2 + noise(9, t) * 0.15) * GIB
    });

    Chart::over_time(times.clone())
        .bytes()
        .series(Series::area("nas", used))
}

/// Requests to the reverse proxy for each of the last 48 hours, busiest in the evening.
pub(crate) async fn requests() -> Chart {
    let times = steps(3600, 48);

    let counts = times.iter().map(|&t| {
        let hour = (t.rem_euclid(86_400) / 3600) as f64;
        let daily = ((hour - 20.0) / 24.0 * std::f64::consts::TAU).cos() * 0.5 + 0.5;
        (300.0 + daily * 2400.0 + noise(4, t) * 250.0).round()
    });

    Chart::over_time(times.clone())
        .unit("req")
        .series(Series::bars("Requests", counts))
}

/// `count` times `step` seconds apart, ending at the latest whole step.
fn steps(step: i64, count: i64) -> Vec<i64> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs() as i64);
    let last = now - now.rem_euclid(step);

    (0..count).map(|i| last - (count - 1 - i) * step).collect()
}

/// A repeatable wobble between -1 and 1 for a series and a time, so a refresh redraws the
/// same past.
fn noise(series: u64, t: i64) -> f64 {
    let mut x = (t as u64) ^ series.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    (x % 2001) as f64 / 1000.0 - 1.0
}
