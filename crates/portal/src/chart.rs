use axum::{
    Json,
    http::header,
    response::{IntoResponse, Response},
};
use serde::Serialize;

/// The data for a chart over time, which `portal.js` draws with uPlot. Turn charts on with
/// [`Portal::charts`](crate::Portal::charts), return a `Chart` from a handler, and point a
/// figure in the page at that handler:
///
/// ```html
/// <figure class="chart" data-src="/hosts/cpu.json" data-refresh="10">
///   <figcaption>CPU by host, last 30 minutes</figcaption>
/// </figure>
/// ```
///
/// `data-refresh` is optional: the chart fetches again every that many seconds, keeping any
/// zoom. Drag across a chart to zoom in; double-click or Reset zoom goes back. Each chart has a
/// read-out under the pointer, a legend when it has more than one series, and its data as a
/// table.
///
/// A chart has one y axis, so every series shares its unit. Measures in different units go in
/// separate charts. Series take the portal's eight chart colours in the order they're added,
/// so keep the order fixed: a series should keep its colour from one load to the next.
///
/// ```
/// use portal::{Chart, Series};
///
/// let times = [1_700_000_000, 1_700_000_060, 1_700_000_120];
/// let chart = Chart::over_time(times)
///     .unit("%")
///     .range(0.0, 100.0)
///     .series(Series::line("nas", [12.0, 14.5, 13.0]))
///     .series(Series::line("forge", [80.0, 87.5, 91.0]));
/// ```
#[derive(Clone, Debug, Serialize)]
pub struct Chart {
    x: Vec<i64>,
    series: Vec<Series>,
    #[serde(skip_serializing_if = "Option::is_none")]
    unit: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    bytes: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    min: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max: Option<f64>,
}

impl Chart {
    /// A chart along `times`, in seconds since the Unix epoch, oldest first.
    pub fn over_time(times: impl IntoIterator<Item = i64>) -> Self {
        Self {
            x: times.into_iter().collect(),
            series: vec![],
            unit: None,
            bytes: false,
            min: None,
            max: None,
        }
    }

    /// Adds a series. It has one value for each time: extra values are dropped, and missing
    /// ones are gaps.
    pub fn series(mut self, mut series: Series) -> Self {
        series.values.resize(self.x.len(), None);
        self.series.push(series);
        self
    }

    /// The unit every value is in, such as `%` or `req/s`, shown after each value.
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }

    /// Values are counts of bytes, shown as KiB, MiB, GiB and so on.
    pub fn bytes(mut self) -> Self {
        self.bytes = true;
        self
    }

    /// Fixes the y axis to run from `min` to `max`, such as 0 to 100 for a percentage.
    /// Otherwise it fits the data, starting from zero when no value is negative.
    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = Some(min);
        self.max = Some(max);
        self
    }
}

impl IntoResponse for Chart {
    fn into_response(self) -> Response {
        ([(header::CACHE_CONTROL, "no-store")], Json(self)).into_response()
    }
}

/// One named set of values in a [`Chart`], drawn as a line, a shaded area or bars.
#[derive(Clone, Debug, Serialize)]
pub struct Series {
    label: String,
    kind: Kind,
    values: Vec<Option<f64>>,
}

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    Line,
    Area,
    Bars,
}

impl Series {
    /// A line, for a measure that changes continuously, such as CPU or temperature.
    /// A value of `None` is a gap in the line.
    pub fn line<V: Into<Option<f64>>>(
        label: impl Into<String>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        Self::new(label, Kind::Line, values)
    }

    /// A line with the area beneath it shaded, for an amount, such as memory in use.
    pub fn area<V: Into<Option<f64>>>(
        label: impl Into<String>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        Self::new(label, Kind::Area, values)
    }

    /// Bars, for a count over each interval, such as requests per hour.
    pub fn bars<V: Into<Option<f64>>>(
        label: impl Into<String>,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        Self::new(label, Kind::Bars, values)
    }

    fn new<V: Into<Option<f64>>>(
        label: impl Into<String>,
        kind: Kind,
        values: impl IntoIterator<Item = V>,
    ) -> Self {
        Self {
            label: label.into(),
            kind,
            values: values.into_iter().map(Into::into).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serialises_for_the_script() {
        let chart = Chart::over_time([10, 20])
            .unit("%")
            .series(Series::area("nas", [1.5, 2.0]));

        assert_eq!(
            serde_json::to_value(&chart).unwrap(),
            serde_json::json!({
                "x": [10, 20],
                "series": [{"label": "nas", "kind": "area", "values": [1.5, 2.0]}],
                "unit": "%",
            })
        );
    }

    #[test]
    fn fits_each_series_to_the_times() {
        let chart = Chart::over_time([1, 2, 3])
            .series(Series::line("short", [1.0]))
            .series(Series::bars("long", [1.0, 2.0, 3.0, 4.0]));

        assert_eq!(chart.series[0].values, [Some(1.0), None, None]);
        assert_eq!(chart.series[1].values, [Some(1.0), Some(2.0), Some(3.0)]);
    }

    #[test]
    fn gaps_are_null() {
        let chart = Chart::over_time([1, 2]).series(Series::line("cpu", [Some(1.0), None]));

        let json = serde_json::to_string(&chart).unwrap();
        assert!(json.contains(r#""values":[1.0,null]"#));
    }
}
