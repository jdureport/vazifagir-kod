//! The day ribbon: one day of the computer as a wave, a drop on each time it
//! slowed down, what happened then, and who took the most
//! (`argus_view_logic::day`). It reads the recorded history itself, away
//! from the interface's thread, when the page opens and each minute after.
use super::*;

use argus_core::history::{
    self as recorded, HistoryEvents, HistorySeries, HistoryTable, ResourceKind,
};
use argus_view_logic::day::{self as logic, Moment, Share};
use argus_view_logic::today::short_name;

use super::history::{clock, duration_label, local_midnight};
use crate::frontend::layout::anchor_probe;
use crate::frontend::widgets::Tone;

const DAY: i64 = 86_400_000;
const HOUR: i64 = 3_600_000;
/// Two minutes a point: a day keeps under a thousand.
const BUCKET: i64 = 120_000;
/// Steps the wave is drawn in.
const POINTS: usize = 240;
/// How long the readings of a day stand before they are read again.
const FRESH: Duration = Duration::from_secs(60);
const CARD: f32 = 20.;
const SIDE: f32 = 328.;
const PIN: (f32, f32) = (58., 30.);
/// The strip of hours under the wave.
const HOURS: f32 = 24.;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Which {
    #[default]
    Today,
    Yesterday,
}

impl Which {
    const ALL: [Which; 2] = [Which::Today, Which::Yesterday];

    const fn as_str(self) -> &'static str {
        match self {
            Which::Today => "today",
            Which::Yesterday => "yesterday",
        }
    }
}

/// One day as read.
struct Read {
    from: i64,
    to: i64,
    curve: Vec<Option<f64>>,
    moments: Vec<Moment>,
    busiest: Vec<Share>,
}

#[derive(Default)]
pub(in crate::frontend) struct DayState {
    which: Which,
    read: Option<Rc<Read>>,
    /// When it was read, and which day.
    at: Option<(Instant, Which)>,
    /// The request under way: an answer to an earlier one is dropped.
    asked: u64,
    waiting: bool,
    chosen: Option<usize>,
    area: Rc<Cell<Size<Pixels>>>,
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |past| past.as_millis() as i64)
}

/// An executable's name as people say it.
fn spoken(exe: &str) -> String {
    let stem = exe
        .get(..exe.len().saturating_sub(4))
        .filter(|_| exe.to_ascii_lowercase().ends_with(".exe"))
        .unwrap_or(exe);
    let mut letters = stem.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

impl Desktop {
    /// Reads the day shown unless it was read just now.
    pub(in crate::frontend) fn load_day(&mut self, cx: &mut Context<Self>) {
        let which = self.day.which;
        let fresh = self
            .day
            .at
            .is_some_and(|(at, day)| day == which && at.elapsed() < FRESH);
        if fresh || self.day.waiting {
            return;
        }
        let now = now();
        let midnight = local_midnight(now);
        let (start, end) = match which {
            Which::Today => (midnight, now),
            // From the midnight before, whatever the length of that day.
            Which::Yesterday => (local_midnight(midnight - DAY / 2), midnight),
        };
        self.day.asked += 1;
        self.day.waiting = true;
        let asked = self.day.asked;
        let sample = self.options.fixture.is_some();
        let dir = self.host.history_dir().read().clone();
        let task = cx.background_executor().spawn(async move {
            let (series, events, table) = if sample {
                sample_day(start)
            } else {
                (
                    recorded::plot_series(&dir, start, end, BUCKET, start, &["cpu".to_owned()]),
                    recorded::events(&dir, start, end).unwrap_or_default(),
                    recorded::table(&dir, start, end, "cpu", 0),
                )
            };
            let end = if sample { start + 20 * HOUR } else { end };
            let (from, to) = logic::span(&series, start, end);
            Read {
                from,
                to,
                curve: logic::curve(&series, from, to, POINTS),
                moments: logic::moments(&events),
                busiest: logic::busiest(&table),
            }
        });
        cx.spawn(async move |this, cx| {
            let read = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.day.asked != asked {
                    return;
                }
                this.day.waiting = false;
                this.day.at = Some((Instant::now(), which));
                let count = read.moments.len();
                this.day.read = Some(Rc::new(read));
                this.day.chosen = this.day.chosen.filter(|chosen| *chosen < count);
                this.redraw_day(cx);
            });
        })
        .detach();
    }

    fn redraw_day(&self, cx: &mut Context<Self>) {
        self.refresh_region(regions::RegionKind::Page, cx);
        cx.notify();
    }

    fn choose_day(&mut self, which: Which, cx: &mut Context<Self>) {
        if which == self.day.which {
            return;
        }
        self.day.which = which;
        self.day.read = None;
        self.day.chosen = None;
        self.day.waiting = false;
        self.load_day(cx);
        self.redraw_day(cx);
    }

    pub(in crate::frontend) fn day_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let page = div()
            .flex_1()
            .min_h_0()
            .mx(px(12.))
            .mb(px(6.))
            .flex()
            .gap(px(12.));
        let message = |head: &str, hint: Option<&str>, action: Option<AnyElement>| {
            let p = self.nav.palette;
            self.glass_card()
                .flex_1()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(px(8.))
                .child(
                    div()
                        .text_size(theme::font(17.))
                        .font_weight(theme::LABEL_WEIGHT)
                        .child(label(head)),
                )
                .children(hint.map(|hint| div().text_color(p.muted).child(label(hint))))
                .children(action)
        };
        if !self.held.settings.history && self.options.fixture.is_none() {
            let action = self
                .btn("day-turn-on", label("day.offAction"), None, Tone::Accent)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.act(
                        FrontendAction::SettingsSection("history".into()),
                        window,
                        cx,
                    );
                }))
                .into_any_element();
            return page
                .child(message("day.off", Some("day.offHint"), Some(action)))
                .into_any_element();
        }
        let Some(read) = self.day.read.clone() else {
            return page
                .child(message("day.loading", None, None))
                .into_any_element();
        };
        let recorded = read.curve.iter().any(Option::is_some);
        let chosen = self
            .day
            .chosen
            .or_else(|| {
                // The longest first.
                (0..read.moments.len())
                    .max_by_key(|&index| read.moments[index].to - read.moments[index].from)
            })
            .filter(|_| recorded);
        page.child(self.ribbon_card(&read, recorded, chosen, window, cx))
            .child(
                div()
                    .w(px(SIDE))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .children(
                        chosen
                            .and_then(|index| read.moments.get(index))
                            .map(|moment| self.moment_card(moment, cx)),
                    )
                    .child(self.busiest_card(&read)),
            )
            .into_any_element()
    }

    fn glass_card(&self) -> Div {
        let p = self.nav.palette;
        div()
            .rounded(px(CARD))
            .border_1()
            .border_color(theme::token("glass-edge", p.dark))
            .bg(p.layer)
    }

    fn ribbon_card(
        &self,
        read: &Rc<Read>,
        recorded: bool,
        chosen: Option<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let which = self.day.which;
        let count = read.moments.len();
        let (head, hint) = if !recorded {
            (label("day.empty"), "day.emptyHint")
        } else if count == 0 {
            (
                label(&format!("day.calm.{}", which.as_str())),
                "day.calmHint",
            )
        } else {
            let head = match which {
                Which::Today => tr!("day.title.today", count = count),
                Which::Yesterday => tr!("day.title.yesterday", count = count),
            };
            (head, "day.hint")
        };
        let days = Which::ALL.map(|option| {
            self.btn(
                SharedString::from(format!("day-{}", option.as_str())),
                label(&format!("day.range.{}", option.as_str())),
                None,
                if option == which {
                    Tone::Accent
                } else {
                    Tone::Plain
                },
            )
            .on_click(cx.listener(move |this, _, _, cx| this.choose_day(option, cx)))
        });
        let area = self.day.area.get();
        let (width, height) = (f32::from(area.width), f32::from(area.height));
        let wave_height = (height - HOURS).max(0.);
        let span = (read.to - read.from).max(1) as f64;
        let across = |ts: i64| ((ts - read.from) as f64 / span) as f32 * width;
        // Whole hours, as many as have room.
        let hours = (read.to - read.from).div_euclid(HOUR).max(1);
        let fit = (width / 64.).floor().max(1.) as i64;
        let every = [1, 2, 3, 4, 6, 12]
            .into_iter()
            .find(|every| hours / every <= fit)
            .unwrap_or(12);
        let ticks = (0..=hours)
            .step_by(every as usize)
            .map(|hour| read.from + hour * HOUR)
            .filter(|ts| *ts <= read.to)
            .map(|ts| {
                let x = across(ts);
                div()
                    .absolute()
                    .bottom_0()
                    .left(px(x.min(width - 36.).max(0.)))
                    .text_size(theme::font(11.5))
                    .text_color(p.muted)
                    .child(clock(ts, false))
            })
            .collect::<Vec<_>>();
        let mut taken: Vec<(f32, f32)> = Vec::new();
        let pins = read
            .moments
            .iter()
            .enumerate()
            .map(|(index, moment)| {
                let middle = moment.from + (moment.to - moment.from) / 2;
                let x = (across(middle) - PIN.0 / 2.).clamp(0., (width - PIN.0).max(0.));
                let at = ((middle - read.from) as f64 / span * POINTS as f64) as usize;
                let near = at.saturating_sub(3)..(at + 4).min(POINTS);
                let load = read
                    .curve
                    .get(near)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .copied()
                    .fold(0., f64::max);
                let mut y = (wave_height * (1. - load as f32 / 100.) - PIN.1 / 2.)
                    .clamp(0., (wave_height - PIN.1).max(0.));
                // One beside another steps below it.
                while taken
                    .iter()
                    .any(|(tx, ty)| (tx - x).abs() < PIN.0 + 4. && (ty - y).abs() < PIN.1 + 4.)
                    && y + 2. * PIN.1 + 4. <= wave_height
                {
                    y += PIN.1 + 4.;
                }
                taken.push((x, y));
                self.pin(index, moment, (x, y), chosen == Some(index), cx)
            })
            .collect::<Vec<_>>();
        let measured = self.day.area.clone();
        let owner = cx.entity().downgrade();
        let probe = canvas(
            move |bounds, window, cx| {
                if !state::size_changed(measured.get(), bounds.size, window.scale_factor()) {
                    return;
                }
                measured.set(bounds.size);
                window.defer_presentation_until_layout();
                window.defer(cx, move |_, cx| {
                    let _ = owner.update(cx, |this, cx| this.redraw_day(cx));
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let trend = read.clone();
        let colour = p.accent;
        let wave = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                let scale = window.scale_factor();
                let size = (
                    (f32::from(bounds.size.width) * scale).round() as u32,
                    (f32::from(bounds.size.height) * scale).round() as u32,
                );
                if size.0 == 0 || size.1 == 0 {
                    return;
                }
                if let Some(image) =
                    charts::sparkline_image(&trend.curve, 105., size, scale, colour, window)
                {
                    let _ = window.paint_image(bounds, bounds, Corners::default(), image, 0, false);
                }
            },
        );
        let _ = window;
        self.glass_card()
            .flex_1()
            .min_w_0()
            .h_full()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(
                div()
                    .flex()
                    .items_start()
                    .justify_between()
                    .gap(px(12.))
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(theme::font(18.))
                                    .font_weight(theme::LABEL_WEIGHT)
                                    .child(head),
                            )
                            .child(div().mt(px(2.)).text_color(p.muted).child(label(hint))),
                    )
                    .child(div().flex().flex_shrink_0().gap(px(8.)).children(days)),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .when(recorded && height > 0., |ribbon| {
                        ribbon
                            .child(
                                wave.absolute()
                                    .left_0()
                                    .right_0()
                                    .top_0()
                                    .h(px(wave_height)),
                            )
                            .children(ticks)
                            .children(pins)
                    })
                    .child(probe),
            )
            .into_any_element()
    }

    fn pin(
        &self,
        index: usize,
        moment: &Moment,
        at: (f32, f32),
        chosen: bool,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let time = clock(moment.from, false);
        let title = SharedString::from(tr!("day.pin", time = time, title = moment_title(moment)));
        let tip = title.clone();
        div()
            .id(("day-pin", index))
            .absolute()
            .left(px(at.0))
            .top(px(at.1))
            .w(px(PIN.0))
            .h(px(PIN.1))
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .font_weight(theme::LABEL_WEIGHT)
            .border_2()
            .border_color(hsla(0., 0., 1., 0.9))
            .when(chosen, |pin| {
                pin.bg(theme::gradient(155., "bubble-start", "bubble-end", p.dark))
                    .text_color(hsla(0., 0., 1., 1.))
            })
            .when(!chosen, |pin| {
                pin.bg(theme::gradient(160., "frozen-start", "frozen-end", p.dark))
                    .text_color(theme::token("frozen-ink", p.dark))
            })
            .cursor_pointer()
            .hover(|pin| pin.opacity(0.92))
            .role(Role::Button)
            .aria_label(title)
            .tooltip(move |window, cx| widgets::tooltip(tip.clone(), window, cx))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.day.chosen = Some(index);
                this.redraw_day(cx);
            }))
            .child(time)
            .when(self.options.test, |pin| {
                pin.child(anchor_probe(
                    format!("day-pin:{index}"),
                    self.nav.anchors.clone(),
                ))
            })
            .into_any_element()
    }

    fn moment_card(&self, moment: &Moment, cx: &mut Context<Self>) -> AnyElement {
        let p = self.nav.palette;
        let white = |alpha| hsla(0., 0., 1., alpha);
        let exe = moment
            .top
            .as_ref()
            .map(|top| top.name.to_ascii_lowercase())
            .unwrap_or_default();
        let text = match exe.as_str() {
            "tiworker.exe" | "trustedinstaller.exe" | "wuauclt.exe" | "mousocoreworker.exe" => {
                label("day.update")
            }
            "msmpeng.exe" => label("day.defender"),
            _ => {
                let key = logic::slows(moment.kind).unwrap_or("cpu");
                let peak = match moment.kind {
                    ResourceKind::Disk => theme::bytes(moment.peak, false),
                    _ => theme::cpu(moment.peak),
                };
                argus_core::i18n::format(&format!("day.{key}.text"), &[("peak", &peak)])
            }
        };
        let button = |id: &'static str, text: &str, page: Page, cx: &mut Context<Self>| {
            self.btn(id, label(text), None, Tone::Plain)
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.act(FrontendAction::Page(page), window, cx);
                }))
        };
        div()
            .flex_shrink_0()
            .rounded(px(CARD))
            .px(px(18.))
            .py(px(16.))
            .bg(theme::primary(p.dark))
            .text_color(white(1.))
            .child(
                div()
                    .text_size(theme::font(12.))
                    .text_color(white(0.86))
                    .child(tr!(
                        "day.when",
                        time = clock(moment.from, false),
                        duration = duration_label(moment.to - moment.from)
                    )),
            )
            .child(
                div()
                    .mt(px(4.))
                    .text_size(theme::font(17.))
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(moment_title(moment)),
            )
            .child(div().mt(px(6.)).text_color(white(0.92)).child(text))
            .child(
                div()
                    .mt(px(13.))
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .text_color(p.ink)
                    .child(button("day-history", "day.history", Page::History, cx))
                    .child(button("day-startup", "day.startup", Page::Startup, cx)),
            )
            .into_any_element()
    }

    fn busiest_card(&self, read: &Read) -> AnyElement {
        let p = self.nav.palette;
        let most = read.busiest.first().map_or(1., |share| share.cpu);
        let rows = read.busiest.iter().map(|share| {
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(div().w(px(110.)).truncate().child(spoken(&share.name)))
                .child(
                    div()
                        .flex_1()
                        .h(px(8.))
                        .rounded_full()
                        .bg(p.accent.opacity(0.12))
                        .child(
                            div()
                                .h_full()
                                .w(relative((share.cpu / most).clamp(0.03, 1.) as f32))
                                .rounded_full()
                                .bg(theme::primary(p.dark)),
                        ),
                )
                .child(
                    div()
                        .w(px(48.))
                        .text_right()
                        .text_color(p.muted)
                        .child(tr!("day.share", cpu = theme::cpu(share.cpu))),
                )
        });
        self.glass_card()
            .flex_shrink_0()
            .px(px(18.))
            .py(px(15.))
            .flex()
            .flex_col()
            .gap(px(11.))
            .child(
                div()
                    .text_size(theme::font(14.))
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(label("day.busiest")),
            )
            .children(rows)
            .when(read.busiest.is_empty(), |card| {
                card.child(div().text_color(p.muted).child(label("day.busiestEmpty")))
            })
            .into_any_element()
    }
}

/// What a moment was: the resource, and the program if one is known.
fn moment_title(moment: &Moment) -> String {
    let key = logic::slows(moment.kind).unwrap_or("cpu");
    match &moment.top {
        Some(top) => {
            let name = spoken(&top.name);
            argus_core::i18n::format(
                &format!("day.{key}.by"),
                &[("name", &short_name(&name).to_owned())],
            )
        }
        None => label(&format!("day.{key}.title")),
    }
}

/// A working day for a test window, which has no history of its own.
fn sample_day(start: i64) -> (HistorySeries, HistoryEvents, HistoryTable) {
    let minute = 60_000;
    let bumps = [(575, 12., 70.), (790, 26., 78.), (1010, 11., 82.)];
    let ts: Vec<i64> = (480..1200).step_by(2).map(|m| start + m * minute).collect();
    let load: Vec<Option<f64>> = (480..1200)
        .step_by(2)
        .map(|m| {
            let base = 14. + 6. * (m as f64 * 0.31).sin() + 4. * (m as f64 * 0.77).sin();
            let bump: f64 = bumps
                .iter()
                .map(|(at, wide, high)| high * (-((m - at) as f64 / wide).powi(2)).exp())
                .sum();
            Some((base + bump).clamp(1., 98.))
        })
        .collect();
    let mut series = HistorySeries {
        bucket: BUCKET,
        ts,
        ..Default::default()
    };
    series.series.insert(
        "cpu".into(),
        recorded::Column {
            low: load.clone(),
            high: load.clone(),
            mean: load,
        },
    );
    let event = |kind, from: i64, to: i64, peak, name: &str| recorded::HistoryEvent::Resource {
        kind,
        from: start + from * minute,
        to: start + to * minute,
        peak,
        peak_at: start + from * minute,
        top: Some(recorded::HistoryTop {
            name: name.into(),
            share: 0.6,
            mean: 40.,
        }),
    };
    let events = HistoryEvents {
        events: vec![
            event(ResourceKind::Cpu, 569, 581, 91., "chrome.exe"),
            event(ResourceKind::Disk, 777, 804, 210e6, "TiWorker.exe"),
            event(ResourceKind::Mem, 1005, 1014, 94., "Photoshop.exe"),
        ],
        truncated: false,
    };
    let row = |pid, name: &str, cpu| recorded::TableProcess {
        pid,
        name: name.into(),
        cpu,
        ..Default::default()
    };
    let table = HistoryTable {
        recorded: 12 * HOUR,
        processes: vec![
            row(10, "Photoshop.exe", 6.8),
            row(11, "chrome.exe", 4.1),
            row(12, "TiWorker.exe", 1.9),
            row(13, "Figma.exe", 1.2),
            row(14, "Telegram.exe", 0.4),
        ],
    };
    (series, events, table)
}
