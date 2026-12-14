use super::*;
use egui::{vec2, Color32, RichText, Stroke, Ui};

pub(super) const SEAL: &[u8] = include_bytes!("seal.png");

pub(super) fn window() -> egui::ViewportBuilder {
    let viewport = egui::ViewportBuilder::default();
    match eframe::icon_data::from_png_bytes(SEAL) {
        Ok(icon) => viewport.with_icon(icon),
        Err(_) => viewport,
    }
}

pub(super) fn display(text: impl Into<String>, size: f32, ink: Color32) -> RichText {
    RichText::new(text)
        .font(egui::FontId::new(
            size,
            egui::FontFamily::Name("display".into()),
        ))
        .color(ink)
}

pub(super) fn art(ui: &Ui, name: &'static str, bytes: &'static [u8]) -> egui::TextureHandle {
    let id = egui::Id::new(name);
    let ctx = ui.ctx();
    let cached = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id));
    cached.unwrap_or_else(|| {
        let icon = eframe::icon_data::from_png_bytes(bytes).expect("embedded Agent artwork");
        let image = egui::ColorImage::from_rgba_unmultiplied(
            [icon.width as usize, icon.height as usize],
            &icon.rgba,
        );
        let texture = ctx.load_texture(name, image, egui::TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(id, texture.clone()));
        texture
    })
}

pub(super) fn brand(ui: &mut Ui, dark: bool) {
    let seal = art(ui, "agent-seal", SEAL);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.;
        ui.add(
            egui::Image::new(&seal)
                .fit_to_exact_size(vec2(36., 36.))
                .corner_radius(9),
        );
        ui.label(display(
            "Certael Agent",
            18.,
            if dark { SURFACE } else { PRIMARY },
        ));
    });
}

pub(super) fn rule(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), egui::Sense::hover());
    ui.painter()
        .hline(rect.x_range(), rect.center().y, Stroke::new(1., BORDER));
}

#[derive(Clone, Copy)]
pub(super) enum Glyph {
    Games,
    Replay,
    Eye,
    Exit,
    Repair,
    Launch,
    Refresh,
    Check,
    Cancel,
    Lock,
    Info,
}

impl Glyph {
    pub(super) fn paint(self, p: &egui::Painter, rect: egui::Rect, ink: Color32) {
        let at = |x: f32, y: f32| rect.min + vec2(x, y) * (rect.width() / 24.);
        let s = Stroke::new(1.65, ink);
        let path = |points: &[(f32, f32)]| {
            p.line(points.iter().map(|&(x, y)| at(x, y)).collect(), s);
        };
        let dot = |x, y| {
            p.circle_filled(at(x, y), 1.3, ink);
        };
        match self {
            Self::Games => {
                path(&[
                    (7., 5.),
                    (17., 5.),
                    (19., 6.),
                    (20., 8.),
                    (22., 17.),
                    (21., 19.),
                    (19., 19.),
                    (15., 15.),
                    (9., 15.),
                    (5., 19.),
                    (3., 19.),
                    (2., 17.),
                    (4., 8.),
                    (5., 6.),
                    (7., 5.),
                ]);
                path(&[(6., 10.), (10., 10.)]);
                path(&[(8., 8.), (8., 12.)]);
                dot(15., 11.);
                dot(17.5, 9.);
            }
            Self::Replay | Self::Refresh => {
                let pts: Vec<_> = (0..=32)
                    .map(|i| {
                        let a = 3.6 + i as f32 * 0.164;
                        (12. + 8.5 * a.cos(), 12. + 8.5 * a.sin())
                    })
                    .collect();
                path(&pts);
                path(&[(3., 3.), (3., 9.), (9., 9.)]);
                if matches!(self, Self::Replay) {
                    path(&[(12., 7.), (12., 12.), (15.5, 14.)]);
                }
            }
            Self::Eye => {
                path(&[
                    (2., 12.),
                    (5., 8.),
                    (9., 6.),
                    (15., 6.),
                    (19., 8.),
                    (22., 12.),
                    (19., 16.),
                    (15., 18.),
                    (9., 18.),
                    (5., 16.),
                    (2., 12.),
                ]);
                p.circle_stroke(at(12., 12.), rect.width() * 0.13, s);
            }
            Self::Exit => {
                path(&[(12., 3.), (4., 3.), (4., 21.), (12., 21.)]);
                path(&[(9., 12.), (22., 12.)]);
                path(&[(17., 7.), (22., 12.), (17., 17.)]);
            }
            Self::Launch => path(&[(6., 3.), (20., 12.), (6., 21.), (6., 3.)]),
            Self::Repair => path(&[
                (14., 3.),
                (11., 5.),
                (10., 8.),
                (10., 11.),
                (3., 18.),
                (3., 20.),
                (5., 22.),
                (7., 22.),
                (14., 15.),
                (17., 15.),
                (20., 13.),
                (21., 9.),
                (17., 11.),
                (14., 8.),
                (15., 3.),
                (14., 3.),
            ]),
            Self::Check => path(&[(4., 12.), (10., 18.), (20., 6.)]),
            Self::Cancel => {
                path(&[(5., 5.), (19., 19.)]);
                path(&[(19., 5.), (5., 19.)]);
            }
            Self::Lock => {
                path(&[
                    (7., 10.),
                    (7., 7.),
                    (8., 4.),
                    (10., 3.),
                    (14., 3.),
                    (16., 4.),
                    (17., 7.),
                    (17., 10.),
                ]);
                p.rect_stroke(
                    egui::Rect::from_min_max(at(4., 10.), at(20., 21.)),
                    3,
                    s,
                    egui::StrokeKind::Inside,
                );
                dot(12., 15.);
            }
            Self::Info => {
                p.circle_stroke(at(12., 12.), rect.width() * 0.39, s);
                dot(12., 8.);
                path(&[(12., 11.), (12., 17.)]);
            }
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Tone {
    Primary,
    Secondary,
    Quiet,
    Tab(bool),
    Nav(bool),
    Exit,
}

pub(super) fn control(ui: &mut Ui, text: &str, icon: Glyph, tone: Tone) -> egui::Response {
    let id = ui.next_auto_id().with("glyph");
    let rail = matches!(tone, Tone::Nav(_) | Tone::Exit);
    let (ink, fill, line) = match tone {
        Tone::Primary => (SURFACE, BUTTON, BUTTON),
        Tone::Secondary => (PRIMARY, SURFACE, BORDER),
        Tone::Tab(true) | Tone::Nav(true) => (PRIMARY, LILAC, LILAC),
        Tone::Nav(false) | Tone::Exit => (SURFACE, RAIL, RAIL),
        _ => (SECONDARY, CANVAS, CANVAS),
    };
    let mut button = egui::Button::new((
        egui::Atom::custom(id, vec2(20., 20.)),
        display(text, 15., ink),
    ))
    .wrap()
    .min_size(vec2(if rail { ui.available_width() } else { 46. }, 48.))
    .gap(10.)
    .corner_radius(11);
    if rail {
        button = button.right_text(egui::Atom::grow());
    }
    if let Tone::Tab(active) | Tone::Nav(active) = tone {
        button = button.selected(active);
    }
    let result = button.fill(fill).stroke(Stroke::new(1., line)).atom_ui(ui);
    let r = &result.response;
    if let Some(rect) = result.rect(id) {
        icon.paint(ui.painter(), rect, ink);
    }
    let alpha =
        ui.ctx()
            .animate_bool_with_time(r.id.with("hover"), r.hovered() && r.enabled(), 0.12);
    if alpha > 0. {
        let a = (alpha
            * if r.is_pointer_button_down_on() {
                42.
            } else {
                22.
            }) as u8;
        ui.painter().rect_filled(
            r.rect,
            11,
            if fill == RAIL {
                Color32::from_white_alpha(a)
            } else {
                Color32::from_black_alpha(a)
            },
        );
    }
    if r.has_focus() {
        ui.painter().rect_stroke(
            r.rect.expand(2.),
            13,
            Stroke::new(2., if rail { SURFACE } else { FOCUS }),
            egui::StrokeKind::Outside,
        );
    }
    result
        .response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}
