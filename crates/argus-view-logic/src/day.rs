//! The day ribbon: how busy the computer was through one day, the few
//! moments it slowed down, and the programs that took the most.

use argus_core::history::{
    HistoryEvent, HistoryEvents, HistorySeries, HistoryTable, HistoryTop, ResourceKind,
};

const MINUTE: i64 = 60_000;
/// Moments drawn on the ribbon.
const MOMENTS: usize = 6;
/// Moments closer than this are one.
const TOGETHER: i64 = 4 * MINUTE;
/// Programs listed.
const PROGRAMS: usize = 6;
/// The least of a day the ribbon spans.
const LEAST_SPAN: i64 = 240 * MINUTE;

/// A time the computer was slow, and over what.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub from: i64,
    pub to: i64,
    pub kind: ResourceKind,
    pub peak: f64,
    pub top: Option<HistoryTop>,
}

/// The name of a resource in the texts, for those that slow a computer
/// down; a busy network or graphics card does not.
pub const fn slows(kind: ResourceKind) -> Option<&'static str> {
    match kind {
        ResourceKind::Cpu => Some("cpu"),
        ResourceKind::Mem => Some("memory"),
        ResourceKind::Disk => Some("disk"),
        ResourceKind::Temp => Some("heat"),
        ResourceKind::Gpu | ResourceKind::Net => None,
    }
}

/// The longest slow moments, in the order they came.
pub fn moments(events: &HistoryEvents) -> Vec<Moment> {
    let mut moments: Vec<Moment> = events
        .events
        .iter()
        .filter_map(|event| match event {
            HistoryEvent::Resource {
                kind,
                from,
                to,
                peak,
                top,
                ..
            } if slows(*kind).is_some() => Some(Moment {
                from: *from,
                to: *to,
                kind: *kind,
                peak: *peak,
                top: top.clone(),
            }),
            _ => None,
        })
        .collect();
    moments.sort_by_key(|moment| (moment.from, moment.kind));
    let mut merged: Vec<Moment> = Vec::new();
    for moment in moments {
        match merged.last_mut() {
            Some(last) if moment.from <= last.to + TOGETHER => {
                let to = last.to.max(moment.to);
                // The longer of the two tells the reason, and so does the
                // one that names a program.
                let longer = moment.to - moment.from > last.to - last.from;
                if (moment.top.is_some(), longer) > (last.top.is_some(), !longer) {
                    let from = last.from;
                    *last = Moment { from, ..moment };
                }
                last.to = to;
            }
            _ => merged.push(moment),
        }
    }
    merged.sort_by_key(|moment| std::cmp::Reverse(moment.to - moment.from));
    merged.truncate(MOMENTS);
    merged.sort_by_key(|moment| moment.from);
    merged
}

/// A program and the processor share it had over the recorded day.
#[derive(Clone, Debug, PartialEq)]
pub struct Share {
    pub name: String,
    pub cpu: f64,
}

/// The programs that took the most, all their processes together.
pub fn busiest(table: &HistoryTable) -> Vec<Share> {
    let mut shares: Vec<Share> = Vec::new();
    for process in &table.processes {
        if process.pid <= 4 || !process.cpu.is_finite() {
            continue;
        }
        match shares
            .iter_mut()
            .find(|share| share.name.eq_ignore_ascii_case(&process.name))
        {
            Some(share) => share.cpu += process.cpu,
            None => shares.push(Share {
                name: process.name.clone(),
                cpu: process.cpu,
            }),
        }
    }
    shares.retain(|share| share.cpu >= 0.05);
    shares.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then_with(|| a.name.cmp(&b.name)));
    shares.truncate(PROGRAMS);
    shares
}

/// The part of the day the ribbon shows: from the hour of the first reading
/// to the last, and no less than four hours. `start` is the local midnight,
/// so whole hours are counted from it.
pub fn span(series: &HistorySeries, start: i64, end: i64) -> (i64, i64) {
    const HOUR: i64 = 60 * MINUTE;
    let known: Vec<i64> = series
        .series
        .get("cpu")
        .map(|column| {
            series
                .ts
                .iter()
                .zip(&column.mean)
                .filter_map(|(ts, mean)| mean.map(|_| *ts))
                .collect()
        })
        .unwrap_or_default();
    let (Some(first), Some(last)) = (known.first(), known.last()) else {
        return (start, end);
    };
    let from = start + (first - start).div_euclid(HOUR).max(0) * HOUR;
    let to = (start + ((last - start).div_euclid(HOUR) + 1) * HOUR).min(end);
    (
        from.min(to - LEAST_SPAN).max(start),
        to.max(start + LEAST_SPAN),
    )
}

/// The processor's load at `points` even steps from `from` to `to`, between
/// the mean and the highest reading, so that short jumps show. None where
/// nothing was recorded.
pub fn curve(series: &HistorySeries, from: i64, to: i64, points: usize) -> Vec<Option<f64>> {
    let Some(column) = series.series.get("cpu") else {
        return vec![None; points];
    };
    let step = (to - from).max(1) as f64 / points.max(1) as f64;
    let mut sums = vec![(0_f64, 0_u32); points];
    for ((ts, mean), high) in series.ts.iter().zip(&column.mean).zip(&column.high) {
        let Some(mean) = mean else { continue };
        let load = (mean + high.unwrap_or(*mean)) / 2.;
        let at = (*ts - from) as f64 / step;
        if at >= 0. && (at as usize) < points && load.is_finite() {
            let slot = &mut sums[at as usize];
            *slot = (slot.0 + load, slot.1 + 1);
        }
    }
    let known: Vec<Option<f64>> = sums
        .iter()
        .map(|(sum, count)| (*count > 0).then(|| sum / f64::from(*count)))
        .collect();
    // A lone empty step between two readings is the grid's, not a gap.
    (0..points)
        .map(|i| {
            known[i].or_else(|| {
                let before = i.checked_sub(1).and_then(|i| known[i])?;
                let after = known.get(i + 1).copied().flatten()?;
                Some((before + after) / 2.)
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use argus_core::history::{
        Column, HistoryEvent, HistoryEvents, HistorySeries, HistoryTable, HistoryTop, ResourceKind,
        TableProcess,
    };

    use super::{MINUTE, busiest, curve, moments, span};

    fn event(kind: ResourceKind, from: i64, to: i64, top: Option<&str>) -> HistoryEvent {
        HistoryEvent::Resource {
            kind,
            from: from * MINUTE,
            to: to * MINUTE,
            peak: 95.,
            peak_at: from * MINUTE,
            top: top.map(|name| HistoryTop {
                name: name.into(),
                share: 0.6,
                mean: 50.,
            }),
        }
    }

    #[test]
    fn moments_close_together_are_one_and_keep_their_reason() {
        let told = moments(&HistoryEvents {
            events: vec![
                event(ResourceKind::Net, 0, 500, None),
                event(ResourceKind::Disk, 102, 130, Some("TiWorker.exe")),
                event(ResourceKind::Cpu, 100, 104, None),
                event(ResourceKind::Cpu, 300, 309, Some("Photoshop.exe")),
            ],
            truncated: false,
        });
        assert_eq!(told.len(), 2);
        assert_eq!((told[0].from, told[0].to), (100 * MINUTE, 130 * MINUTE));
        assert_eq!(told[0].kind, ResourceKind::Disk);
        assert_eq!(told[1].top.as_ref().unwrap().name, "Photoshop.exe");
    }

    #[test]
    fn a_program_counts_with_all_its_processes() {
        let row = |pid, name: &str, cpu| TableProcess {
            pid,
            name: name.into(),
            cpu,
            ..Default::default()
        };
        let shares = busiest(&HistoryTable {
            recorded: 1,
            processes: vec![
                row(0, "Idle", 90.),
                row(10, "a.exe", 3.),
                row(11, "b.exe", 2.),
                row(12, "B.exe", 2.),
                row(13, "c.exe", 0.),
            ],
        });
        let names: Vec<_> = shares.iter().map(|share| share.name.as_str()).collect();
        assert_eq!(names, ["b.exe", "a.exe"]);
    }

    #[test]
    fn the_ribbon_spans_the_recorded_hours() {
        let mut series = HistorySeries {
            ts: vec![545 * MINUTE, 547 * MINUTE, 900 * MINUTE],
            ..Default::default()
        };
        series.series.insert(
            "cpu".into(),
            Column {
                mean: vec![Some(20.), None, Some(40.)],
                low: vec![None; 3],
                high: vec![Some(40.), None, Some(40.)],
            },
        );
        let (from, to) = span(&series, 0, 910 * MINUTE);
        assert_eq!((from, to), (540 * MINUTE, 910 * MINUTE));
        let curve = curve(&series, from, to, 37);
        assert_eq!(curve[0], Some(30.));
        assert_eq!(curve[5], None);
        assert_eq!(curve[36], Some(40.));
        assert_eq!(span(&HistorySeries::default(), 0, 9), (0, 9));
    }
}
