//! Reading history in SQLite: one row per metric per poll, pruned past the retention period.

use std::collections::HashMap;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{Connection, params};

use super::metric::{Metric, Reading};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub at: DateTime<Utc>,
    pub value: f64,
}

/// Points per metric, oldest first.
pub type Series = HashMap<Metric, Vec<Point>>;

pub struct History {
    conn: Mutex<Connection>,
    retention: chrono::Duration,
}

impl History {
    /// Opens (or creates) the database; `:memory:` gives a throwaway one.
    pub fn open(path: &str, retention: Duration) -> Result<Self> {
        if path != ":memory:"
            && let Some(dir) = Path::new(path).parent()
            && !dir.as_os_str().is_empty()
        {
            std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
        }
        let conn = Connection::open(path).with_context(|| format!("opening {path}"))?;
        conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get::<_, String>(0))?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS readings (
                 ts     INTEGER NOT NULL,
                 metric TEXT    NOT NULL,
                 value  REAL    NOT NULL
             );
             CREATE INDEX IF NOT EXISTS readings_ts ON readings (ts);",
        )?;
        Ok(Self {
            conn: Mutex::new(conn),
            retention: chrono::Duration::from_std(retention)?,
        })
    }

    /// Stores every available metric of a reading and drops rows past retention.
    pub fn record(&self, at: DateTime<Utc>, reading: &Reading) -> Result<()> {
        let mut conn = self.conn.lock().unwrap();
        let tx = conn.transaction()?;
        for (metric, value) in reading {
            tx.execute(
                "INSERT INTO readings (ts, metric, value) VALUES (?1, ?2, ?3)",
                params![at.timestamp(), metric.key(), value],
            )?;
        }
        tx.execute(
            "DELETE FROM readings WHERE ts < ?1",
            params![(at - self.retention).timestamp()],
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Points strictly after `from`, oldest first.
    pub fn since(&self, from: DateTime<Utc>) -> Result<Series> {
        let conn = self.conn.lock().unwrap();
        let mut stmt =
            conn.prepare("SELECT ts, metric, value FROM readings WHERE ts > ?1 ORDER BY ts")?;
        let rows = stmt.query_map(params![from.timestamp()], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, f64>(2)?,
            ))
        })?;
        let mut series = Series::new();
        for row in rows {
            let (ts, metric, value) = row?;
            let (Ok(metric), Some(at)) =
                (metric.parse::<Metric>(), DateTime::from_timestamp(ts, 0))
            else {
                continue;
            };
            series.entry(metric).or_default().push(Point { at, value });
        }
        Ok(series)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(min: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(1_800_000_000 + min * 60, 0).unwrap()
    }

    #[test]
    fn records_and_reads_back_in_order() {
        let h = History::open(":memory:", Duration::from_secs(86400 * 30)).unwrap();
        h.record(
            t(0),
            &Reading::from([(Metric::Co2, 600.0), (Metric::Pm25, 5.0)]),
        )
        .unwrap();
        h.record(t(1), &Reading::from([(Metric::Co2, 700.0)]))
            .unwrap();
        let s = h.since(t(-1)).unwrap();
        let co2: Vec<f64> = s[&Metric::Co2].iter().map(|p| p.value).collect();
        assert_eq!(co2, vec![600.0, 700.0]);
        assert_eq!(s[&Metric::Pm25].len(), 1);
        assert!(!s.contains_key(&Metric::Pm10));
        assert_eq!(
            h.since(t(0)).unwrap()[&Metric::Co2].len(),
            1,
            "`from` is exclusive"
        );
    }

    #[test]
    fn prunes_past_retention() {
        let h = History::open(":memory:", Duration::from_secs(3600)).unwrap();
        h.record(t(0), &Reading::from([(Metric::Co2, 600.0)]))
            .unwrap();
        h.record(t(61), &Reading::from([(Metric::Co2, 700.0)]))
            .unwrap();
        let s = h.since(t(-10)).unwrap();
        assert_eq!(s[&Metric::Co2].len(), 1);
    }
}
