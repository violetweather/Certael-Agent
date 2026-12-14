mod controls;
mod launch;
mod library;
use crate::i18n::t;
use anyhow::{anyhow, Result};
use controls::{art, brand, control, display, rule, window, Glyph, Tone};
use eframe::egui;
use std::{
    path::PathBuf,
    process::Command,
    time::{Duration, Instant},
};

const CANVAS: egui::Color32 = egui::Color32::from_rgb(0xF9, 0xF9, 0xFC);
const SURFACE: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xFF, 0xFF);
const RAISED: egui::Color32 = egui::Color32::from_rgb(0xE2, 0xE4, 0xFF);
const BORDER: egui::Color32 = egui::Color32::from_rgb(0xD4, 0xD5, 0xE2);
const PRIMARY: egui::Color32 = egui::Color32::from_rgb(0x18, 0x18, 0x2E);
const SECONDARY: egui::Color32 = egui::Color32::from_rgb(0x3E, 0x40, 0x58);
const MUTED: egui::Color32 = egui::Color32::from_rgb(0x62, 0x64, 0x7C);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(0x12, 0x70, 0x56);
const FOCUS: egui::Color32 = egui::Color32::from_rgb(0x51, 0x42, 0xCD);
const RECOVERY: egui::Color32 = egui::Color32::from_rgb(0xB0, 0x30, 0x36);
const BUTTON: egui::Color32 = egui::Color32::from_rgb(0x4B, 0x43, 0xCB);
const RAIL: egui::Color32 = egui::Color32::from_rgb(0x18, 0x18, 0x2E);
const LILAC: egui::Color32 = egui::Color32::from_rgb(0xB1, 0xB2, 0xFF);
const MINT: egui::Color32 = egui::Color32::from_rgb(0xC9, 0xF5, 0xE6);
const BUTTER: egui::Color32 = egui::Color32::from_rgb(0xFF, 0xE9, 0xA9);

pub fn run() -> Result<()> {
    let options = eframe::NativeOptions {
        viewport: window()
            .with_title("Certael Agent")
            .with_inner_size([1024.0, 660.0])
            .with_min_inner_size([560.0, 440.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Certael Agent",
        options,
        Box::new(|creation| {
            configure_style(&creation.egui_ctx);
            Ok(Box::<AgentApp>::default())
        }),
    )
    .map_err(|error| anyhow!(error.to_string()))
}

pub fn run_splash(
    registered: crate::registry::RegisteredGame,
    launch_attempt_id: String,
) -> Result<()> {
    run_splash_inner(registered, launch_attempt_id, None, [1040.0, 690.0], 1.0)
}

#[cfg(debug_assertions)]
pub fn run_splash_preview(
    registered: crate::registry::RegisteredGame,
    launch_attempt_id: String,
    screenshot_path: PathBuf,
    viewport_size: [f32; 2],
    zoom: f32,
) -> Result<()> {
    run_splash_inner(
        registered,
        launch_attempt_id,
        Some(screenshot_path),
        viewport_size,
        zoom,
    )
}

fn run_splash_inner(
    registered: crate::registry::RegisteredGame,
    launch_attempt_id: String,
    screenshot_path: Option<PathBuf>,
    viewport_size: [f32; 2],
    zoom: f32,
) -> Result<()> {
    let title = registered
        .branding
        .as_ref()
        .map(|branding| branding.claims.display_name.as_str())
        .unwrap_or(&registered.claims.game_id);
    let options = eframe::NativeOptions {
        viewport: window()
            .with_title(t("Launching {title}").replace("{title}", title))
            .with_inner_size(viewport_size)
            .with_min_inner_size([720.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Certael Agent launch",
        options,
        Box::new(move |creation| {
            configure_style(&creation.egui_ctx);
            creation.egui_ctx.set_zoom_factor(zoom);
            Ok(Box::new(SplashApp::new(
                creation,
                registered,
                launch_attempt_id,
                screenshot_path,
            )))
        }),
    )
    .map_err(|error| anyhow!(error.to_string()))
}

fn configure_style(context: &egui::Context) {
    context.set_theme(egui::Theme::Light);
    let mut fonts = egui::FontDefinitions::default();
    let body = egui::FontFamily::Proportional;
    let mut fallback = fonts.families[&body].clone();
    for (name, data) in [
        ("book", include_bytes!("ui/fonts/Manrope500.ttf").as_slice()),
        (
            "display",
            include_bytes!("ui/fonts/Manrope800.ttf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), egui::FontData::from_static(data).into());
    }
    fallback.insert(0, "display".into());
    fonts
        .families
        .insert(egui::FontFamily::Name("display".into()), fallback);
    fonts
        .families
        .get_mut(&body)
        .unwrap()
        .insert(0, "book".into());
    context.set_fonts(fonts);
    let mut style = (*context.style_of(egui::Theme::Light)).clone();
    style.spacing.item_spacing = egui::vec2(12., 6.);
    style.spacing.button_padding = egui::vec2(16., 10.);
    style.visuals.panel_fill = CANVAS;
    style.visuals.override_text_color = Some(PRIMARY);
    context.set_style_of(egui::Theme::Light, style);
}

struct SplashApp {
    registered: crate::registry::RegisteredGame,
    launch_attempt_id: String,
    icon: Option<egui::TextureHandle>,
    hero: Option<(egui::TextureHandle, f32)>,
    status: Option<crate::status::RuntimeStatus>,
    last_refresh: Instant,
    ready_since: Option<Instant>,
    action_message: Option<String>,
    #[cfg(debug_assertions)]
    screenshot_path: Option<PathBuf>,
    #[cfg(debug_assertions)]
    screenshot_requested: bool,
}

impl SplashApp {
    fn new(
        creation: &eframe::CreationContext<'_>,
        registered: crate::registry::RegisteredGame,
        launch_attempt_id: String,
        screenshot_path: Option<PathBuf>,
    ) -> Self {
        #[cfg(not(debug_assertions))]
        let _ = screenshot_path;
        let icon = registered.branding.as_ref().and_then(|branding| {
            load_texture(
                &creation.egui_ctx,
                "certael-game-icon",
                &branding.icon.path,
                false,
            )
            .ok()
            .map(|value| value.0)
        });
        let hero = registered.branding.as_ref().and_then(|branding| {
            branding.hero.as_ref().and_then(|hero| {
                load_texture(&creation.egui_ctx, "certael-game-hero", &hero.path, true).ok()
            })
        });
        Self {
            registered,
            launch_attempt_id,
            icon,
            hero,
            status: None,
            last_refresh: Instant::now() - Duration::from_secs(1),
            ready_since: None,
            action_message: None,
            #[cfg(debug_assertions)]
            screenshot_path,
            #[cfg(debug_assertions)]
            screenshot_requested: false,
        }
    }

    fn refresh(&mut self) {
        if let Ok(status) = crate::status::read(&self.registered.status_path) {
            if status.launch_attempt_id.as_deref() == Some(&self.launch_attempt_id) {
                if status.state == "protected" && self.ready_since.is_none() {
                    self.ready_since = Some(Instant::now());
                } else if status.state != "protected" {
                    self.ready_since = None;
                }
                self.status = Some(status);
            }
        }
        self.last_refresh = Instant::now();
    }

    fn state(&self) -> &str {
        self.status
            .as_ref()
            .map(|value| value.state.as_str())
            .unwrap_or("verifying_agent_version")
    }

    fn failed(&self) -> bool {
        matches!(
            self.state(),
            "launch_failed" | "update_failed" | "expired" | "lost" | "revoked" | "stopped"
        )
    }

    fn display_name(&self) -> &str {
        self.registered
            .branding
            .as_ref()
            .map(|branding| branding.claims.display_name.as_str())
            .unwrap_or(&self.registered.claims.game_id)
    }

    fn publisher_name(&self) -> Option<&str> {
        self.registered
            .branding
            .as_ref()
            .map(|branding| branding.claims.publisher_name.as_str())
    }

    fn run_agent_command(&mut self, command: &str) {
        let Some(registry_root) = self.registered.state_root.parent() else {
            self.action_message = Some(t("The game registration cannot be located.").into());
            return;
        };
        let Ok(executable) = std::env::current_exe() else {
            self.action_message = Some(t("Certael Agent cannot start this action.").into());
            return;
        };
        match Command::new(executable)
            .arg(command)
            .arg("--registration-id")
            .arg(&self.registered.claims.registration_id)
            .arg("--registry-root")
            .arg(registry_root)
            .spawn()
        {
            Ok(_) => self.action_message = Some(match command {
                "repair-game" => t("The registered game repair action is starting.").into(),
                "launch-offline-game" => t("The game is starting without protected play.").into(),
                _ => t("The requested action is starting.").into(),
            }),
            Err(_) => self.action_message = Some(
                t("Certael Agent could not start that action. Close this window and use the game launcher.")
                    .into(),
            ),
        }
    }
}

fn load_texture(
    context: &egui::Context,
    name: &str,
    path: &std::path::Path,
    hero: bool,
) -> Result<(egui::TextureHandle, f32)> {
    let (pixels, width, height) = if hero {
        crate::branding::decode_hero_rgba(path)?
    } else {
        crate::branding::decode_icon_rgba(path)?
    };
    let image =
        egui::ColorImage::from_rgba_unmultiplied([width as usize, height as usize], &pixels);
    Ok((
        context.load_texture(name, image, egui::TextureOptions::LINEAR),
        width as f32 / height as f32,
    ))
}

impl eframe::App for SplashApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let context = ui.ctx().clone();
        #[cfg(debug_assertions)]
        if let Some(path) = &self.screenshot_path {
            let screenshot = ui.input(|input| {
                input.events.iter().find_map(|event| match event {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(image) = screenshot {
                if save_screenshot(path, &image).is_ok() {
                    context.send_viewport_cmd(egui::ViewportCommand::Close);
                    return;
                }
            }
        }
        if self.last_refresh.elapsed() >= Duration::from_millis(100) {
            self.refresh();
        }
        if self
            .ready_since
            .is_some_and(|ready| ready.elapsed() >= Duration::from_millis(1200))
        {
            context.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if context.input(|input| input.key_pressed(egui::Key::Escape)) {
            context.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        context.request_repaint_after(Duration::from_millis(100));
        self.draw_launch(ui);

        #[cfg(debug_assertions)]
        if self.screenshot_path.is_some() && !self.screenshot_requested {
            self.screenshot_requested = true;
            context.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
    }
}

#[cfg(debug_assertions)]
fn save_screenshot(path: &std::path::Path, image: &egui::ColorImage) -> Result<()> {
    let file = std::fs::File::create(path)?;
    let mut encoder = png::Encoder::new(file, image.size[0] as u32, image.size[1] as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    let mut bytes = Vec::with_capacity(image.pixels.len() * 4);
    for pixel in &image.pixels {
        bytes.extend_from_slice(&pixel.to_array());
    }
    writer.write_image_data(&bytes)?;
    Ok(())
}

fn phase_for_state(state: &str) -> usize {
    match state {
        "verifying_agent_version"
        | "loading_signed_registration"
        | "checking_required_update"
        | "installing_required_update"
        | "update_required"
        | "update_ready"
        | "update_failed"
        | "hashing_registered_game_files" => 0,
        "starting_game" | "awaiting_server_admission" | "verifying_signed_launch_bundle" => 1,
        "protected" => 2,
        _ => 1,
    }
}

fn failure_phase(reason: Option<&str>) -> usize {
    match reason {
        Some("REGISTERED_GAME_FILES_MISMATCH")
        | Some("REGISTERED_GAME_FILES_UNREADABLE")
        | Some("AGENT_VERSION_UNVERIFIED")
        | Some("AGENT_UPDATE_FAILED") => 0,
        _ => 1,
    }
}

fn state_copy(state: &str, game: &str) -> (String, &'static str) {
    match state {
        "verifying_agent_version" => (t("Verifying Certael Agent").into(), t("Checking the selected stable Agent version.")),
        "loading_signed_registration" => (t("Loading signed game registration").into(), t("Confirming this game’s publisher and protected-play settings.")),
        "checking_required_update" => (t("Checking required Agent update").into(), t("Protected play will continue only with a supported Agent version.")),
        "installing_required_update" | "update_required" => (t("Updating Certael Agent").into(), t("Verifying and staging the required signed update.")),
        "update_ready" => (t("Agent update is ready").into(), t("Restart protected play to use the verified update.")),
        "hashing_registered_game_files" => (t("Checking protected game files").into(), t("Hashing the files listed in the signed game registration.")),
        "starting_game" => (t("Starting {game}").replace("{game}", game), t("The game is launching with its private Agent channel.")),
        "awaiting_server_admission" => (t("Waiting for secure server admission").into(), t("The game is running. Protection is not confirmed until the server admits this session.")),
        "verifying_signed_launch_bundle" => (t("Establishing protected session").into(), t("Verifying the signed policy, launch grant, and build manifest.")),
        "protected" => (t("Protected session ready").into(), t("The game server admitted this verified session.")),
        _ => (t("Launching protected mode").into(), t("Certael Agent is preparing the protected session.")),
    }
}

fn failure_copy(reason: Option<&str>) -> (&'static str, &'static str) {
    match reason {
        Some("REGISTERED_GAME_FILES_MISMATCH") | Some("AGENT_BUILD_MISMATCH") => (
            t("Game files do not match the registered build."),
            t("Repair the game files, then try protected play again."),
        ),
        Some("AGENT_VERSION_UNVERIFIED") => (
            t("The selected Certael Agent version could not be verified."),
            t("Repair or reinstall Certael Agent, then try again."),
        ),
        Some("AGENT_UPDATE_FAILED") => (
            t("The required Agent update could not be installed."),
            t("Check your connection or run Agent repair, then try again."),
        ),
        Some("AGENT_ADMISSION_TIMEOUT") => (
            t("The game server did not admit this session in time."),
            t("Check the game service status and try protected play again."),
        ),
        _ => (
            t("Certael Agent could not establish protected play."),
            t("Close this window and try again. The game was not marked protected."),
        ),
    }
}

struct GameView {
    registration_id: String,
    identity: Option<library::Identity>,
    state: String,
    reason: Option<String>,
}

struct AgentApp {
    page: library::Page,
    confirm: Option<String>,
    list_failed: bool,
    refreshed: Option<Instant>,
    recovery_job: Option<std::process::Child>,
    games: Vec<GameView>,
    last_refresh: Instant,
    action: Option<String>,
}

impl Default for AgentApp {
    fn default() -> Self {
        let mut value = Self {
            page: library::Page::default(),
            confirm: None,
            list_failed: false,
            refreshed: None,
            recovery_job: None,
            games: vec![],
            last_refresh: Instant::now() - Duration::from_secs(10),
            action: None,
        };
        value.refresh();
        value
    }
}

impl AgentApp {
    fn refresh(&mut self) {
        let root = crate::registry::default_root();
        let games = crate::registry::list(&root);
        self.list_failed = games.is_err();
        let mut cached: std::collections::HashMap<_, _> = self
            .games
            .drain(..)
            .filter_map(|game| {
                game.identity
                    .map(|identity| (game.registration_id, identity))
            })
            .collect();
        self.games = games
            .unwrap_or_default()
            .into_iter()
            .map(|registration_id| {
                let status = crate::status::path(&registration_id)
                    .ok()
                    .and_then(|path| crate::status::read(&path).ok())
                    .filter(|status| status.registration_id == registration_id);
                GameView {
                    identity: cached.remove(&registration_id),
                    registration_id,
                    state: status
                        .as_ref()
                        .map(|value| value.state.clone())
                        .unwrap_or_else(|| "not_running".into()),
                    reason: status.and_then(|value| value.public_reason),
                }
            })
            .collect();
        self.last_refresh = Instant::now();
    }

    fn run_action(&mut self, registration_id: &str, command: &str) {
        let executable = match std::env::current_exe() {
            Ok(value) => value,
            Err(_) => {
                self.action = Some(t("Agent installation cannot be resolved; run repair.").into());
                return;
            }
        };
        if command == "update-registered-game" {
            match spawn_elevated_update(&executable, registration_id) {
                Ok(()) => {
                    self.action = Some(
                        t("Checking trusted updates for {registration_id} with administrator approval…")
                            .replace("{registration_id}", registration_id),
                    );
                }
                Err(_) => {
                    self.action = Some(
                        t("The secure updater could not request administrator approval; run the Agent update command as administrator.")
                            .into(),
                    );
                }
            }
            return;
        }
        let mut process = Command::new(executable);
        process
            .arg(command)
            .arg("--registration-id")
            .arg(registration_id);
        match process.spawn() {
            Ok(_) => {
                self.action = Some(if command == "launch-game" {
                    t("Starting {registration_id} in protected mode…")
                        .replace("{registration_id}", registration_id)
                } else {
                    t("Checking trusted updates for {registration_id}…")
                        .replace("{registration_id}", registration_id)
                });
            }
            Err(_) => {
                self.action =
                    Some(t("Action failed to start; run Agent repair as administrator.").into());
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn spawn_elevated_update(executable: &std::path::Path, registration_id: &str) -> Result<()> {
    Command::new("pkexec")
        .arg(executable)
        .arg("update-registered-game")
        .arg("--registration-id")
        .arg(registration_id)
        .arg("--activate")
        .spawn()?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn spawn_elevated_update(executable: &std::path::Path, registration_id: &str) -> Result<()> {
    const SCRIPT: &str = r#"on run argv
set commandText to quoted form of item 1 of argv & " update-registered-game --registration-id " & quoted form of item 2 of argv & " --activate"
do shell script commandText with administrator privileges
end run"#;
    Command::new("/usr/bin/osascript")
        .arg("-e")
        .arg(SCRIPT)
        .arg(executable)
        .arg(registration_id)
        .spawn()?;
    Ok(())
}

#[cfg(windows)]
fn spawn_elevated_update(executable: &std::path::Path, registration_id: &str) -> Result<()> {
    use std::{iter, os::windows::ffi::OsStrExt, ptr};
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};

    let operation: Vec<u16> = "runas".encode_utf16().chain(iter::once(0)).collect();
    let executable: Vec<u16> = executable
        .as_os_str()
        .encode_wide()
        .chain(iter::once(0))
        .collect();
    let parameters: Vec<u16> =
        format!("update-registered-game --registration-id \"{registration_id}\" --activate")
            .encode_utf16()
            .chain(iter::once(0))
            .collect();
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            operation.as_ptr(),
            executable.as_ptr(),
            parameters.as_ptr(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize <= 32 {
        return Err(anyhow!("administrator approval was denied or unavailable"));
    }
    Ok(())
}

#[cfg(test)]
mod splash_tests {
    use super::*;

    fn relative_luminance(color: egui::Color32) -> f32 {
        fn channel(value: u8) -> f32 {
            let value = value as f32 / 255.0;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
    }

    fn contrast(foreground: egui::Color32, background: egui::Color32) -> f32 {
        let foreground = relative_luminance(foreground);
        let background = relative_luminance(background);
        (foreground.max(background) + 0.05) / (foreground.min(background) + 0.05)
    }

    #[test]
    fn splash_text_tokens_meet_wcag_aa_on_the_canvas() {
        for color in [PRIMARY, SECONDARY, MUTED, ACCENT, RECOVERY] {
            assert!(
                contrast(color, CANVAS) >= 4.5,
                "{color:?} lacks AA contrast"
            );
        }
        assert!(contrast(SURFACE, BUTTON) >= 4.5);
        assert!(contrast(SURFACE, RAIL) >= 4.5);
        for fill in [LILAC, RAISED, MINT, BUTTER] {
            assert!(contrast(PRIMARY, fill) >= 4.5);
            assert!(contrast(SECONDARY, fill) >= 4.5);
        }
    }

    #[test]
    fn every_runtime_milestone_has_plain_language_copy_and_a_phase() {
        let states = [
            "verifying_agent_version",
            "loading_signed_registration",
            "checking_required_update",
            "installing_required_update",
            "update_required",
            "update_ready",
            "hashing_registered_game_files",
            "starting_game",
            "awaiting_server_admission",
            "verifying_signed_launch_bundle",
            "protected",
        ];
        for state in states {
            let (title, body) = state_copy(state, "Hollowstar");
            assert!(!title.is_empty());
            assert!(!body.is_empty());
            assert!(phase_for_state(state) <= 2);
        }
    }

    #[test]
    fn known_failures_are_actionable_and_located_on_the_progress_rail() {
        let reasons = [
            "REGISTERED_GAME_FILES_MISMATCH",
            "AGENT_BUILD_MISMATCH",
            "AGENT_VERSION_UNVERIFIED",
            "AGENT_UPDATE_FAILED",
            "AGENT_ADMISSION_TIMEOUT",
        ];
        for reason in reasons {
            let (message, help) = failure_copy(Some(reason));
            assert!(!message.is_empty());
            assert!(!help.is_empty());
            assert!(failure_phase(Some(reason)) <= 1);
        }
    }
}
