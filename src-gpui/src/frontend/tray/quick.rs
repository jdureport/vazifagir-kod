//! The quick panel a right click on the tray icon opens: how the computer
//! is doing in a line, its memory as water with the heaviest programs in
//! it, making room, the meeting mode, and the other readings and actions.

use super::*;
use argus_core::Snapshot;
use argus_view_logic::today::{self as logic, Drop};

use crate::frontend::pages::today::Face;

/// Programs drawn as bubbles.
const BUBBLES: usize = 6;
const PAD: f32 = 16.;
const VESSEL_HEIGHT: f32 = 200.;
const VESSEL_RADIUS: f32 = 22.;
/// The least the water shows, for a bubble and its place.
const WATER_LEAST: f32 = 70.;
/// The figure's room at the top, which bubbles keep out of.
const FIGURE: f32 = 44.;

#[derive(Clone)]
struct Bubble {
    key: String,
    name: String,
    size: String,
    memory: f64,
    frozen: bool,
    image: Option<Arc<Image>>,
}

impl PartialEq for Bubble {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
            && self.name == other.name
            && self.size == other.size
            && self.memory.to_bits() == other.memory.to_bits()
            && self.frozen == other.frozen
            && match (&self.image, &other.image) {
                (Some(a), Some(b)) => Arc::ptr_eq(a, b),
                (None, None) => true,
                _ => false,
            }
    }
}

/// What the quick panel shows beside the card's readings.
#[derive(Clone, PartialEq)]
pub(in crate::frontend) struct Quick {
    head: String,
    /// The program the line names.
    culprit: Option<String>,
    temperature: Option<String>,
    used: String,
    total: String,
    /// Memory in use, 0–1.
    level: f32,
    bubbles: Vec<Bubble>,
    /// The program that makes the most room.
    closable: Option<String>,
    meeting: bool,
    /// The performance page's devices of the figures.
    gpu_device: Option<String>,
    nic: Option<String>,
}

impl Desktop {
    pub(super) fn quick_readings(
        &mut self,
        snapshot: &Snapshot,
        gpu_device: Option<String>,
        nic: Option<String>,
    ) -> Quick {
        let vessel = self.today_vessel(snapshot);
        let (head, _, culprit, calm) = self.slowness(snapshot, &vessel);
        Quick {
            head: if calm {
                label("today.quick.calm")
            } else {
                head
            },
            culprit: culprit.map(|program| program.key.clone()),
            temperature: model::cpu_temperature(&snapshot.hardware)
                .map(|celsius| format!("{celsius:.0} °C")),
            used: theme::memory(vessel.used as f64),
            total: theme::memory(vessel.total as f64),
            level: vessel.free().map_or(0., |free| 1. - free as f32),
            bubbles: vessel
                .programs
                .iter()
                .take(BUBBLES)
                .map(|program| Bubble {
                    key: program.key.clone(),
                    name: logic::short_name(&program.name).to_owned(),
                    size: if program.frozen {
                        label("today.frozen")
                    } else {
                        theme::memory(program.memory as f64)
                    },
                    memory: program.memory as f64,
                    frozen: program.frozen,
                    image: program.icon.and_then(|id| self.process_image(id)),
                })
                .collect(),
            closable: vessel.closable().map(|program| program.key.clone()),
            meeting: self.meeting(),
            gpu_device,
            nic,
        }
    }
}

impl Flyout {
    pub(super) fn panel(&self, p: Palette, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let r = self.readings.clone();
        let quick = r.quick.clone();
        let mut panel = div().flex().flex_col();
        if let Some(quick) = &quick {
            panel = panel
                .child(self.quick_head(quick, p, cx))
                .child(self.quick_vessel(quick, p, window, cx))
                .child(self.quick_buttons(quick, p, cx))
                .child(self.quick_figures(quick, p, cx));
        } else {
            panel = panel.child(
                div()
                    .p(px(PAD))
                    .text_color(p.muted)
                    .child(label("shell.loadingProcesses")),
            );
        }
        let (pause_glyph, pause_name) = if r.paused {
            ("PlayIcon", label("shell.resume"))
        } else {
            ("PauseIcon", label("shell.pause"))
        };
        panel.child(
            div()
                .flex()
                .items_center()
                .gap(px(2.))
                .px(px(10.))
                .py(px(7.))
                .border_t_1()
                .border_color(p.stroke)
                .child(
                    self.pressable(
                        "tray-open",
                        label("components.panel.open"),
                        Ask::Open,
                        p.hover,
                        cx,
                    )
                    .h(px(32.))
                    .px(px(8.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .font_weight(theme::LABEL_WEIGHT)
                    .child(widgets::logo(16.))
                    .child(label("components.panel.open")),
                )
                .child(div().flex_1())
                .child(self.icon_button("tray-pause", pause_glyph, pause_name, Ask::Pause, p, cx))
                .child(self.icon_button(
                    "tray-settings",
                    "SettingsIcon",
                    label("components.panel.settings"),
                    Ask::Settings,
                    p,
                    cx,
                ))
                .child(self.icon_button(
                    "tray-quit",
                    "SignOutIcon",
                    label("components.panel.quit"),
                    Ask::Quit,
                    p,
                    cx,
                )),
        )
    }

    /// How the computer is doing; pressing it shows why.
    fn quick_head(&self, quick: &Quick, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        self.pressable(
            "tray-head",
            quick.head.clone(),
            Ask::Today(quick.culprit.clone()),
            p.hover,
            cx,
        )
        .mx(px(PAD - 8.))
        .mt(px(9.))
        .mb(px(5.))
        .px(px(8.))
        .py(px(5.))
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(theme::font(15.))
                .font_weight(theme::LABEL_WEIGHT)
                .child(quick.head.clone()),
        )
        .children(
            quick
                .temperature
                .clone()
                .map(|text| div().flex_shrink_0().text_color(p.muted).child(text)),
        )
        .into_any_element()
    }

    fn quick_vessel(
        &self,
        quick: &Quick,
        p: Palette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Inside the glass's edge.
        let width = Kind::Panel.width() - 2. * PAD - 4.;
        let height = VESSEL_HEIGHT - 4.;
        let level = (height * quick.level).max(WATER_LEAST).min(height);
        let top = (height - level).max(FIGURE);
        let items: Vec<(&str, f64)> = quick
            .bubbles
            .iter()
            .map(|bubble| (bubble.key.as_str(), bubble.memory))
            .collect();
        let room = height - top;
        let drops = logic::pack(&items, &self.places.borrow(), width, room);
        if !drops.is_empty() {
            *self.places.borrow_mut() = items
                .iter()
                .zip(&drops)
                .map(|((key, _), drop)| ((*key).to_owned(), (drop.x / width, drop.y / room)))
                .collect();
        }
        let bubbles: Vec<AnyElement> = quick
            .bubbles
            .iter()
            .zip(drops)
            .enumerate()
            .map(|(index, (bubble, drop))| {
                let ask = Ask::Today(Some(bubble.key.clone()));
                let title =
                    SharedString::from(tr!("today.bubble", name = bubble.name, size = bubble.size));
                let tip = title.clone();
                Face {
                    name: bubble.name.clone(),
                    size: bubble.size.clone(),
                    image: bubble.image.clone(),
                    letter: true,
                    frozen: bubble.frozen,
                    chosen: false,
                    drop: Drop {
                        y: top + drop.y,
                        ..drop
                    },
                }
                .draw(p, window, cx)
                .id(("tray-bubble", index))
                .cursor_pointer()
                .hover(|bubble| bubble.opacity(0.93))
                .role(Role::Button)
                .aria_label(title)
                .tooltip(move |window, cx| widgets::tooltip(tip.clone(), window, cx))
                .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                    this.ask(ask.clone(), window, cx)
                }))
                .into_any_element()
            })
            .collect();
        div()
            .id("tray-vessel")
            .role(Role::Group)
            .aria_label(tr!(
                "today.quick.memory",
                used = quick.used,
                total = quick.total
            ))
            .mx(px(PAD))
            .h(px(VESSEL_HEIGHT))
            .relative()
            .rounded(px(VESSEL_RADIUS))
            .border_2()
            .border_color(theme::token("glass-edge", p.dark))
            .bg(theme::gradient(180., "vessel-top", "vessel-bottom", p.dark))
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .h(px(level))
                    .rounded_b(px(VESSEL_RADIUS - 2.))
                    .when(height - level < VESSEL_RADIUS, |water| {
                        water.rounded_t(px(VESSEL_RADIUS - 2.))
                    })
                    .bg(theme::gradient(180., "water-top", "water-bottom", p.dark)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(16.))
                    .top(px(9.))
                    .flex()
                    .items_baseline()
                    .gap(px(5.))
                    .whitespace_nowrap()
                    .child(
                        div()
                            .text_size(theme::font(20.))
                            .font_weight(theme::LABEL_WEIGHT)
                            .child(quick.used.clone()),
                    )
                    .child(
                        div()
                            .text_color(p.ink.opacity(0.72))
                            .child(tr!("today.of", total = quick.total)),
                    ),
            )
            .children(bubbles)
            .into_any_element()
    }

    fn quick_buttons(&self, quick: &Quick, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let button =
            |id: &'static str, text: String, ask: Ask, main: bool, cx: &mut Context<Self>| {
                self.pressable(id, text.clone(), ask, p.control_face, cx)
                    .flex_1()
                    .h(px(34.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .whitespace_nowrap()
                    .rounded(px(11.))
                    .border_1()
                    .font_weight(theme::LABEL_WEIGHT)
                    .when(main, |button| {
                        button
                            .border_color(gpui_kit::gpui::transparent_black())
                            .bg(theme::primary(p.dark))
                            .text_color(hsla(0., 0., 1., 1.))
                    })
                    .when(!main, |button| {
                        button
                            .border_color(theme::token("glass-edge", p.dark))
                            .bg(p.control_face)
                    })
                    .child(text)
            };
        div()
            .px(px(PAD))
            .pt(px(12.))
            .flex()
            .gap(px(8.))
            .child(button(
                "tray-room",
                label("today.quick.room"),
                Ask::Today(quick.closable.clone()),
                !quick.meeting,
                cx,
            ))
            .child(button(
                "tray-meeting",
                label("today.quick.meeting"),
                Ask::Meeting,
                quick.meeting,
                cx,
            ))
            .into_any_element()
    }

    /// The readings the water does not tell, each opening its device.
    fn quick_figures(&self, quick: &Quick, p: Palette, cx: &mut Context<Self>) -> AnyElement {
        let r = &self.readings;
        let percent = |value: f64| format!("{}%", value.round());
        let mut figures = vec![(
            "tray-cpu",
            label("common.resource.cpu"),
            percent(r.cpu),
            "cpu".to_owned(),
            p.cpu,
        )];
        if let (Some(gpu), Some(device)) = (r.gpu, quick.gpu_device.clone()) {
            figures.push((
                "tray-gpu",
                label("common.resource.gpu"),
                percent(gpu),
                device,
                p.gpu,
            ));
        }
        if let Some(device) = quick.nic.clone() {
            figures.push((
                "tray-network",
                label("common.resource.network"),
                format!("↓ {}", r.received),
                device,
                p.network,
            ));
        }
        let figures = figures
            .into_iter()
            .map(|(id, name, figure, device, color)| {
                self.pressable(id, name.clone(), Ask::Device(device), p.hover, cx)
                    .px(px(8.))
                    .py(px(5.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .text_size(theme::font(12.))
                            .text_color(p.muted)
                            .child(div().size(px(6.)).rounded_full().bg(color))
                            .child(name),
                    )
                    .child(
                        div()
                            .whitespace_nowrap()
                            .text_size(theme::font(14.))
                            .font_weight(theme::LABEL_WEIGHT)
                            .child(figure),
                    )
            })
            .collect::<Vec<_>>();
        div()
            .px(px(PAD - 8.))
            .py(px(8.))
            .flex()
            .justify_between()
            .children(figures)
            .into_any_element()
    }
}
