use super::*;
use egui::{pos2, vec2, Color32, Rect, RichText, Stroke, Ui};
impl SplashApp {
    pub(super) fn draw_launch(&mut self, ui: &mut Ui) {
        let screen = ui.available_rect_before_wrap();
        let mut area = screen;
        ui.painter().rect_filled(area, 0, CANVAS);
        let split = screen.width() >= 760. && screen.height() >= 480.;
        if split {
            let mut cover = screen;
            cover.set_width((screen.width() * 0.46).min(screen.width() - 452.));
            area.min.x = cover.right();
            self.cover(ui, cover);
        }
        let mut workspace = ui.new_child(egui::UiBuilder::new().max_rect(area));
        let compact = screen.height() < 520. || area.width() < 420.;
        let pad = if !split {
            16
        } else if area.width() < 520. {
            26
        } else {
            42
        };
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(&mut workspace, |ui| {
                egui::Frame::new().inner_margin(pad).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if !split {
                        self.identity(ui, false);
                        ui.add_space(4.);
                        rule(ui);
                    } else {
                        brand(ui, false);
                    }
                    ui.add_space(if compact {
                        8.
                    } else if self.failed() {
                        18.
                    } else {
                        42.
                    });
                    if self.failed() {
                        self.render_failure(ui, compact);
                    } else {
                        let (heading, detail) = state_copy(self.state(), self.display_name());
                        ui.heading(display(heading, if compact { 23. } else { 35. }, PRIMARY));
                        ui.add_space(6.);
                        ui.label(RichText::new(detail).size(17.).color(SECONDARY));
                    }
                    ui.add_space(if compact { 12. } else { 28. });
                    self.progress(ui, compact);
                    let space = area.bottom()
                        - pad as f32
                        - ui.cursor().top()
                        - if split { 41. } else { 92. };
                    ui.add_space(space.max(14.));
                    rule(ui);
                    ui.add_space(7.);
                    if !split {
                        brand(ui, false);
                    }
                    ui.label(
                        RichText::new(t("Protection is confirmed by the game server."))
                            .size(14.)
                            .color(MUTED),
                    );
                });
            });
    }

    fn identity(&self, ui: &mut Ui, dark: bool) {
        ui.horizontal(|ui| {
            if let Some(icon) = &self.icon {
                ui.add(
                    egui::Image::new(icon)
                        .fit_to_exact_size(vec2(54., 54.))
                        .corner_radius(12),
                );
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.;
                ui.label(display(
                    self.display_name(),
                    if dark { 25. } else { 20. },
                    if dark { SURFACE } else { PRIMARY },
                ));
                if let Some(name) = self.publisher_name().filter(|s| !s.is_empty()) {
                    ui.label(RichText::new(name).size(15.).color(if dark {
                        RAISED
                    } else {
                        SECONDARY
                    }));
                }
            });
        });
    }

    fn cover(&self, ui: &mut Ui, rect: Rect) {
        let p = ui.painter_at(rect);
        p.rect_filled(rect, 0, RAIL);
        let mut image = rect;
        image.max.y -= 114.;
        if let Some((hero, ratio)) = &self.hero {
            let aspect = image.aspect_ratio();
            let w = (aspect / ratio).min(1.);
            let h = (ratio / aspect).min(1.);
            // Crop only the decorative cover. The signed icon and name remain separate.
            let uv = Rect::from_min_size(pos2((1. - w) * 0.82, (1. - h) * 0.5), vec2(w, h));
            p.image(hero.id(), image, uv, Color32::WHITE);
        } else {
            let pad = art(ui, "controller", include_bytes!("art/gamepad.png"));
            p.rect_filled(image, 0, RAISED);
            p.image(
                pad.id(),
                Rect::from_center_size(
                    image.center(),
                    vec2(image.width(), image.width() * 4. / 9.),
                ),
                Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
                Color32::WHITE,
            );
        }
        let mut caption = rect.shrink2(vec2(24., 10.));
        caption.min.y = image.bottom() + 10.;
        let mut group = ui.new_child(egui::UiBuilder::new().max_rect(caption));
        group.set_clip_rect(caption);
        egui::ScrollArea::vertical()
            .id_salt("game-name")
            .show(&mut group, |ui| {
                ui.add_space(14.);
                self.identity(ui, true);
            });
    }

    fn progress(&self, ui: &mut Ui, compact: bool) {
        let reason = self
            .status
            .as_ref()
            .and_then(|s| s.public_reason.as_deref());
        let phase = if self.failed() {
            failure_phase(reason)
        } else {
            phase_for_state(self.state())
        };
        let ready = self.state() == "protected";
        let mut previous = None;
        for (i, label) in [
            t("Checks"),
            t("Launching protected mode"),
            t("Protected session"),
        ]
        .into_iter()
        .enumerate()
        {
            let done = ready || i < phase;
            let current = i == phase && !ready;
            let failed = current && self.failed();
            let ink = if failed {
                RECOVERY
            } else if current {
                BUTTON
            } else if done {
                ACCENT
            } else {
                MUTED
            };
            if i > 0 {
                ui.add_space(if compact { 3. } else { 15. });
            }
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(32., 32.), egui::Sense::hover());
                let at = r.center();
                let p = ui.painter();
                if let Some(last) = previous {
                    p.line_segment(
                        [last, at - vec2(0., 15.)],
                        Stroke::new(2., if i <= phase || ready { ACCENT } else { BORDER }),
                    );
                }
                previous = Some(at + vec2(0., 15.));
                if done || failed {
                    p.circle_filled(at, 14., ink);
                    (if done { Glyph::Check } else { Glyph::Cancel }).paint(
                        p,
                        r.shrink(6.),
                        SURFACE,
                    );
                } else if current {
                    p.circle_filled(at, 16., RAISED);
                    p.circle_stroke(at, 12., Stroke::new(2., ink));
                    p.circle_filled(at, 5., ink);
                } else {
                    p.circle_stroke(at, 10., Stroke::new(1.5, ink));
                }
                if current {
                    ui.label(display(label, 16., ink));
                } else {
                    ui.label(RichText::new(label).size(16.).color(if done {
                        PRIMARY
                    } else {
                        MUTED
                    }));
                }
            });
        }
    }

    fn render_failure(&mut self, ui: &mut egui::Ui, compact: bool) {
        let reason = self
            .status
            .as_ref()
            .and_then(|value| value.public_reason.as_deref());
        let (message, help) = failure_copy(reason);
        ui.heading(display(
            t("Could not start protected play"),
            if compact { 22. } else { 31. },
            RECOVERY,
        ));
        ui.add_space(if compact { 2. } else { 8. });
        ui.label(
            egui::RichText::new(message)
                .size(if compact { 16. } else { 18. })
                .color(PRIMARY),
        );
        ui.label(egui::RichText::new(help).size(15.0).color(SECONDARY));
        ui.add_space(15.0);
        ui.horizontal_wrapped(|ui| {
            if !self
                .registered
                .claims
                .repair_executable_relative_path
                .is_empty()
                && control(ui, t("Repair game files"), Glyph::Repair, Tone::Primary).clicked()
            {
                self.run_agent_command("repair-game");
            }
            if self.registered.claims.offline_play_allowed
                && control(ui, t("Play offline"), Glyph::Launch, Tone::Secondary)
                    .on_hover_text(t(
                        "Starts without protected play. Online protected modes remain unavailable.",
                    ))
                    .clicked()
            {
                self.run_agent_command("launch-offline-game");
            }
            if control(ui, t("Close"), Glyph::Cancel, Tone::Quiet).clicked() {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            }
        });

        if self.registered.claims.offline_play_allowed {
            ui.label(
                egui::RichText::new(t(
                    "Offline play is available only because this game allows it.",
                ))
                .size(13.0)
                .color(MUTED),
            );
        }
        if let Some(message) = &self.action_message {
            ui.add_space(8.0);
            ui.label(egui::RichText::new(message).color(ACCENT));
        }
    }
}
