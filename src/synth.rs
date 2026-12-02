use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tinyaudio::prelude::*;

/// Procedural 4-channel Amiga-style driving tracker + optional 1-bit PC Speaker mode.
/// Zero external audio assets; 100% synthesized in real time.
pub struct ChiptunePlayer {
    muted: Arc<AtomicBool>,
    beeper: Arc<AtomicBool>,
    _device: Option<OutputDevice>,
}

#[inline]
fn midi_hz(note: u8) -> f32 {
    440.0 * 2.0_f32.powf((note as f32 - 69.0) / 12.0)
}

// 128-step (8-bar, 16th-note) original highway-racer lead in A minor (0 = rest).
#[rustfmt::skip]
const LEAD_NOTES: [u8; 128] = [
    // Bar 1-2: Am driving motif
    69, 0, 72, 0, 76, 0, 72, 76,  81, 0, 79, 0, 76, 0, 72, 0,
    74, 0, 76, 0, 79, 0, 76, 74,  72, 0, 71, 0, 69, 0, 64, 0,
    // Bar 3-4: F -> G lift
    65, 0, 69, 0, 72, 0, 77, 0,   76, 0, 72, 0, 69, 0, 65, 0,
    67, 0, 71, 0, 74, 0, 79, 76,  74, 0, 71, 0, 67, 0, 71, 0,
    // Bar 5-6: High Am -> Dm energy
    81, 0, 81, 79, 76, 0, 72, 0,  74, 0, 76, 79, 81, 0, 84, 0,
    83, 0, 81, 0, 79, 0, 76, 0,   74, 0, 77, 0, 76, 0, 74, 0,
    // Bar 7-8: F -> E7 demoscene turnaround
    72, 0, 76, 0, 72, 0, 69, 0,   71, 0, 74, 0, 71, 0, 67, 0,
    68, 0, 71, 0, 76, 0, 80, 0,   83, 0, 80, 76, 71, 0, 68, 0,
];

// Chord progression (8 bars, 16th-note root MIDI notes): Am, Am, F, G, Am, Dm, F, E
const BAR_ROOTS: [u8; 8] = [45, 45, 41, 43, 45, 50, 41, 40];
// Minor vs Major triad third offset per bar
const BAR_THIRD: [u8; 8] = [3, 3, 4, 4, 3, 3, 4, 4];

impl ChiptunePlayer {
    pub fn start(start_muted: bool, start_beeper: bool) -> Self {
        let muted = Arc::new(AtomicBool::new(start_muted));
        let beeper = Arc::new(AtomicBool::new(start_beeper));
        let muted_cb = Arc::clone(&muted);
        let beeper_cb = Arc::clone(&beeper);

        let params = OutputDeviceParameters {
            channels_count: 2,
            sample_rate: 44100,
            channel_sample_count: 1024,
        };

        let mut sample_idx: u64 = 0;
        let mut lead_phase = 0.0_f32;
        let mut bass_phase = 0.0_f32;
        let mut arp_phase = 0.0_f32;
        let mut kick_phase = 0.0_f32;
        let mut pwm_phase = 0.0_f32;
        let mut lfsr: u32 = 0xACE1;

        let device = run_output_device(params, move |data| {
            let is_muted = muted_cb.load(Ordering::Relaxed);
            let is_beeper = beeper_cb.load(Ordering::Relaxed);
            // ~148 BPM -> 16th note = ~4470 samples
            const STEP_SAMPLES: u64 = 4470;

            for frame in data.chunks_mut(2) {
                if is_muted {
                    frame[0] = 0.0;
                    frame[1] = 0.0;
                    sample_idx = sample_idx.wrapping_add(1);
                    continue;
                }

                let step = (sample_idx / STEP_SAMPLES) as usize;
                let step_pos = (sample_idx % STEP_SAMPLES) as f32 / STEP_SAMPLES as f32;
                let bar = (step / 16) % BAR_ROOTS.len();
                let beat_step = step % 16;

                // 1. Lead pulse (25% duty) + subtle 6Hz vibrato
                let lead_note = LEAD_NOTES[step % LEAD_NOTES.len()];
                let lead = if lead_note > 0 {
                    let vib = (sample_idx as f32 * (6.0 * TAU / 44100.0)).sin() * 0.004;
                    let freq = midi_hz(lead_note) * (1.0 + vib);
                    lead_phase = (lead_phase + freq / 44100.0) % 1.0;
                    let env = (1.0 - step_pos * 0.85).powf(1.2);
                    (if lead_phase < 0.25 { 1.0 } else { -1.0 }) * env * 0.14
                } else {
                    0.0
                };

                // 2. Driving 16th-note octave-pumping highway bass
                let root = BAR_ROOTS[bar];
                let bass_note = if beat_step % 2 == 1 { root + 12 } else { root };
                let bass_freq = midi_hz(bass_note);
                bass_phase = (bass_phase + bass_freq / 44100.0) % 1.0;
                let saw = 2.0 * bass_phase - 1.0;
                let sq = if bass_phase < 0.5 { 1.0 } else { -1.0 };
                let bass_env = 1.0 - step_pos * 0.45;
                let bass = (saw * 0.55 + sq * 0.45) * bass_env * 0.16;

                // 3. PAL Amiga 50Hz rapid chord arpeggio (882 samples @ 44.1kHz)
                let arp_offset = match (sample_idx / 882) % 3 {
                    0 => 0,
                    1 => BAR_THIRD[bar],
                    _ => 7,
                };
                let arp_freq = midi_hz(root + 12 + arp_offset);
                arp_phase = (arp_phase + arp_freq / 44100.0) % 1.0;
                let arp = (if arp_phase < 0.5 { 1.0 } else { -1.0 }) * 0.055;

                // 4. Kick (4-on-the-floor) + LFSR snare / hats
                let kick = if beat_step.is_multiple_of(4) {
                    let k_freq = 135.0 * (1.0 - step_pos).powf(2.2) + 42.0;
                    kick_phase = (kick_phase + k_freq / 44100.0) % 1.0;
                    (kick_phase * TAU).sin() * (1.0 - step_pos).powf(2.0) * 0.24
                } else {
                    kick_phase = 0.0;
                    0.0
                };

                let bit = (lfsr ^ (lfsr >> 2) ^ (lfsr >> 3) ^ (lfsr >> 5)) & 1;
                lfsr = (lfsr >> 1) | (bit << 15);
                let noise = if (lfsr & 1) == 1 { 1.0 } else { -1.0 };
                let drum_env = if beat_step == 4 || beat_step == 12 {
                    (1.0 - step_pos).powf(3.2) * 0.14
                } else if beat_step % 2 == 1 {
                    (1.0 - step_pos).powf(7.0) * 0.045
                } else {
                    0.0
                };

                let mut mix = (lead + bass + arp + kick + noise * drum_env).clamp(-0.65, 0.65);

                // Optional 1-bit PC Speaker (PIT 8254 PWM buzzer emulation)
                if is_beeper {
                    pwm_phase = (pwm_phase + 16000.0 / 44100.0) % 1.0;
                    let duty = (mix * 1.4 + 0.5).clamp(0.05, 0.95);
                    mix = if pwm_phase < duty { 0.22 } else { -0.22 };
                }

                frame[0] = mix;
                frame[1] = mix;
                sample_idx = sample_idx.wrapping_add(1);
            }
        })
        .ok();

        Self {
            muted,
            beeper,
            _device: device,
        }
    }

    pub fn is_muted(&self) -> bool {
        self.muted.load(Ordering::Relaxed)
    }

    pub fn toggle_mute(&self) {
        let prev = self.muted.load(Ordering::Relaxed);
        self.muted.store(!prev, Ordering::Relaxed);
    }

    pub fn is_beeper(&self) -> bool {
        self.beeper.load(Ordering::Relaxed)
    }

    pub fn toggle_beeper(&self) {
        let prev = self.beeper.load(Ordering::Relaxed);
        self.beeper.store(!prev, Ordering::Relaxed);
    }

    pub fn has_audio_device(&self) -> bool {
        self._device.is_some()
    }
}
