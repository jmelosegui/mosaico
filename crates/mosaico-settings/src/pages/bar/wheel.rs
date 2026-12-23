//! The Mouse tab's table of wheel actions: what a turn of the wheel over
//! a widget does, with scrolling set to act on the widgets.

use eframe::egui::{Align, Frame, Layout, Margin, RichText, Ui};
use mosaico_core::bar::WidgetWheel;
use mosaico_core::config::schema::SettingValue;
use mosaico_core::config::{WheelBinding, WidgetKind};

use super::BarPage;
use super::clicks::{WIDTHS, choose, header};
use super::columns::label as widget_label;
use crate::icons::Icon;
use crate::pages::keybindings::labels;
use crate::theme::{self, Colors};
use crate::widgets;

const DIRECTIONS: [(&str, &str); 2] = [("up", "Up"), ("down", "Down")];

const HELP: &str = "Up also means left and down also means right. Workspace and layout actions act on the bar's own monitor.";

/// Why the table is off: the wheel acts on the widgets only with the
/// scrolling set to.
const OFF: &str = "Wheel actions apply when scrolling acts on the widget under the pointer.";

impl BarPage {
    /// Whether the scrolling being edited acts on the widgets, which is
    /// what the wheel actions need.
    fn scrolls_over_widgets(&self) -> bool {
        match self.edit.get("mouse.scroll") {
            Some(SettingValue::Text(scroll)) => scroll == "widgets",
            _ => true,
        }
    }

    pub(super) fn wheel_table(&mut self, ui: &mut Ui, c: &Colors) {
        let on = self.scrolls_over_widgets();
        widgets::heading(ui, c, "Wheel actions", |_| {});
        let help = if on { HELP } else { OFF };
        ui.label(
            RichText::new(help)
                .font(theme::regular(11.0))
                .color(c.dim_text),
        );
        ui.add_space(6.0);
        let mut removed = None;
        let saved = self.saved.wheel.clone();
        ui.add_enabled_ui(on, |ui| {
            widgets::card(ui, c, |ui| {
                header(ui, c, ["Widget", "Direction", "Action"]);
                for (i, wheel) in self.edit.wheel.iter_mut().enumerate() {
                    widgets::divider(ui, c);
                    let unsaved = !saved.contains(wheel);
                    if row(ui, c, i, wheel, unsaved) {
                        removed = Some(i);
                    }
                }
            });
            if let Some(i) = removed {
                self.edit.wheel.remove(i);
            }
            ui.add_space(6.0);
            if widgets::ghost_button(ui, c, "Add wheel action").clicked() {
                self.edit.wheel.push(new_wheel(&self.edit.wheel));
            }
        });
        ui.add_space(16.0);
    }
}

/// A binding on a widget and direction nothing is bound on yet.
fn new_wheel(wheel: &[WheelBinding]) -> WheelBinding {
    let taken = |direction: &str| {
        wheel.iter().any(|w| {
            w.widget.as_deref() == Some("clock") && w.direction.as_deref() == Some(direction)
        })
    };
    let direction = DIRECTIONS.iter().map(|(d, _)| *d).find(|d| !taken(d));
    WheelBinding::new("clock", direction.unwrap_or("down"), "retile")
}

/// One wheel action's row. Returns whether it should be removed.
fn row(ui: &mut Ui, c: &Colors, index: usize, wheel: &mut WheelBinding, unsaved: bool) -> bool {
    let n = index + 1;
    let mut remove = false;
    Frame::new()
        .inner_margin(Margin::symmetric(16, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 12.0;
                let widget_options: Vec<_> = WidgetKind::ALL
                    .iter()
                    .map(|k| (k.name().to_owned(), widget_label(*k)))
                    .collect();
                let label = format!("Widget of wheel action {n}");
                let widget = &mut wheel.widget;
                choose(ui, c, &label, WIDTHS[0], &widget_options, widget, unsaved);
                let directions: Vec<_> = DIRECTIONS
                    .iter()
                    .map(|(d, l)| ((*d).to_owned(), *l))
                    .collect();
                let label = format!("Direction of wheel action {n}");
                let direction = &mut wheel.direction;
                choose(ui, c, &label, WIDTHS[1], &directions, direction, unsaved);
                let names: Vec<(String, String)> = WidgetWheel::actions()
                    .into_iter()
                    .map(|a| (a.to_string(), labels::label(a)))
                    .collect();
                let actions: Vec<_> = names.iter().map(|(a, l)| (a.clone(), l.as_str())).collect();
                let label = format!("Action of wheel action {n}");
                choose(
                    ui,
                    c,
                    &label,
                    WIDTHS[2],
                    &actions,
                    &mut wheel.action,
                    unsaved,
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let label = format!("Remove wheel action {n}");
                    remove = widgets::icon_button(ui, c, Icon::Trash, &label, c.dim_text).clicked();
                });
            });
        });
    remove
}
