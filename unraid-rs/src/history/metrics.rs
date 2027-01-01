//! Readings over time. Each minute is kept for two days and each hour for half a
//! year.

use std::{collections::BTreeMap, sync::Arc};

use anyhow::Result;
use rusqlite::params;
use serde::Serialize;

use super::{DAY, HOUR, History, MINUTE, time};
use crate::app::UnraidService;

const KEEP_MINUTES: i64 = 2 * DAY;
pub const KEEP_HOURS: i64 = 180 * DAY;
/// Most points in one answer's series, and most series that get points at all.
const POINTS: i64 = 48;
const SERIES_WITH_POINTS: usize = 3;
const MAX_GAPS: usize = 10;
/// A forecast from less than this says more about yesterday than about the trend.
const MIN_FORECAST_DAYS: f64 = 3.0;
pub const FREE_SPACE: &str = "free_bytes:";

#[derive(Debug, Serialize)]
pub struct Metrics {
    pub from: String,
    pub to: String,
    pub seconds_per_point: i64,
    pub series: Vec<Series>,
    /// Times without readings, because this server or Unraid's API was down.
    pub gaps: Vec<Gap>,
    pub gaps_left_out: usize,
    pub note: &'static str,
}

#[derive(Debug, Serialize)]
pub struct Series {
    pub name: String,
    pub low: f64,
    pub average: f64,
    pub high: f64,
    pub latest: f64,
    pub latest_at: String,
    /// `[time, average]`, left out when many series match.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub points: Vec<(String, f64)>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forecast: Option<Forecast>,
}

/// When a disk would be full if it kept filling as it did.
#[derive(Debug, Serialize, PartialEq)]
pub struct Forecast {
    pub based_on_days: f64,
    pub bytes_per_day: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub days_until_full: Option<f64>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct Gap {
    pub from: String,
    pub to: String,
}

struct Row {
    at: i64,
    low: f64,
    average: f64,
    high: f64,
}

impl History {
    pub(super) async fn record_metrics(
        self: &Arc<Self>,
        server: &str,
        service: &UnraidService,
        now: i64,
        is_disabled: &(dyn Fn(&str) -> bool + Sync),
    ) -> Result<()> {
        let readings = service.readings(is_disabled).await?;
        let server = server.to_owned();
        self.db(move |db| {
            let batch = db.transaction()?;
            for (series, value) in &readings {
                batch.execute(
                    "INSERT OR REPLACE INTO reading VALUES (?1, ?2, 60, ?3, ?4, ?4, ?4)",
                    params![server, series, now / MINUTE * MINUTE, value],
                )?;
            }
            Ok(batch.commit()?)
        })
        .await
    }

    /// Sum up finished hours, then drop what is too old. Minutes go by the whole
    /// hour, so an hour is never summed up from what is left of it.
    pub(super) async fn tidy(self: &Arc<Self>, now: i64) -> Result<()> {
        let this_hour = now / HOUR * HOUR;
        self.db(move |db| {
            let batch = db.transaction()?;
            batch.execute(
                "INSERT OR REPLACE INTO reading
                 SELECT server, series, 3600, at / 3600 * 3600, min(low), avg(average), max(high)
                 FROM reading WHERE span = 60 AND at < ?1 GROUP BY server, series, at / 3600",
                [this_hour],
            )?;
            batch.execute(
                "DELETE FROM reading WHERE (span = 60 AND at < ?1) OR (span = 3600 AND at < ?2)",
                [this_hour - KEEP_MINUTES, this_hour - KEEP_HOURS],
            )?;
            batch.execute(
                "DELETE FROM change WHERE before < ?1",
                [now - super::changes::KEEP],
            )?;
            Ok(batch.commit()?)
        })
        .await
    }

    /// Every series whose name starts with `metric`, over the last `hours`.
    pub async fn metrics(
        self: &Arc<Self>,
        server: String,
        metric: String,
        hours: i64,
        now: i64,
    ) -> Result<Metrics> {
        let from = now - hours * HOUR;
        let span = if hours * HOUR <= KEEP_MINUTES {
            MINUTE
        } else {
            HOUR
        };
        let (found, times) = self
            .db(move |db| {
                let mut found: BTreeMap<String, Vec<Row>> = BTreeMap::new();
                let mut query = db.prepare(
                    "SELECT series, at, low, average, high FROM reading
                     WHERE server = ?1 AND span = ?2 AND at >= ?3
                       AND substr(series, 1, length(?4)) = ?4 ORDER BY at",
                )?;
                let mut rows = query.query(params![server, span, from, metric])?;
                while let Some(row) = rows.next()? {
                    found.entry(row.get(0)?).or_default().push(Row {
                        at: row.get(1)?,
                        low: row.get(2)?,
                        average: row.get(3)?,
                        high: row.get(4)?,
                    });
                }
                let mut query = db.prepare(
                    "SELECT DISTINCT at FROM reading
                     WHERE server = ?1 AND span = ?2 AND at >= ?3 ORDER BY at",
                )?;
                let times = query
                    .query_map(params![server, span, from], |row| row.get(0))?
                    .collect::<rusqlite::Result<Vec<i64>>>()?;
                Ok((found, times))
            })
            .await?;
        let width = (hours * HOUR / POINTS).max(span);
        let with_points = found.len() <= SERIES_WITH_POINTS;
        let mut gaps = gaps(&times, span);
        let gaps_left_out = gaps.len().saturating_sub(MAX_GAPS);
        gaps.drain(..gaps_left_out);
        Ok(Metrics {
            from: time(times.first().copied().unwrap_or(from)),
            to: time(now),
            seconds_per_point: width,
            series: found
                .into_iter()
                .filter_map(|(name, rows)| summarize(name, &rows, width, with_points))
                .collect(),
            gaps,
            gaps_left_out,
            note: "Nothing is known about the gaps. A sleeping disk has no temperature, which \
                   isn't a gap. A forecast only carries on the trend of the days it names.",
        })
    }
}

fn summarize(name: String, rows: &[Row], width: i64, with_points: bool) -> Option<Series> {
    let last = rows.last()?;
    let mut buckets: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
    if with_points {
        for row in rows {
            let (sum, count) = buckets.entry(row.at / width * width).or_default();
            *sum += row.average;
            *count += 1.0;
        }
    }
    Some(Series {
        forecast: name
            .starts_with(FREE_SPACE)
            .then(|| forecast(rows))
            .flatten(),
        name,
        low: rows.iter().map(|row| row.low).fold(f64::INFINITY, f64::min),
        average: rows.iter().map(|row| row.average).sum::<f64>() / rows.len() as f64,
        high: rows
            .iter()
            .map(|row| row.high)
            .fold(f64::NEG_INFINITY, f64::max),
        latest: last.average,
        latest_at: time(last.at),
        points: buckets
            .into_iter()
            .map(|(at, (sum, count))| (time(at), sum / count))
            .collect(),
    })
}

/// The straight line that fits free space best.
fn forecast(rows: &[Row]) -> Option<Forecast> {
    let (first, last) = (rows.first()?, rows.last()?);
    let days = (last.at - first.at) as f64 / DAY as f64;
    if days < MIN_FORECAST_DAYS {
        return None;
    }
    let count = rows.len() as f64;
    let day = |row: &Row| (row.at - first.at) as f64 / DAY as f64;
    let middle_day = rows.iter().map(day).sum::<f64>() / count;
    let middle = rows.iter().map(|row| row.average).sum::<f64>() / count;
    let rise: f64 = rows
        .iter()
        .map(|row| (day(row) - middle_day) * (row.average - middle))
        .sum();
    let run: f64 = rows.iter().map(|row| (day(row) - middle_day).powi(2)).sum();
    let free_per_day = rise / run;
    Some(Forecast {
        based_on_days: (days * 10.0).round() / 10.0,
        bytes_per_day: -free_per_day.round(),
        days_until_full: (free_per_day < 0.0).then(|| (last.average / -free_per_day).round()),
    })
}

fn gaps(times: &[i64], span: i64) -> Vec<Gap> {
    // One missed minute is a slow answer, not a gap.
    let longest = if span == MINUTE { 5 * MINUTE } else { 2 * HOUR };
    times
        .windows(2)
        .filter(|pair| pair[1] - pair[0] > longest)
        .map(|pair| Gap {
            from: time(pair[0]),
            to: time(pair[1]),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn put(history: &Arc<History>, series: &'static str, readings: Vec<(i64, f64)>) {
        history
            .db(move |db| {
                let batch = db.transaction()?;
                for (at, value) in readings {
                    batch.execute(
                        "INSERT INTO reading VALUES ('', ?1, 60, ?2, ?3, ?3, ?3)",
                        params![series, at, value],
                    )?;
                }
                Ok(batch.commit()?)
            })
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn hours_outlive_minutes_and_keep_their_peaks() {
        let history = Arc::new(History::in_memory().unwrap());
        let now = 1_000 * DAY + 30 * MINUTE;
        // Ten days, a reading each ten minutes, filling a disk by 24 GB a day.
        let start = now - 10 * DAY;
        let readings: Vec<_> = (0..10 * 144).map(|i| start + i * 10 * MINUTE).collect();
        let free = |at: i64| 1e12 - (at - start) as f64 / HOUR as f64 * 1e9;
        put(
            &history,
            "free_bytes:disk1",
            readings.iter().map(|at| (*at, free(*at))).collect(),
        )
        .await;
        put(
            &history,
            "cpu_percent",
            readings
                .iter()
                .map(|at| (*at, if at % HOUR == 0 { 99.0 } else { 1.0 }))
                .collect(),
        )
        .await;
        for _ in 0..2 {
            history.tidy(now).await.unwrap();
        }

        let recent = history
            .metrics(String::new(), "cpu".into(), 2, now)
            .await
            .unwrap();
        assert_eq!(recent.seconds_per_point, 150);
        let long = history
            .metrics(String::new(), String::new(), 24 * 30, now)
            .await
            .unwrap();
        let [cpu, disk] = &long.series[..] else {
            panic!("{long:?}")
        };
        assert_eq!((cpu.low, cpu.high), (1.0, 99.0));
        assert!(cpu.forecast.is_none() && !cpu.points.is_empty());
        let forecast = disk.forecast.as_ref().unwrap();
        assert!(
            (forecast.bytes_per_day / 24e9 - 1.0).abs() < 0.01,
            "{forecast:?}"
        );
        assert!(
            (31.0..33.0).contains(&forecast.days_until_full.unwrap()),
            "{forecast:?}"
        );
        assert!(forecast.based_on_days > 9.5);
        // Minutes older than two days are gone.
        let left: i64 = history
            .db(move |db| {
                Ok(
                    db.query_row("SELECT min(at) FROM reading WHERE span = 60", [], |row| {
                        row.get(0)
                    })?,
                )
            })
            .await
            .unwrap();
        assert_eq!(left, now / HOUR * HOUR - 2 * DAY);
        assert!(
            history
                .metrics("other".into(), String::new(), 24, now)
                .await
                .unwrap()
                .series
                .is_empty()
        );
    }

    #[tokio::test]
    async fn time_without_readings_shows_as_a_gap() {
        let history = Arc::new(History::in_memory().unwrap());
        let now = 1_000 * DAY;
        let at = |minutes: i64| (now - minutes * MINUTE, 5.0);
        put(
            &history,
            "cpu_percent",
            vec![at(90), at(89), at(87), at(30), at(29)],
        )
        .await;
        let answer = history
            .metrics(String::new(), "cpu_percent".into(), 2, now)
            .await
            .unwrap();
        assert_eq!(
            answer.gaps,
            [Gap {
                from: time(now - 87 * MINUTE),
                to: time(now - 30 * MINUTE)
            }]
        );
    }
}
