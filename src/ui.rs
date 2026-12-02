use crate::font::glyph;
use crate::gen::{generate, GeneratedKey, KeyKind};
use crate::synth::ChiptunePlayer;
use arboard::Clipboard;
use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Window, WindowOptions};
use std::time::{Duration, Instant};

const W: usize = 480;
const H: usize = 300;

const BG: u32 = 0x000A_0D16;
const PANEL: u32 = 0x0012_1826;
const BORDER: u32 = 0x0038_BDF8;
const GREEN: u32 = 0x0000_FF9C;
const PINK: u32 = 0x00FF_2E7E;
const TEXT: u32 = 0x00E2_E8F0;
const DIM: u32 = 0x0088_99AA;

#[derive(Clone, Copy)]
struct Rect {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

impl Rect {
    fn contains(self, mx: f32, my: f32) -> bool {
        let (x, y) = (mx as isize, my as isize);
        x >= self.x as isize
            && x < (self.x + self.w) as isize
            && y >= self.y as isize
            && y < (self.y + self.h) as isize
    }
}

fn fill_rect(buf: &mut [u32], r: Rect, color: u32) {
    for row in r.y..(r.y + r.h).min(H) {
        let base = row * W;
        for col in r.x..(r.x + r.w).min(W) {
            buf[base + col] = color;
        }
    }
}

fn stroke_rect(buf: &mut [u32], r: Rect, color: u32) {
    for col in r.x..(r.x + r.w).min(W) {
        buf[r.y * W + col] = color;
        buf[(r.y + r.h - 1).min(H - 1) * W + col] = color;
    }
    for row in r.y..(r.y + r.h).min(H) {
        buf[row * W + r.x] = color;
        buf[row * W + (r.x + r.w - 1).min(W - 1)] = color;
    }
}

fn draw_char(buf: &mut [u32], x: isize, y: isize, ch: u8, scale: usize, color: u32) {
    let g = glyph(ch);
    for (gy, &bits) in g.iter().enumerate() {
        for gx in 0..5 {
            if (bits >> (4 - gx)) & 1 != 0 {
                for sy in 0..scale {
                    for sx in 0..scale {
                        let px = x + (gx * scale + sx) as isize;
                        let py = y + (gy * scale + sy) as isize;
                        if px >= 0 && py >= 0 && (px as usize) < W && (py as usize) < H {
                            buf[py as usize * W + px as usize] = color;
                        }
                    }
                }
            }
        }
    }
}

fn draw_text(buf: &mut [u32], x: isize, y: isize, text: &str, scale: usize, color: u32) {
    let step = (6 * scale) as isize;
    for (i, b) in text.bytes().enumerate() {
        draw_char(buf, x + i as isize * step, y, b, scale, color);
    }
}

fn draw_wrapped(
    buf: &mut [u32],
    x: usize,
    mut y: usize,
    max_cols: usize,
    max_lines: usize,
    text: &str,
    color: u32,
) -> usize {
    let mut lines_drawn = 0;
    for raw_line in text.lines() {
        let bytes = raw_line.as_bytes();
        if bytes.is_empty() {
            y += 10;
            lines_drawn += 1;
            if lines_drawn >= max_lines {
                break;
            }
            continue;
        }
        for chunk in bytes.chunks(max_cols) {
            if lines_drawn >= max_lines {
                return lines_drawn;
            }
            if let Ok(s) = std::str::from_utf8(chunk) {
                draw_text(buf, x as isize, y as isize, s, 1, color);
            }
            y += 10;
            lines_drawn += 1;
        }
    }
    lines_drawn
}

fn draw_button(buf: &mut [u32], r: Rect, label: &str, bg: u32, fg: u32, border: u32) {
    fill_rect(buf, r, bg);
    stroke_rect(buf, r, border);
    let tx = r.x + r.w.saturating_sub(label.len() * 6) / 2;
    let ty = r.y + r.h.saturating_sub(7) / 2;
    draw_text(buf, tx as isize, ty as isize, label, 1, fg);
}

pub fn run(start_muted: bool, start_beeper: bool) {
    let mut window = match Window::new(
        "KEYFORGE v0.1.3 // CSPRNG",
        W,
        H,
        WindowOptions {
            resize: false,
            scale: minifb::Scale::X1,
            ..WindowOptions::default()
        },
    ) {
        Ok(w) => w,
        Err(e) => {
            eprintln!("failed to open window: {e}");
            return;
        }
    };
    window.set_target_fps(60);

    let player = ChiptunePlayer::start(start_muted, start_beeper);
    let mut clipboard = Clipboard::new().ok();
    let mut kind_idx: usize = 0;
    let mut current: GeneratedKey = generate(KeyKind::ALL[kind_idx]).expect("CSPRNG failure");
    let mut status: Option<(&'static str, Instant)> = None;
    let mut prev_mouse = false;
    let mut drag_anchor: Option<(f32, f32)> = None;
    let mut buf = vec![BG; W * H];
    let start = Instant::now();

    let mut stars: Vec<(f32, f32, f32)> = (0..48)
        .map(|i| {
            (
                ((i * 73) % W) as f32,
                ((i * 19) % 58) as f32,
                0.7 + ((i * 13) % 25) as f32 * 0.1,
            )
        })
        .collect();

    let prev_btn = Rect {
        x: 12,
        y: 74,
        w: 24,
        h: 20,
    };
    let next_btn = Rect {
        x: 356,
        y: 74,
        w: 24,
        h: 20,
    };
    let gen_btn = Rect {
        x: 12,
        y: 240,
        w: 96,
        h: 22,
    };
    let copy_btn = Rect {
        x: 116,
        y: 240,
        w: 84,
        h: 22,
    };
    let mute_btn = Rect {
        x: 208,
        y: 240,
        w: 78,
        h: 22,
    };
    let beep_btn = Rect {
        x: 294,
        y: 240,
        w: 72,
        h: 22,
    };

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let t = start.elapsed().as_secs_f32();
        buf.fill(BG);

        // Input handling
        let mut regen = window.is_key_pressed(Key::Space, KeyRepeat::No)
            || window.is_key_pressed(Key::Enter, KeyRepeat::No)
            || window.is_key_pressed(Key::G, KeyRepeat::No);
        if window.is_key_pressed(Key::Left, KeyRepeat::No) {
            kind_idx = (kind_idx + KeyKind::ALL.len() - 1) % KeyKind::ALL.len();
            regen = true;
        }
        if window.is_key_pressed(Key::Right, KeyRepeat::No)
            || window.is_key_pressed(Key::Tab, KeyRepeat::No)
        {
            kind_idx = (kind_idx + 1) % KeyKind::ALL.len();
            regen = true;
        }
        let mut do_copy = window.is_key_pressed(Key::C, KeyRepeat::No);
        let mut do_mute = window.is_key_pressed(Key::M, KeyRepeat::No);
        let mut do_beep = window.is_key_pressed(Key::B, KeyRepeat::No);

        let mouse_down = window.get_mouse_down(MouseButton::Left);
        if mouse_down && !prev_mouse {
            if let Some((mx, my)) = window.get_mouse_pos(MouseMode::Clamp) {
                if prev_btn.contains(mx, my) {
                    kind_idx = (kind_idx + KeyKind::ALL.len() - 1) % KeyKind::ALL.len();
                    regen = true;
                } else if next_btn.contains(mx, my) {
                    kind_idx = (kind_idx + 1) % KeyKind::ALL.len();
                    regen = true;
                } else if gen_btn.contains(mx, my) {
                    regen = true;
                } else if copy_btn.contains(mx, my) {
                    do_copy = true;
                } else if mute_btn.contains(mx, my) {
                    do_mute = true;
                } else if beep_btn.contains(mx, my) {
                    do_beep = true;
                } else {
                    drag_anchor = Some((mx, my));
                }
            }
        } else if mouse_down {
            if let (Some((ax, ay)), Some((mx, my))) =
                (drag_anchor, window.get_mouse_pos(MouseMode::Pass))
            {
                let dx = (mx - ax).round() as isize;
                let dy = (my - ay).round() as isize;
                if dx != 0 || dy != 0 {
                    let (wx, wy) = window.get_position();
                    window.set_position(wx + dx, wy + dy);
                }
            }
        } else {
            drag_anchor = None;
        }
        prev_mouse = mouse_down;

        if regen {
            if let Ok(k) = generate(KeyKind::ALL[kind_idx]) {
                current = k;
                status = Some(("FORGED!", Instant::now()));
            }
        }
        if do_copy {
            if let Some(cb) = clipboard.as_mut() {
                if cb.set_text(current.format_for_clipboard()).is_ok() {
                    status = Some(("COPIED!", Instant::now()));
                }
            }
        }
        if do_mute && player.has_audio_device() {
            player.toggle_mute();
        }
        if do_beep && player.has_audio_device() {
            player.toggle_beeper();
            status = Some((
                if player.is_beeper() {
                    "1-BIT!"
                } else {
                    "AMIGA!"
                },
                Instant::now(),
            ));
        }

        // Top copperbar / starfield header
        let hdr = Rect {
            x: 12,
            y: 10,
            w: W - 24,
            h: 56,
        };
        fill_rect(&mut buf, hdr, PANEL);
        // Subtle copperbar line
        let bar_y = hdr.y + 4 + (((t * 2.4).sin() * 0.5 + 0.5) * 44.0) as usize;
        fill_rect(
            &mut buf,
            Rect {
                x: hdr.x + 1,
                y: bar_y,
                w: hdr.w - 2,
                h: 3,
            },
            0x001D_2E48,
        );
        stroke_rect(&mut buf, hdr, BORDER);

        for s in &mut stars {
            s.0 -= s.2;
            if s.0 < 0.0 {
                s.0 = (hdr.w - 4) as f32;
            }
            let px = hdr.x + 2 + (s.0 as usize % (hdr.w - 4));
            let py = hdr.y + 2 + (s.1 as usize % (hdr.h - 4));
            buf[py * W + px] = if s.2 > 2.0 { 0x00FF_FFFF } else { DIM };
        }

        draw_text(&mut buf, 114, 22, "K E Y F O R G E   0 . 1", 2, GREEN);
        draw_text(
            &mut buf,
            96,
            48,
            "OFFLINE CSPRNG // ZERO TELEMETRY",
            1,
            PINK,
        );

        // Target selector row
        draw_button(&mut buf, prev_btn, "<", PANEL, BORDER, BORDER);
        let sel_box = Rect {
            x: 40,
            y: 74,
            w: 312,
            h: 20,
        };
        fill_rect(&mut buf, sel_box, PANEL);
        stroke_rect(&mut buf, sel_box, 0x0033_4155);
        draw_text(&mut buf, 48, 81, KeyKind::ALL[kind_idx].label(), 1, TEXT);
        draw_button(&mut buf, next_btn, ">", PANEL, BORDER, BORDER);

        let ent = format!("{}b", current.entropy_bits);
        draw_text(&mut buf, 392, 81, "ENTROPY:", 1, DIM);
        draw_text(&mut buf, 444, 81, &ent, 1, GREEN);

        // Output box
        let out_box = Rect {
            x: 12,
            y: 102,
            w: W - 24,
            h: 130,
        };
        fill_rect(&mut buf, out_box, PANEL);
        stroke_rect(&mut buf, out_box, 0x0033_4155);

        draw_text(&mut buf, 20, 110, current.primary_label, 1, BORDER);
        let used = draw_wrapped(&mut buf, 20, 122, 73, 5, &current.primary, TEXT);
        if let (Some(sec_lbl), Some(sec)) = (&current.secondary_label, &current.secondary) {
            let y2 = 126 + used * 10;
            if y2 + 20 < out_box.y + out_box.h {
                draw_text(&mut buf, 20, y2 as isize, sec_lbl, 1, PINK);
                let max_l = (out_box.y + out_box.h - (y2 + 12)) / 10;
                draw_wrapped(&mut buf, 20, y2 + 12, 73, max_l, sec, DIM);
            }
        }

        // Action buttons
        draw_button(&mut buf, gen_btn, "[GENERATE]", GREEN, BG, GREEN);
        draw_button(&mut buf, copy_btn, "[COPY]", BORDER, BG, BORDER);
        let mute_lbl = if !player.has_audio_device() {
            "[NO AUDIO]"
        } else if player.is_muted() {
            "[UNMUTE]"
        } else {
            "[MUTE]"
        };
        draw_button(&mut buf, mute_btn, mute_lbl, PANEL, TEXT, 0x0047_5569);
        let beep_lbl = if player.is_beeper() {
            "[1-BIT]"
        } else {
            "[BEEP]"
        };
        let beep_border = if player.is_beeper() {
            PINK
        } else {
            0x0047_5569
        };
        draw_button(&mut buf, beep_btn, beep_lbl, PANEL, TEXT, beep_border);

        if let Some((msg, at)) = status {
            if at.elapsed() < Duration::from_secs(2) {
                draw_text(&mut buf, 378, 248, msg, 1, GREEN);
            }
        }

        // Sine-wave scroller at bottom
        let scr = Rect {
            x: 12,
            y: 270,
            w: W - 24,
            h: 20,
        };
        fill_rect(&mut buf, scr, PANEL);
        let msg = format!(
            "*** {} *** [SPACE/G] GEN  [C] COPY  [M] MUTE  [B] 1-BIT BEEP  [<-/->] TARGET ***   ",
            current.tip
        );
        let bytes = msg.as_bytes();
        let total_w = (bytes.len() * 6) as f32;
        let offset = (t * 60.0) % total_w;
        for (i, &ch) in bytes.iter().enumerate() {
            let mut gx = scr.x as f32 + scr.w as f32 - offset + (i * 6) as f32;
            if gx < (scr.x as f32 - 6.0) {
                gx += total_w;
            }
            if gx >= scr.x as f32 + 2.0 && gx <= (scr.x + scr.w - 8) as f32 {
                let wave = (t * 4.5 + i as f32 * 0.25).sin() * 3.0;
                draw_char(&mut buf, gx as isize, 276 + wave as isize, ch, 1, TEXT);
            }
        }

        if window.update_with_buffer(&buf, W, H).is_err() {
            break;
        }
    }
}
