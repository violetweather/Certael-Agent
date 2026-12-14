use super::*;
use certael_agent_updater::read_activation_state;
use egui::{vec2, Align, Color32, Layout, RichText, Ui};

#[derive(Debug, Default, Clone, Copy, Hash, PartialEq, Eq)]
pub(super) enum Page {
    #[default]
    Games,
    Recovery,
    Privacy,
}

// Artwork is for display only. Launch commands always use the registration ID.
// Reuse icons across status polls, reload when the player returns to Games.
#[derive(Default)]
pub(super) struct Identity {
    name: Option<String>,
    icon: Option<egui::TextureHandle>,
}

impl Identity {
    fn load(ctx: &egui::Context, id: &str) -> Self {
        let root = crate::registry::default_root();
        let Some(branding) = crate::registry::load(&root, id)
            .ok()
            .and_then(|g| g.branding)
        else {
            return Self::default();
        };
        let icon = crate::branding::thumbnail(&branding).ok().map(|pixels| {
            let image = egui::ColorImage::from_rgba_unmultiplied([96, 96], &pixels);
            ctx.load_texture(format!("game-{id}"), image, egui::TextureOptions::LINEAR)
        });
        Self {
            name: Some(branding.claims.display_name),
            icon,
        }
    }
}

fn install_root() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| {
            let versions = exe.parent()?.parent()?;
            if versions.file_name()? != "versions" {
                return None;
            }
            Some(versions.parent()?.to_owned())
        })
        .unwrap_or_else(crate::default_install_root)
}

fn copy(ui: &mut Ui, text: impl Into<String>, size: f32, color: Color32) {
    ui.add(egui::Label::new(RichText::new(text).size(size).color(color)).wrap());
}

fn title(ui: &mut Ui, text: &str) {
    ui.heading(display(text, 34., PRIMARY));
}

fn banner(
    ui: &mut Ui,
    name: &'static str,
    bytes: &'static [u8],
    color: Color32,
    label: &str,
    heading: &str,
) {
    let wide = ui.available_width() >= 575.;
    let w = ui.available_width();
    egui::Frame::new()
        .inner_margin(if wide { 24 } else { 16 })
        .corner_radius(20)
        .fill(color)
        .show(ui, |ui| {
            if wide {
                let texture = art(ui, name, bytes);
                let size = vec2(208., 208. / texture.aspect_ratio());
                let center = ui.max_rect().right_top() + vec2(-104., 56.);
                let rect = egui::Rect::from_center_size(center, size);
                ui.painter().image(
                    texture.id(),
                    rect,
                    egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                    Color32::WHITE,
                );
                ui.set_max_width(w - 270.);
                ui.set_min_height(112.);
                ui.add_space(if label.is_empty() { 27. } else { 13. });
            }
            if !label.is_empty() {
                copy(ui, label, 16., SECONDARY);
            }
            title(ui, heading);
            ui.set_min_width(w - if wide { 48. } else { 32. });
        });
}

fn panel() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(egui::Stroke::new(1., BORDER))
        .corner_radius(18)
        .inner_margin(20)
}

fn info(ui: &mut Ui, icon: Glyph, heading: &str, body: &str) {
    panel().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        let (rect, _) = ui.allocate_exact_size(vec2(28., 28.), egui::Sense::hover());
        icon.paint(ui.painter(), rect, BUTTON);
        ui.add_space(6.);
        ui.label(display(heading, 19., PRIMARY));
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            copy(ui, body, 16., SECONDARY);
        });
    });
}

fn notice(ui: &mut Ui, text: &str) {
    egui::Frame::new()
        .fill(SURFACE)
        .inner_margin(14.)
        .corner_radius(9)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            copy(ui, text, 15., PRIMARY);
        });
}

impl AgentApp {
    fn library(&mut self, ui: &mut Ui) {
        if !self.games.is_empty() {
            banner(
                ui,
                "controller",
                include_bytes!("art/gamepad.png"),
                RAISED,
                "",
                t("Registered games"),
            );
            ui.add_space(14.);
        } else {
            ui.horizontal_wrapped(|ui| {
                title(ui, t("Games"));
                let mut refresh = |ui: &mut Ui| {
                    if control(ui, t("Refresh games"), Glyph::Refresh, Tone::Secondary).clicked() {
                        self.refresh();
                        self.refreshed = Some(Instant::now());
                    }
                };
                if ui.available_width() > 275. {
                    ui.with_layout(Layout::right_to_left(Align::Center), refresh);
                } else {
                    refresh(ui);
                }
            });
            ui.add_space(18.);
        }
        if self.games.is_empty() {
            let w = ui.available_width();
            let pad = if w < 480. { 16 } else { 32 };
            egui::Frame::new().fill(RAISED).inner_margin(pad).corner_radius(24).show(ui,|ui|{
                ui.set_min_width(ui.available_width());
                let width=ui.available_width().min(720.);
                let texture=art(ui,"controller",include_bytes!("art/gamepad.png"));
                ui.vertical_centered(|ui|{
                    ui.add(egui::Image::new(&texture).fit_to_exact_size(vec2(width,width*4./9.)));
                });
                ui.add_space(5.);
                if self.list_failed{
                    title(ui,t("Could not load games"));
                }else{
                    title(ui,t("No games yet"));

                    copy(ui,t("Install a game that uses Certael. It will appear here once registered."),17.,SECONDARY);
                }
            });
            if self
                .refreshed
                .is_some_and(|at| at.elapsed() < Duration::from_secs(3))
                && !self.list_failed
            {
                ui.add_space(6.);
                copy(
                    ui,
                    t("No games are registered with Certael Agent."),
                    14.,
                    SECONDARY,
                );
            }
            return;
        }
        let mut requested = None;
        for game in &mut self.games {
            ui.push_id(&game.registration_id, |ui| {
                panel().show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    let last = match game.state.as_str() {
                        "not_running" | "stopped" => t("Not running").to_owned(),
                        "launch_failed" | "revoked" | "lost" | "expired" | "update_failed" => {
                            failure_copy(game.reason.as_deref()).0.to_owned()
                        }
                        _ => state_copy(&game.state, &game.registration_id).0,
                    };
                    let identity = game
                        .identity
                        .get_or_insert_with(|| Identity::load(ui.ctx(), &game.registration_id));
                    let subtitle = t("Last status: {state}").replace("{state}", &last);
                    ui.horizontal_top(|ui| {
                        if let Some(texture) = &identity.icon {
                            ui.add(
                                egui::Image::new(texture)
                                    .fit_to_exact_size(vec2(52., 52.))
                                    .corner_radius(8),
                            );
                        } else {
                            let (rect, _) =
                                ui.allocate_exact_size(vec2(52., 52.), egui::Sense::hover());
                            ui.painter().rect_filled(rect, 10, RAISED);
                            Glyph::Games.paint(ui.painter(), rect.shrink(12.), SECONDARY);
                        }
                        ui.vertical(|ui| {
                            if let Some(name) = &identity.name {
                                ui.label(display(name, 23., PRIMARY));
                                copy(ui, &game.registration_id, 13., MUTED);
                            } else {
                                ui.label(display(&game.registration_id, 23., PRIMARY));
                            }
                            copy(ui, subtitle, 15., SECONDARY);
                        });
                    });
                    if let Some(reason) = &game.reason {
                        copy(
                            ui,
                            t("Reason: {reason}").replace("{reason}", reason),
                            13.,
                            MUTED,
                        );
                    }
                    ui.add_space(6.);
                    ui.horizontal_wrapped(|ui| {
                        if control(ui, t("Launch protected"), Glyph::Launch, Tone::Primary)
                            .clicked()
                        {
                            requested = Some((game.registration_id.clone(), "launch-game"));
                        }
                        if control(
                            ui,
                            t("Check trusted update"),
                            Glyph::Refresh,
                            Tone::Secondary,
                        )
                        .clicked()
                        {
                            requested =
                                Some((game.registration_id.clone(), "update-registered-game"));
                        }
                    });
                });
                ui.add_space(10.);
            });
        }
        if control(ui, t("Refresh games"), Glyph::Refresh, Tone::Secondary).clicked() {
            for game in &mut self.games {
                game.identity = None;
            }
            self.refresh();
        }
        if let Some((id, command)) = requested {
            self.run_action(&id, command);
        }
    }

    fn privacy(&self, ui: &mut Ui) {
        banner(
            ui,
            "eye",
            include_bytes!("art/privacy.png"),
            BUTTER,
            "",
            t("Privacy boundary"),
        );
        ui.add_space(16.);
        let report = |ui: &mut Ui| {
            info(ui,Glyph::Eye,t("What the Agent can report"),t("Certael can report approved game-file hashes, process relationship, loaded image names, debugger observation, probe health, and protocol health."))
        };
        let private = |ui: &mut Ui| {
            info(ui,Glyph::Lock,t("What stays private"),t("It does not collect keystrokes, screenshots, raw memory, window titles, identities, unrelated processes, or network history."))
        };
        if ui.available_width() > 590. {
            ui.columns(2, |cols| {
                report(&mut cols[0]);
                private(&mut cols[1]);
            });
        } else {
            report(ui);
            ui.add_space(8.);
            private(ui);
        }
        ui.add_space(16.);
        ui.label(display(t("Protected session"), 18., PRIMARY));
        copy(
            ui,
            t("Client evidence is advisory. The authoritative game server decides gameplay."),
            15.,
            SECONDARY,
        );
        copy(
            ui,
            t("Offline games never require Certael Agent."),
            15.,
            SECONDARY,
        );
    }

    fn recovery(&mut self, ui: &mut Ui) {
        title(ui, t("Recovery"));
        ui.add_space(16.);
        let root = install_root();
        let state = read_activation_state(&root)
            .ok()
            .filter(|s| s.active.is_some() || s.pending.is_some() || s.previous.is_some());
        let last = state.as_ref().and_then(|s| s.previous.as_ref());
        let pending = state.as_ref().and_then(|s| s.pending.as_ref());
        if let Some(data) = &state {
            banner(
                ui,
                "drives",
                include_bytes!("art/drives.png"),
                MINT,
                t("Active version"),
                data.active.as_ref().map_or(t("None"), |v| &v.version),
            );
            ui.add_space(12.);
            panel().show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                for (idx, (label, slot)) in [
                    (t("Previous version"), last),
                    (t("Pending update"), pending),
                ]
                .into_iter()
                .enumerate()
                {
                    if idx > 0 {
                        ui.add_space(8.);
                        rule(ui);
                        ui.add_space(8.);
                    }
                    ui.horizontal_wrapped(|ui| {
                        copy(ui, label, 16., SECONDARY);
                        let value = slot.map_or(t("None"), |v| &v.version);
                        if ui.available_width() > 192. {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(display(value, 16., PRIMARY));
                            });
                        } else {
                            ui.label(display(value, 16., PRIMARY));
                        }
                    });
                }
            });
        } else {
            notice(ui, t("Agent installation cannot be resolved; run repair."));
        }
        ui.add_space(20.);
        copy(
            ui,
            t("Close your games before changing the Agent installation."),
            16.,
            SECONDARY,
        );
        ui.add_space(6.);
        ui.add_enabled_ui(self.recovery_job.is_none(), |ui| {
            if let Some(version) = self.confirm.as_deref() {
                if last.is_none_or(|slot| slot.version != version) || pending.is_some() {
                    self.confirm = None;
                    return;
                }
                copy(
                    ui,
                    t("Switch back to {version}?").replace("{version}", version),
                    19.,
                    PRIMARY,
                );
                ui.add_space(8.);
                ui.horizontal_wrapped(|ui| {
                    if control(ui, t("Cancel"), Glyph::Cancel, Tone::Secondary).clicked() {
                        self.confirm = None;
                    }
                    if control(ui, t("Roll back Agent"), Glyph::Replay, Tone::Primary).clicked() {
                        self.confirm = None;
                        self.run_recovery("rollback-update", root);
                    }
                });
            } else {
                let layout = if ui.available_width() < 540. {
                    Layout::top_down(Align::Min)
                } else {
                    Layout::left_to_right(Align::Center).with_main_wrap(true)
                };
                ui.allocate_ui_with_layout(vec2(ui.available_width(), 48.), layout, |ui| {
                    if control(
                        ui,
                        t("Repair interrupted update"),
                        Glyph::Repair,
                        Tone::Primary,
                    )
                    .clicked()
                    {
                        self.run_recovery("recover-update", root);
                    }
                    ui.add_enabled_ui(
                        last.is_some() && pending.is_none() && self.recovery_job.is_none(),
                        |ui| {
                            if control(ui, t("Roll back Agent"), Glyph::Replay, Tone::Secondary)
                                .clicked()
                            {
                                self.confirm = last.map(|slot| slot.version.clone());
                            }
                        },
                    );
                });
            }
        });
    }

    pub(super) fn run_recovery(&mut self, command: &str, root: PathBuf) {
        let Ok(executable) = std::env::current_exe() else {
            self.action = Some(t("Agent installation cannot be resolved; reinstall Agent.").into());
            return;
        };
        match Command::new(executable)
            .arg(command)
            .arg("--install-root")
            .arg(root)
            .stdout(std::process::Stdio::null())
            .spawn()
        {
            Ok(job) => {
                self.recovery_job = Some(job);
                self.action = Some(t("Working…").into());
            }
            Err(_) => {
                self.action = Some(t("Recovery failed to start; run as administrator.").into())
            }
        }
    }

    fn poll_recovery(&mut self, ctx: &egui::Context) {
        if let Some(job) = self.recovery_job.as_mut() {
            let text = match job.try_wait() {
                Ok(None) => {
                    ctx.request_repaint_after(Duration::from_millis(120));
                    return;
                }
                Ok(Some(status)) if status.success() => {
                    t("Recovery complete. Check the active version before launching.")
                }
                _ => t("Recovery failed. Check the installation and administrator permissions."),
            };
            self.action = Some(text.into());
            self.recovery_job = None;
        }
    }
}

impl eframe::App for AgentApp {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.draw(ui);
    }
}

impl AgentApp {
    fn draw(&mut self, ui: &mut Ui) {
        if self.last_refresh.elapsed() >= Duration::from_secs(1) {
            self.refresh();
        }
        self.poll_recovery(ui.ctx());
        ui.ctx().request_repaint_after(Duration::from_secs(1));
        let screen = ui.available_rect_before_wrap();
        ui.painter().rect_filled(screen, 0, CANVAS);
        let wide = screen.width() >= 760. && screen.height() >= 420.;
        let mut area = screen;
        if wide {
            let mut rail = screen;
            rail.set_width(navigation_width(
                ui,
                [t("Games"), t("Recovery"), t("Privacy"), t("Exit")],
            ));
            area.min.x = rail.right();
            ui.painter().rect_filled(rail, 0, RAIL);
            let mut menu =
                ui.new_child(egui::UiBuilder::new().max_rect(rail.shrink2(vec2(18., 28.))));
            brand(&mut menu, true);
            menu.add_space(38.);
            self.navigation(&mut menu, true);
            menu.add_space((menu.available_height() - 92.).max(8.));
            self.exit(&mut menu, true);
            menu.add_space(5.);
            menu.horizontal(|ui| {
                ui.add_space(14.);
                version(ui, LILAC);
            });
        }
        let mut workspace = ui.new_child(egui::UiBuilder::new().max_rect(area));
        let pad = if wide { 36 } else { 14 };
        egui::ScrollArea::vertical()
            .id_salt(if wide { Some(self.page) } else { None })
            .auto_shrink([false, false])
            .show(&mut workspace, |ui| {
                egui::Frame::new().inner_margin(pad).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    if !wide {
                        ui.horizontal_wrapped(|ui| {
                            brand(ui, false);
                            self.exit(ui, false);
                        });
                        ui.horizontal_wrapped(|ui| {
                            self.navigation(ui, false);
                        });
                        ui.add_space(10.);
                    }
                    ui.push_id(self.page, |ui| {
                        if let Some(action) = &self.action {
                            notice(ui, action);
                            ui.add_space(8.);
                        }
                        match self.page {
                            Page::Games => self.library(ui),
                            Page::Privacy => self.privacy(ui),
                            Page::Recovery => self.recovery(ui),
                        }
                    });
                    ui.add_space(16.);
                    ui.horizontal(|ui| {
                        let (r, _) = ui.allocate_exact_size(vec2(18., 18.), egui::Sense::hover());
                        Glyph::Info.paint(ui.painter(), r, MUTED);
                        copy(
                            ui,
                            t("Protection is confirmed by the game server."),
                            14.,
                            MUTED,
                        );
                    });
                    if !wide {
                        version(ui, MUTED);
                    }
                });
            });
        ui.advance_cursor_after_rect(workspace.min_rect());
    }

    fn exit(&self, ui: &mut Ui, wide: bool) {
        if control(
            ui,
            t("Exit"),
            Glyph::Exit,
            if wide { Tone::Exit } else { Tone::Quiet },
        )
        .clicked()
        {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    fn navigation(&mut self, ui: &mut Ui, wide: bool) {
        for (page, label, icon) in [
            (Page::Games, t("Games"), Glyph::Games),
            (Page::Recovery, t("Recovery"), Glyph::Replay),
            (Page::Privacy, t("Privacy"), Glyph::Eye),
        ] {
            let active = page == self.page;
            if control(
                ui,
                label,
                icon,
                if wide {
                    Tone::Nav(active)
                } else {
                    Tone::Tab(active)
                },
            )
            .clicked()
                && !active
            {
                self.page = page;
                if page == Page::Games {
                    for game in &mut self.games {
                        game.identity = None;
                    }
                }
                self.confirm = None;
                if self.recovery_job.is_none() {
                    self.action = None;
                }
            }
        }
    }
}

// Leave room for the rail margins, button padding, icon and atom gaps.
// Measure the translated labels so long words stay on one line.
fn navigation_width(ui: &Ui, labels: [&str; 4]) -> f32 {
    labels
        .into_iter()
        .map(|label| {
            ui.painter()
                .layout_no_wrap(
                    label.into(),
                    egui::FontId::new(15., egui::FontFamily::Name("display".into())),
                    PRIMARY,
                )
                .size()
                .x
                .ceil()
                + 124.
        })
        .fold(228., f32::max)
        .min(310.)
}

fn version(ui: &mut Ui, color: Color32) {
    copy(
        ui,
        t("Version {version}").replace("{version}", env!("CARGO_PKG_VERSION")),
        13.,
        color,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_reflows_with_long_ids_and_multiple_games() {
        let ctx = egui::Context::default();
        configure_style(&ctx);
        let mut app = AgentApp {
            page: Page::Games,
            games: vec![],
            list_failed: false,
            refreshed: None,
            confirm: None,
            recovery_job: None,
            action: None,
            last_refresh: Instant::now(),
        };
        for width in [280., 560., 760., 860., 1024.] {
            for page in [Page::Privacy, Page::Games, Page::Recovery] {
                app.page = page;
                for count in [0, 6] {
                    app.games = (0..count)
                        .map(|i| GameView {
                            registration_id: format!("sample-{}-{i}", "long".repeat(28)),
                            identity: Some(Identity::default()),
                            state: "not_running".into(),
                            reason: None,
                        })
                        .collect();
                    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(width, 440.));
                    let input = egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    };
                    let out = ctx.run_ui(input, |ui| {
                        app.draw(ui);
                        assert!(
                            ui.min_rect().width() <= width + 1.,
                            "{page:?} content {:?} exceeded width {width}",
                            ui.min_rect()
                        );
                    });
                    assert!(!out.shapes.is_empty());
                }
            }
        }
    }

    #[test]
    fn long_navigation_labels_fit_one_row() {
        let ctx = egui::Context::default();
        configure_style(&ctx);
        let _ = ctx.run_ui(Default::default(), |ui| {
            let labels = [
                "Confidentialité",
                "Wiederherstellung",
                "Восстановление",
                "Конфиденциальность",
            ];
            let width = navigation_width(ui, labels);
            ui.set_max_width(width - 36.);
            for label in labels {
                let r = control(ui, label, Glyph::Eye, Tone::Nav(true));
                assert!(r.rect.height() <= 49., "{label} wrapped at {width}");
            }
        });
    }

    #[test]
    fn tabs_and_actions_have_keyboard_sized_targets() {
        let ctx = egui::Context::default();
        configure_style(&ctx);
        let _ = ctx.run_ui(Default::default(), |ui| {
            for tone in [
                Tone::Primary,
                Tone::Secondary,
                Tone::Tab(true),
                Tone::Quiet,
                Tone::Nav(true),
                Tone::Exit,
            ] {
                let r = control(ui, "Test", Glyph::Games, tone);
                assert!(r.rect.height() >= 46.);
                assert!(r.sense.is_focusable());
            }
        });
    }
}
