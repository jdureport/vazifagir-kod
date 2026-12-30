//! The Today page: memory as a vessel of water with a bubble for each
//! program, what slows the computer down, what the chosen program is, and
//! the modes that share the computer's power out
//! (`argus_view_logic::today`).
use super::*;

use argus_core::ProcessRow;
use argus_core::app_windows::WindowAction;
use argus_view_logic::today::{
    self as logic, BUBBLES, Care, Cause, Drop, Kind, Mode, Program, Pulse, Vessel,
};
use gpui_kit::gpui::BoxShadow;

use crate::app_command::UiCommand;
use crate::frontend::layout::anchor_probe;
use crate::frontend::widgets::{ButtonExt, Tone};

/// The bubble of the programs too light for one of their own.
const REST: &str = "rest";
const SIDE: f32 = 328.;
const SIDE_NARROW: f32 = 268.;
/// The page's width from which the side column has its full width.
const ROOMY: f32 = 860.;
const CARD: f32 = 20.;
const VESSEL: f32 = 28.;
/// The least the layer of Windows shows, for its two lines.
const SYSTEM_LEAST: f32 = 52.;

/// What the page keeps between samples.
#[derive(Default)]
pub(in crate::frontend) struct TodayState {
    /// The key of the program chosen, or `REST`.
    selected: Option<String>,
    pulse: Pulse,
    vessel: Option<(u64, Rc<Vessel>)>,
    /// The vessel's box, as last laid out.
    area: Rc<Cell<Size<Pixels>>>,
    /// Where each bubble was, as shares of the water.
    places: HashMap<String, (f32, f32)>,
    mode: Mode,
    /// The processes the mode put in efficiency mode itself: only these go
    /// back when it ends.
    eased: Vec<(u32, i64)>,
}

/// A bubble as it is drawn.
struct Bubble {
    key: String,
    name: String,
    size: String,
    icon: Option<u32>,
    frozen: bool,
    drop: Drop,
}

/// A bubble's look, on the page and in the tray's panel.
pub(in crate::frontend) struct Face {
    pub name: String,
    pub size: String,
    pub image: Option<Arc<Image>>,
    /// Without an icon, the first letter of the name stands for it.
    pub letter: bool,
    pub frozen: bool,
    pub chosen: bool,
    /// Where it lies in its parent.
    pub drop: Drop,
}

impl Face {
    pub(in crate::frontend) fn draw(self, p: Palette, window: &mut Window, cx: &App) -> Div {
        let token = |name: &str| theme::token(name, p.dark);
        let Drop { x, y, r } = self.drop;
        let (start, end, ink) = if self.frozen {
            ("frozen-start", "frozen-end", token("frozen-ink"))
        } else {
            ("bubble-start", "bubble-end", white(1.))
        };
        let font = theme::font(if r > 62. {
            16.
        } else if r > 42. {
            13.5
        } else {
            12.
        });
        let small = theme::font(if r > 62. { 13. } else { 11.5 });
        let lines = f32::from(font + small) * 1.35;
        // The widest line that fits in the circle at that height.
        let room = 2. * (r * r - (lines / 2.).powi(2)).max(0.).sqrt() - 8.;
        let named = f32::from(theme::text_width(&self.name, font, window, cx)) * 1.06 <= room
            && f32::from(theme::text_width(&self.size, small, window, cx)) <= room;
        let image = self.image;
        // Name and size alone; with room above them, the icon as well.
        let pictured = named && r > 58.;
        let picture = |length: f32| {
            image.clone().map(|image| {
                img(image)
                    .size(px(length))
                    .flex_shrink_0()
                    .into_any_element()
            })
        };
        let content = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .whitespace_nowrap()
            .when(pictured, |face| {
                face.children(
                    picture((r * 0.34).clamp(20., 36.)).map(|image| div().mb(px(4.)).child(image)),
                )
            })
            .when(named, |face| {
                face.child(
                    div()
                        .text_size(font)
                        .font_weight(theme::LABEL_WEIGHT)
                        .child(self.name.clone()),
                )
                .child(
                    div()
                        .text_size(small)
                        .text_color(ink.opacity(0.88))
                        .child(self.size.clone()),
                )
            })
            .when(!named, |face| {
                // Its icon, or the first letter of its name.
                let letter = self.name.chars().next().filter(|_| self.letter);
                match picture((r * 0.95).clamp(12., 30.)) {
                    Some(image) => face.child(image),
                    None => face.children(letter.map(|letter| {
                        div()
                            .text_size(theme::font((r * 0.62).clamp(11., 20.)))
                            .font_weight(theme::LABEL_WEIGHT)
                            .child(letter.to_uppercase().to_string())
                    })),
                }
            });
        // The light on the glass: a soft glow near the top left.
        let light = if self.frozen { 0.95 } else { 0.42 };
        let glow = div()
            .absolute()
            .left(px(r * 0.56))
            .top(px(r * 0.32))
            .w(px(r * 0.26))
            .h(px(r * 0.1))
            .rounded_full()
            .bg(white(light * 0.7))
            .shadow(vec![BoxShadow {
                color: white(light),
                offset: point(px(0.), px(0.)),
                blur_radius: px(r * 0.16),
                spread_radius: px(r * 0.03),
                inset: false,
            }]);
        div()
            .absolute()
            .left(px(x - r))
            .top(px(y - r))
            .size(px(2. * r))
            .rounded_full()
            .bg(theme::gradient(155., start, end, p.dark))
            .text_color(ink)
            .border_color(if self.chosen { white(1.) } else { white(0.28) })
            .when(self.chosen, |bubble| bubble.border_3())
            .when(!self.chosen, |bubble| bubble.border_1())
            .shadow(vec![BoxShadow {
                color: hsla(0.64, 0.8, 0.3, if self.chosen { 0.5 } else { 0.28 }),
                offset: point(px(0.), px(r * 0.1)),
                blur_radius: px(r * 0.24),
                spread_radius: px(0.),
                inset: false,
            }])
            .child(glow)
            .child(content)
    }
}

fn white(alpha: f32) -> Hsla {
    hsla(0., 0., 1., alpha)
}

impl Desktop {
    pub(in crate::frontend) fn today_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(snapshot) = self.snapshot.clone() else {
            return div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .child(tr!("shell.loadingProcesses"))
                .into_any_element();
        };
        let vessel = self.today_vessel(&snapshot);
        // The program chosen has ended: the heaviest takes its place.
        if self
            .today
            .selected
            .as_deref()
            .is_some_and(|key| key != REST && vessel.program(key).is_none())
        {
            self.today.selected = None;
        }
        let page = f32::from(self.page_bar_width(window));
        let side = if page < ROOMY { SIDE_NARROW } else { SIDE };
        let scroll = window
            .use_keyed_state("today-side-scroll", cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        div()
            .flex_1()
            .min_h_0()
            .mx(px(12.))
            .mb(px(6.))
            .flex()
            .gap(px(12.))
            .child(self.vessel_card(&vessel, window, cx))
            .child(
                div()
                    .id("today-side")
                    .w(px(side))
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .gap(px(12.))
                    .overflow_y_scroll()
                    .track_scroll(&scroll)
                    .child(self.slow_card(&snapshot, &vessel, cx))
                    .child(self.program_card(&snapshot, &vessel, cx))
                    .child(self.mode_card(cx)),
            )
            .into_any_element()
    }

    /// The memory of this sample, shared out; the pulse follows it.
    pub(in crate::frontend) fn today_vessel(
        &mut self,
        snapshot: &argus_core::Snapshot,
    ) -> Rc<Vessel> {
        let vessel = match &self.today.vessel {
            Some((seq, vessel)) if *seq == self.sequence => vessel.clone(),
            _ => {
                let vessel = Rc::new(Vessel::of(snapshot));
                self.today.vessel = Some((self.sequence, vessel.clone()));
                vessel
            }
        };
        self.today.pulse.follow(snapshot, &vessel);
        vessel
    }

    /// Opens the page with the program `key` chosen.
    pub(in crate::frontend) fn show_today(
        &mut self,
        key: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if key.is_some() {
            self.today.selected = key;
        }
        self.act(FrontendAction::Page(Page::Today), window, cx);
        self.refresh_region(regions::RegionKind::Page, cx);
        cx.notify();
    }

    pub(in crate::frontend) fn meeting(&self) -> bool {
        self.today.mode == Mode::Meeting
    }

    /// Turns the meeting mode on, or back to normal.
    pub(in crate::frontend) fn toggle_meeting(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mode = if self.meeting() {
            Mode::Normal
        } else {
            Mode::Meeting
        };
        self.set_mode(mode, window, cx);
        self.refresh_tray(cx);
    }

    /// A pane of glass on the window's ground.
    fn glass(&self) -> Div {
        let p = self.nav.palette;
        div()
            .rounded(px(CARD))
            .border_1()
            .border_color(theme::token("glass-edge", p.dark))
            .bg(p.layer)
    }

    fn vessel_card(
        &mut self,
        vessel: &Vessel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let figure = div()
            .flex()
            .items_baseline()
            .gap(px(6.))
            .flex_shrink_0()
            .whitespace_nowrap()
            .child(
                div()
                    .text_size(theme::font(28.))
                    .font_family(theme::display_font())
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(theme::memory(vessel.used as f64)),
            )
            .child(
                div()
                    .text_color(p.muted)
                    .child(tr!("today.of", total = theme::memory(vessel.total as f64))),
            );
        let head = div()
            .flex()
            .items_end()
            .justify_between()
            .gap(px(16.))
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(theme::font(18.))
                            .font_weight(theme::LABEL_WEIGHT)
                            .child(label("today.title")),
                    )
                    .child(
                        div()
                            .mt(px(2.))
                            .text_color(p.muted)
                            .child(label("today.hint")),
                    ),
            )
            .child(figure);
        self.glass()
            .flex_1()
            .min_w_0()
            .h_full()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(head)
            .child(self.vessel(vessel, window, cx))
            .into_any_element()
    }

    /// The vessel: the water as high as the memory in use, Windows at the
    /// bottom, and the bubbles between.
    fn vessel(
        &mut self,
        vessel: &Vessel,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let area = self.today.area.get();
        let (width, height) = (f32::from(area.width), f32::from(area.height));
        let share = |bytes: u64| {
            if vessel.total == 0 {
                0.
            } else {
                (bytes as f64 / vessel.total as f64) as f32
            }
        };
        let system = (height * share(vessel.system))
            .max(SYSTEM_LEAST)
            .min(height);
        let level = (height * share(vessel.used)).max(system).min(height);
        let surface = height - level;
        let bubbles = self.bubbles(vessel, width, level - system);
        let selected = self.selected_program(vessel);
        let bubbles: Vec<AnyElement> = bubbles
            .into_iter()
            .enumerate()
            .map(|(index, bubble)| {
                let chosen = selected == Some(bubble.key.as_str());
                self.bubble(index, bubble, surface, chosen, window, cx)
            })
            .collect();
        let measured = self.today.area.clone();
        let owner = cx.entity().downgrade();
        let probe = canvas(
            move |bounds, window, cx| {
                if !state::size_changed(measured.get(), bounds.size, window.scale_factor()) {
                    return;
                }
                measured.set(bounds.size);
                window.defer_presentation_until_layout();
                window.defer(cx, move |_, cx| {
                    let _ = owner.update(cx, |this, cx| {
                        this.refresh_region(regions::RegionKind::Page, cx);
                        cx.notify();
                    });
                });
            },
            |_, _, _, _| {},
        )
        .absolute()
        .inset_0();
        let water = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(px(level))
            .rounded_b(px(VESSEL - 2.))
            .when(surface < VESSEL, |water| water.rounded_t(px(VESSEL - 2.)))
            .bg(theme::gradient(180., "water-top", "water-bottom", p.dark));
        let windows = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom_0()
            .h(px(system))
            .rounded_b(px(VESSEL - 2.))
            .bg(theme::gradient(180., "system-top", "system-bottom", p.dark))
            .text_color(white(1.))
            .px(px(20.))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .font_weight(theme::LABEL_WEIGHT)
                            .child(label("today.system")),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(theme::font(12.))
                            .text_color(white(0.82))
                            .child(label("today.systemNote")),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(theme::font(16.))
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(theme::memory(vessel.system as f64)),
            );
        div()
            .flex_1()
            .min_h_0()
            .relative()
            .rounded(px(VESSEL))
            .border_2()
            .border_color(theme::token("glass-edge", p.dark))
            .bg(theme::gradient(180., "vessel-top", "vessel-bottom", p.dark))
            // Nothing is placed before the box is measured.
            .when(height > 0., |glass| {
                glass.child(water).child(windows).children(bubbles)
            })
            .child(probe)
            .into_any_element()
    }

    /// The bubbles in the water, `width` by `height`.
    fn bubbles(&mut self, vessel: &Vessel, width: f32, height: f32) -> Vec<Bubble> {
        let heavy = &vessel.programs[..vessel.programs.len().min(BUBBLES)];
        let rest = &vessel.programs[heavy.len()..];
        let rest_memory: u64 = rest.iter().map(|program| program.memory).sum();
        let mut items: Vec<(&str, f64)> = heavy
            .iter()
            .map(|program| (program.key.as_str(), program.memory as f64))
            .collect();
        if rest_memory > 0 {
            items.push((REST, rest_memory as f64));
        }
        let drops = logic::pack(&items, &self.today.places, width, height);
        let places = items
            .iter()
            .zip(&drops)
            .map(|((key, _), drop)| ((*key).to_owned(), (drop.x / width, drop.y / height)))
            .collect();
        if !drops.is_empty() {
            self.today.places = places;
        }
        drops
            .into_iter()
            .enumerate()
            .map(|(index, drop)| match heavy.get(index) {
                Some(program) => Bubble {
                    key: program.key.clone(),
                    name: logic::short_name(&program.name).to_owned(),
                    size: if program.frozen {
                        label("today.frozen")
                    } else {
                        theme::memory(program.memory as f64)
                    },
                    icon: program.icon,
                    frozen: program.frozen,
                    drop,
                },
                None => Bubble {
                    key: REST.to_owned(),
                    name: tr!("today.restShort", count = rest.len()),
                    size: theme::memory(rest_memory as f64),
                    icon: None,
                    frozen: false,
                    drop,
                },
            })
            .collect()
    }

    fn bubble(
        &self,
        index: usize,
        bubble: Bubble,
        surface: f32,
        chosen: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let title = SharedString::from(tr!("today.bubble", name = bubble.name, size = bubble.size));
        let tip = title.clone();
        let key = bubble.key.clone();
        let id = SharedString::from(format!("today-bubble:{}", bubble.key));
        let face = Face {
            letter: bubble.key != REST,
            image: bubble.icon.and_then(|id| self.process_image(id)),
            name: bubble.name,
            size: bubble.size,
            frozen: bubble.frozen,
            chosen,
            drop: Drop {
                y: surface + bubble.drop.y,
                ..bubble.drop
            },
        };
        face.draw(p, window, cx)
            .id(id)
            .cursor_pointer()
            .hover(|bubble| bubble.opacity(0.93))
            .role(Role::Button)
            .aria_label(title)
            .tooltip(move |window, cx| widgets::tooltip(tip.clone(), window, cx))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.today.selected = Some(key.clone());
                this.refresh_region(regions::RegionKind::Page, cx);
                cx.notify();
            }))
            .when(self.options.test, |bubble| {
                bubble.child(anchor_probe(
                    format!("today-bubble:{index}"),
                    self.nav.anchors.clone(),
                ))
            })
            .into_any_element()
    }

    /// The key of the program the page tells about: the one chosen, else
    /// the heaviest that may be closed.
    fn selected_program<'v>(&'v self, vessel: &'v Vessel) -> Option<&'v str> {
        self.today.selected.as_deref().or_else(|| {
            let first = vessel.closable().or_else(|| vessel.programs.first());
            first.map(|program| program.key.as_str())
        })
    }

    /// What slows the computer down most: in a line, why, the program to
    /// blame, and whether nothing does.
    pub(in crate::frontend) fn slowness<'v>(
        &self,
        snapshot: &argus_core::Snapshot,
        vessel: &'v Vessel,
    ) -> (String, String, Option<&'v Program>, bool) {
        let pulse = &self.today.pulse;
        let free = theme::memory(vessel.total.saturating_sub(vessel.used) as f64);
        let cpu = theme::cpu(pulse.cpu);
        let name = |program: &Program| logic::short_name(&program.name).to_owned();
        let cause = logic::diagnose(snapshot, vessel, pulse);
        let calm = matches!(cause, Cause::Calm | Cause::Uptime(_));
        let (head, why, culprit) = match cause {
            Cause::Memory(Some(program)) => (
                tr!("today.slow.memoryBy", name = name(program)),
                tr!(
                    "today.slow.memoryWhy",
                    free = free,
                    size = theme::memory(program.memory as f64)
                ),
                Some(program),
            ),
            Cause::Memory(None) => (
                label("today.slow.memory"),
                tr!("today.slow.memoryWhyAlone", free = free),
                None,
            ),
            Cause::Processor(Some((program, share))) => (
                tr!("today.slow.processorBy", name = name(program)),
                tr!(
                    "today.slow.processorWhy",
                    cpu = cpu,
                    share = theme::cpu(share)
                ),
                Some(program),
            ),
            Cause::Processor(None) => (
                label("today.slow.processor"),
                tr!("today.slow.processorWhyAlone", cpu = cpu),
                None,
            ),
            Cause::Disk(Some((program, rate))) => (
                tr!("today.slow.diskBy", name = name(program)),
                tr!("today.slow.diskWhy", rate = theme::bytes(rate, true)),
                Some(program),
            ),
            Cause::Disk(None) => (
                label("today.slow.disk"),
                tr!("today.slow.diskWhyAlone", disk = theme::cpu(pulse.disk)),
                None,
            ),
            Cause::Uptime(days) => (
                tr!("today.slow.uptime", days = days),
                label("today.slow.uptimeWhy"),
                None,
            ),
            Cause::Calm => (
                label("today.slow.calm"),
                tr!("today.slow.calmWhy", free = free, cpu = cpu),
                None,
            ),
        };
        (head, why, culprit, calm)
    }

    /// The one thing that slows the computer down most.
    fn slow_card(
        &self,
        snapshot: &argus_core::Snapshot,
        vessel: &Vessel,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let (head, why, culprit, _) = self.slowness(snapshot, vessel);
        let card = div()
            .id("today-slow")
            .flex_shrink_0()
            .rounded(px(CARD))
            .px(px(18.))
            .py(px(15.))
            .bg(theme::primary(p.dark))
            .text_color(white(1.))
            .child(
                div()
                    .text_size(theme::font(12.))
                    .text_color(white(0.86))
                    .child(label("today.slow.title")),
            )
            .child(
                div()
                    .mt(px(4.))
                    .text_size(theme::font(17.))
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(head),
            )
            .child(div().mt(px(5.)).text_color(white(0.92)).child(why));
        // Pressing it chooses the program it names.
        match culprit {
            Some(program) => {
                let key = program.key.clone();
                card.cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.today.selected = Some(key.clone());
                        this.refresh_region(regions::RegionKind::Page, cx);
                        cx.notify();
                    }))
                    .into_any_element()
            }
            None => card.into_any_element(),
        }
    }

    /// What the chosen program is, what ending it does, and the actions.
    fn program_card(
        &self,
        snapshot: &argus_core::Snapshot,
        vessel: &Vessel,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = self.nav.palette;
        let card = self
            .glass()
            .flex_shrink_0()
            .px(px(18.))
            .py(px(15.))
            .flex()
            .flex_col()
            .gap(px(10.));
        let head = |name: String, memory: String, icon: Option<AnyElement>| {
            div()
                .flex()
                .items_center()
                .gap(px(9.))
                .children(icon)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_size(theme::font(16.))
                        .font_weight(theme::LABEL_WEIGHT)
                        .child(name),
                )
                .child(div().flex_shrink_0().text_color(p.muted).child(memory))
        };
        let details = |action: FrontendAction, cx: &mut Context<Self>| {
            self.btn(
                "today-details",
                label("today.action.details"),
                None,
                Tone::Ghost,
            )
            .on_click(cx.listener(move |this, _, window, cx| {
                this.act(action.clone(), window, cx);
            }))
        };
        let key = self.selected_program(vessel);
        let Some(program) = key.and_then(|key| vessel.program(key)) else {
            let rest = vessel.programs.iter().skip(BUBBLES);
            let memory: u64 = rest.map(|program| program.memory).sum();
            return card
                .child(head(
                    label("today.rest"),
                    theme::memory(memory as f64),
                    None,
                ))
                .child(div().text_color(p.muted).child(label("today.restAbout")))
                .child(
                    div()
                        .flex()
                        .child(details(FrontendAction::Page(Page::Processes), cx)),
                )
                .into_any_element();
        };
        let members: Vec<&ProcessRow> = program
            .members
            .iter()
            .filter_map(|&index| snapshot.processes.get(index))
            .collect();
        let icon = program
            .icon
            .and_then(|id| self.process_image(id))
            .map(|image| img(image).size(px(22.)).flex_shrink_0().into_any_element());
        let about = match (program.kind, program.company.as_deref()) {
            (Kind::App, Some(company)) if !company.trim().is_empty() => {
                tr!("today.kind.appBy", company = company.trim())
            }
            (kind, _) => label(&format!("today.kind.{}", kind.as_str())),
        };
        let care = if program.frozen {
            "frozen"
        } else {
            match program.kind.care() {
                Care::Free => "free",
                Care::Save => "save",
                Care::Keep => "keep",
                Care::Unknown => "unknown",
            }
        };
        let verdict = div()
            .rounded(px(13.))
            .px(px(12.))
            .py(px(10.))
            .bg(p.accent.opacity(if p.dark { 0.16 } else { 0.09 }))
            .child(
                div()
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(label(&format!("today.care.{care}.title"))),
            )
            .child(
                div()
                    .mt(px(2.))
                    .text_color(p.muted)
                    .child(label(&format!("today.care.{care}.note"))),
            );
        let first = members.first();
        let reveal = first.map(|lead| {
            FrontendAction::RevealProcess(
                json!({"pid": lead.pid, "createTime": lead.create_time.0}),
            )
        });
        let ready = members.iter().all(|member| member.create_time.0 >= 0);
        let touchable = !matches!(program.kind.care(), Care::Keep) && program.kind != Kind::Own;
        let mut actions = div().flex().flex_wrap().gap(px(8.));
        if touchable {
            let end = self.end_program_action(program, &members, snapshot);
            actions = actions.child(
                self.btn("today-end", label("today.action.end"), None, Tone::Accent)
                    .inert(!ready || program.frozen)
                    .on_click(cx.listener(move |this, _, window, cx| {
                        for action in &end {
                            this.act(action.clone(), window, cx);
                        }
                    })),
            );
            let on = !program.frozen;
            let targets: Vec<&ProcessRow> = members
                .iter()
                .copied()
                .filter(|member| member.suspended != on && !member.frozen)
                .collect();
            let action = FrontendAction::Dialog(
                "suspend".into(),
                json!({"members": targets, "name": program.name, "on": on}),
            );
            actions = actions.child(
                self.btn(
                    "today-freeze",
                    label(if on {
                        "today.action.freeze"
                    } else {
                        "today.action.thaw"
                    }),
                    None,
                    Tone::Plain,
                )
                .inert(!ready || targets.is_empty())
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.act(action.clone(), window, cx);
                })),
            );
        }
        actions = actions.children(reveal.map(|action| details(action, cx)));
        card.child(head(
            program.name.clone(),
            theme::memory(program.memory as f64),
            icon,
        ))
        .child(div().text_color(p.muted).child(about))
        .child(verdict)
        .child(actions)
        .into_any_element()
    }

    /// How a program is closed: its windows are asked to close, as their ✕
    /// does, so that it can offer to save; one without a window is ended,
    /// after a question.
    fn end_program_action(
        &self,
        program: &Program,
        members: &[&ProcessRow],
        snapshot: &argus_core::Snapshot,
    ) -> Vec<FrontendAction> {
        let windows: Vec<FrontendAction> = snapshot
            .windows
            .iter()
            .filter_map(|shown| {
                let owner = members.iter().find(|member| member.pid == shown.pid)?;
                Some(FrontendAction::Invoke(UiCommand::ControlProcessWindow {
                    pid: owner.pid,
                    create_time: owner.create_time.0,
                    window: shown.handle,
                    action: WindowAction::Close,
                    name: Some(program.name.clone()),
                }))
            })
            .collect();
        if !windows.is_empty() {
            return windows;
        }
        vec![FrontendAction::Dialog(
            "end".into(),
            json!({"members": members, "name": program.name}),
        )]
    }

    fn mode_card(&self, cx: &mut Context<Self>) -> AnyElement {
        let p = self.nav.palette;
        let mode = self.today.mode;
        let buttons = Mode::ALL.map(|option| {
            let chosen = option == mode;
            self.btn(
                SharedString::from(format!("today-mode-{}", option.as_str())),
                label(&format!("today.mode.{}", option.as_str())),
                None,
                if chosen { Tone::Accent } else { Tone::Plain },
            )
            .flex_1()
            .px(px(4.))
            .justify_center()
            .on_click(cx.listener(move |this, _, window, cx| {
                this.set_mode(option, window, cx);
            }))
        });
        self.glass()
            .flex_shrink_0()
            .px(px(18.))
            .py(px(15.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .text_size(theme::font(14.))
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(label("today.mode.title")),
            )
            .child(div().flex().gap(px(8.)).children(buttons))
            .child(
                div()
                    .text_color(p.muted)
                    .child(label(&format!("today.mode.{}Note", mode.as_str()))),
            )
            .into_any_element()
    }

    /// Changes the mode: what the last one eased goes back to normal, then
    /// the programs of the new one run in efficiency mode.
    fn set_mode(&mut self, mode: Mode, window: &mut Window, cx: &mut Context<Self>) {
        if mode == self.today.mode {
            return;
        }
        let Some(snapshot) = self.snapshot.clone() else {
            return;
        };
        self.today.mode = mode;
        let eased = std::mem::take(&mut self.today.eased);
        let vessel = Vessel::of(&snapshot);
        let eases = |index: usize| {
            vessel
                .programs
                .iter()
                .any(|program| mode.eases(program.kind) && program.members.contains(&index))
        };
        let mut back: Vec<&ProcessRow> = Vec::new();
        let mut ease: Vec<&ProcessRow> = Vec::new();
        for (index, process) in snapshot.processes.iter().enumerate() {
            let id = (process.pid, process.create_time.0);
            let ours = eased.contains(&id);
            match (eases(index), ours) {
                (true, true) => self.today.eased.push(id),
                (true, false) if !process.efficiency && id.1 >= 0 => {
                    self.today.eased.push(id);
                    ease.push(process);
                }
                (false, true) => back.push(process),
                _ => {}
            }
        }
        if mode != Mode::Normal && self.today.eased.is_empty() {
            self.notify_toast(widgets::ToastKind::Info, label("today.mode.nothing"));
        }
        let name = label(&format!("today.mode.{}", mode.as_str()));
        for (members, on) in [(back, false), (ease, true)] {
            if !members.is_empty() {
                let args = json!({"members": members, "name": name, "on": on});
                self.act(
                    FrontendAction::Dialog("efficiency".into(), args),
                    window,
                    cx,
                );
            }
        }
        self.refresh_region(regions::RegionKind::Page, cx);
        cx.notify();
    }
}
