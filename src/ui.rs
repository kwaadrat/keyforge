use crate::gen::{generate, GeneratedKey, KeyKind};
use crate::synth::ChiptunePlayer;
use arboard::Clipboard;
use eframe::egui;
use std::time::{Duration, Instant};

const BG_DARK: egui::Color32 = egui::Color32::from_rgb(11, 14, 23);
const PANEL_BG: egui::Color32 = egui::Color32::from_rgb(18, 24, 38);
const BORDER_NEON: egui::Color32 = egui::Color32::from_rgb(56, 189, 248);
const ACCENT_GREEN: egui::Color32 = egui::Color32::from_rgb(0, 255, 156);
const ACCENT_PINK: egui::Color32 = egui::Color32::from_rgb(255, 46, 126);
const TEXT_MAIN: egui::Color32 = egui::Color32::from_rgb(226, 232, 240);
const TEXT_DIM: egui::Color32 = egui::Color32::from_rgb(148, 163, 184);

struct Star {
    x: f32,
    y: f32,
    speed: f32,
}

pub struct KeyforgeApp {
    selected: KeyKind,
    current: GeneratedKey,
    status: Option<(String, Instant)>,
    player: ChiptunePlayer,
    clipboard: Option<Clipboard>,
    stars: Vec<Star>,
    start_time: Instant,
}

impl KeyforgeApp {
    pub fn new(start_muted: bool) -> Self {
        let current = generate(KeyKind::SshEd25519).expect("CSPRNG failure");
        let stars = (0..42)
            .map(|i| Star {
                x: ((i * 73) % 520) as f32,
                y: ((i * 29) % 72) as f32,
                speed: 25.0 + ((i * 17) % 60) as f32,
            })
            .collect();
        Self {
            selected: KeyKind::SshEd25519,
            current,
            status: None,
            player: ChiptunePlayer::start(start_muted),
            clipboard: Clipboard::new().ok(),
            stars,
            start_time: Instant::now(),
        }
    }

    fn regenerate(&mut self) {
        match generate(self.selected) {
            Ok(key) => {
                self.current = key;
                self.status = Some(("FORGED NEW KEY!".into(), Instant::now()));
            }
            Err(err) => {
                self.status = Some((format!("ERROR: {err}"), Instant::now()));
            }
        }
    }

    fn copy_output(&mut self) {
        let text = self.current.format_for_clipboard();
        if let Some(cb) = self.clipboard.as_mut() {
            match cb.set_text(text) {
                Ok(()) => {
                    self.status = Some(("COPIED TO CLIPBOARD!".into(), Instant::now()));
                }
                Err(err) => {
                    self.status = Some((format!("CLIPBOARD ERR: {err}"), Instant::now()));
                }
            }
        } else {
            self.status = Some(("CLIPBOARD UNAVAILABLE".into(), Instant::now()));
        }
    }
}

impl eframe::App for KeyforgeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(Duration::from_millis(33));
        let dt = ctx.input(|i| i.stable_dt.min(0.1));
        let t = self.start_time.elapsed().as_secs_f32();

        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG_DARK;
        visuals.extreme_bg_color = PANEL_BG;
        ctx.set_visuals(visuals);

        egui::CentralPanel::default().show(ctx, |ui| {
            // Retro Starfield + Neon Banner Header
            let (banner_rect, _) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), 64.0),
                egui::Sense::hover(),
            );
            let painter = ui.painter_at(banner_rect);
            painter.rect_filled(banner_rect, 4.0, PANEL_BG);
            painter.rect_stroke(
                banner_rect,
                4.0,
                egui::Stroke::new(1.5_f32, BORDER_NEON),
                egui::StrokeKind::Inside,
            );

            for star in &mut self.stars {
                star.x -= star.speed * dt;
                if star.x < 0.0 {
                    star.x = banner_rect.width();
                }
                let pos = banner_rect.min + egui::vec2(star.x % banner_rect.width(), star.y % 60.0);
                let alpha = ((star.speed / 85.0) * 255.0) as u8;
                painter.circle_filled(
                    pos,
                    1.3,
                    egui::Color32::from_rgba_unmultiplied(180, 225, 255, alpha),
                );
            }

            let pulse = ((t * 3.0).sin() * 0.5 + 0.5) * 40.0;
            let title_color = egui::Color32::from_rgb(
                0,
                (215.0 + pulse) as u8,
                (140.0 + pulse * 0.5) as u8,
            );
            painter.text(
                banner_rect.center() - egui::vec2(0.0, 9.0),
                egui::Align2::CENTER_CENTER,
                "⚡ K E Y F O R G E   v0.1.0 ⚡",
                egui::FontId::monospace(18.0),
                title_color,
            );
            painter.text(
                banner_rect.center() + egui::vec2(0.0, 14.0),
                egui::Align2::CENTER_CENTER,
                "OFFLINE CSPRNG // ZERO TELEMETRY // 16-BIT EDITION",
                egui::FontId::monospace(10.0),
                ACCENT_PINK,
            );

            ui.add_space(8.0);

            // Key Kind Selector + Entropy
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("TARGET:")
                        .monospace()
                        .strong()
                        .color(BORDER_NEON),
                );
                let prev = self.selected;
                egui::ComboBox::from_id_salt("key_kind")
                    .width(260.0)
                    .selected_text(egui::RichText::new(self.selected.label()).monospace())
                    .show_ui(ui, |ui| {
                        for &kind in KeyKind::ALL {
                            ui.selectable_value(
                                &mut self.selected,
                                kind,
                                egui::RichText::new(kind.label()).monospace(),
                            );
                        }
                    });
                if self.selected != prev {
                    self.regenerate();
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("ENTROPY: {}b", self.current.entropy_bits))
                            .monospace()
                            .size(11.0)
                            .color(ACCENT_GREEN),
                    );
                });
            });

            ui.add_space(6.0);

            // Output Frame
            egui::Frame::new()
                .fill(PANEL_BG)
                .stroke(egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(51, 65, 85)))
                .corner_radius(4.0)
                .inner_margin(8.0)
                .show(ui, |ui| {
                    ui.set_min_height(190.0);
                    egui::ScrollArea::vertical()
                        .max_height(190.0)
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(self.current.primary_label)
                                    .monospace()
                                    .size(11.0)
                                    .color(BORDER_NEON),
                            );
                            let mut primary = self.current.primary.as_str();
                            ui.add(
                                egui::TextEdit::multiline(&mut primary)
                                    .font(egui::FontId::monospace(11.5))
                                    .text_color(TEXT_MAIN)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(3),
                            );

                            if let (Some(sec_lbl), Some(sec_val)) =
                                (&self.current.secondary_label, &self.current.secondary)
                            {
                                ui.add_space(6.0);
                                ui.label(
                                    egui::RichText::new(*sec_lbl)
                                        .monospace()
                                        .size(11.0)
                                        .color(ACCENT_PINK),
                                );
                                let mut secondary = sec_val.as_str();
                                ui.add(
                                    egui::TextEdit::multiline(&mut secondary)
                                        .font(egui::FontId::monospace(11.0))
                                        .text_color(TEXT_DIM)
                                        .desired_width(f32::INFINITY)
                                        .desired_rows(4),
                                );
                            }
                        });
                });

            ui.add_space(8.0);

            // Classic Action Buttons Row
            ui.horizontal(|ui| {
                let gen_btn = egui::Button::new(
                    egui::RichText::new("[ GENERATE ]")
                        .monospace()
                        .strong()
                        .color(BG_DARK),
                )
                .fill(ACCENT_GREEN);
                if ui.add(gen_btn).clicked() {
                    self.regenerate();
                }

                let copy_btn = egui::Button::new(
                    egui::RichText::new("[ COPY ]")
                        .monospace()
                        .strong()
                        .color(BG_DARK),
                )
                .fill(BORDER_NEON);
                if ui.add(copy_btn).clicked() {
                    self.copy_output();
                }

                let sound_lbl = if !self.player.has_audio_device() {
                    "[ NO AUDIO ]"
                } else if self.player.is_muted() {
                    "[ UNMUTE ♫ ]"
                } else {
                    "[ MUTE ♫ ]"
                };
                if ui
                    .add_enabled(
                        self.player.has_audio_device(),
                        egui::Button::new(egui::RichText::new(sound_lbl).monospace()),
                    )
                    .clicked()
                {
                    self.player.toggle_mute();
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some((msg, at)) = &self.status {
                        if at.elapsed() < Duration::from_secs(3) {
                            ui.label(
                                egui::RichText::new(msg)
                                    .monospace()
                                    .size(11.0)
                                    .color(ACCENT_GREEN),
                            );
                        }
                    }
                });
            });

            ui.add_space(6.0);

            // Retro Marquee Scroller
            let (scroll_rect, _) = ui.allocate_exact_size(
                egui::vec2(ui.available_width(), 22.0),
                egui::Sense::hover(),
            );
            let sp = ui.painter_at(scroll_rect);
            sp.rect_filled(scroll_rect, 3.0, PANEL_BG);
            let marquee = format!(
                "*** TIP: {} *** POWERED BY OS CSPRNG (ZERO NETWORK) *** KEYFORGE BY @KWAADRAT ***   ",
                self.current.tip
            );
            let text_px = marquee.len() as f32 * 6.8;
            let offset = (t * 55.0) % text_px;
            for copy in 0..2 {
                let x = scroll_rect.min.x + scroll_rect.width() - offset + (copy as f32) * text_px
                    - text_px;
                let y = scroll_rect.center().y + (t * 4.0).sin() * 1.5;
                sp.text(
                    egui::pos2(x, y),
                    egui::Align2::LEFT_CENTER,
                    &marquee,
                    egui::FontId::monospace(11.0),
                    TEXT_DIM,
                );
            }
        });
    }
}
