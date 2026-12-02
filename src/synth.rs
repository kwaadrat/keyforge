use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tinyaudio::prelude::*;

/// Procedural 16-bit style chiptune synthesizer (4-channel tracker loop in A minor).
/// Runs completely in memory with zero external audio assets.
pub struct ChiptunePlayer {
    muted: Arc<AtomicBool>,
    _device: Option<OutputDevice>,
}

// MIDI note to Hz
fn midi_hz(note: f32) -> f32 {
    440.0 * 2.0_f32.powf((note - 69.0) / 12.0)
}

// 16-step A-minor cracktro arpeggio pattern (MIDI notes)
const LEAD_PATTERN: [f32; 32] = [
    69.0, 72.0, 76.0, 81.0, 76.0, 72.0, 69.0, 76.0, 67.0, 71.0, 74.0, 79.0, 74.0, 71.0, 67.0, 74.0,
    65.0, 69.0, 72.0, 77.0, 72.0, 69.0, 65.0, 72.0, 64.0, 68.0, 71.0, 76.0, 71.0, 68.0, 64.0, 71.0,
];

const BASS_PATTERN: [f32; 8] = [45.0, 45.0, 43.0, 43.0, 41.0, 41.0, 40.0, 40.0];

impl ChiptunePlayer {
    pub fn start(start_muted: bool) -> Self {
        let muted = Arc::new(AtomicBool::new(start_muted));
        let muted_cb = Arc::clone(&muted);

        let params = OutputDeviceParameters {
            channels_count: 2,
            sample_rate: 44100,
            channel_sample_count: 1024,
        };

        let mut sample_idx: u64 = 0;
        let mut lead_phase = 0.0_f32;
        let mut bass_phase = 0.0_f32;
        let mut arp_phase = 0.0_f32;
        let mut lfsr: u32 = 0xACE1;

        let device = run_output_device(params, move |data| {
            let is_muted = muted_cb.load(Ordering::Relaxed);
            // ~138 BPM -> 16th note = ~0.1087s -> ~4793 samples
            const STEP_SAMPLES: u64 = 4800;

            for frame in data.chunks_mut(2) {
                if is_muted {
                    frame[0] = 0.0;
                    frame[1] = 0.0;
                    sample_idx = sample_idx.wrapping_add(1);
                    continue;
                }

                let step = (sample_idx / STEP_SAMPLES) as usize;
                let step_pos = (sample_idx % STEP_SAMPLES) as f32 / STEP_SAMPLES as f32;

                // 1. Lead square wave (25% duty cycle) with crisp envelope
                let lead_freq = midi_hz(LEAD_PATTERN[step % LEAD_PATTERN.len()]);
                lead_phase = (lead_phase + lead_freq / 44100.0) % 1.0;
                let lead_env = (1.0 - step_pos).powf(1.4);
                let lead = if lead_phase < 0.25 { 1.0 } else { -1.0 } * lead_env * 0.14;

                // 2. Bass triangle/pulse hybrid
                let bass_step = (step / 4) % BASS_PATTERN.len();
                let bass_freq = midi_hz(BASS_PATTERN[bass_step]);
                bass_phase = (bass_phase + bass_freq / 44100.0) % 1.0;
                let bass_tri = 4.0 * (bass_phase - 0.5).abs() - 1.0;
                let bass = bass_tri * 0.18;

                // 3. Fast 16-bit chord shimmer (60Hz style rapid arp)
                let chord_offset = match (sample_idx / 900) % 3 {
                    0 => 0.0,
                    1 => 3.0,
                    _ => 7.0,
                };
                let arp_freq = midi_hz(BASS_PATTERN[bass_step] + 12.0 + chord_offset);
                arp_phase = (arp_phase + arp_freq / 44100.0) % 1.0;
                let arp = (arp_phase * TAU).sin() * 0.07;

                // 4. Crisp 16-bit noise hi-hat / snare on off-beats
                let bit = (lfsr ^ (lfsr >> 2) ^ (lfsr >> 3) ^ (lfsr >> 5)) & 1;
                lfsr = (lfsr >> 1) | (bit << 15);
                let noise_raw = if (lfsr & 1) == 1 { 1.0 } else { -1.0 };
                let drum_env = if step % 4 == 2 {
                    (1.0 - step_pos).powf(4.0) * 0.11
                } else if step % 2 == 1 {
                    (1.0 - step_pos).powf(7.0) * 0.05
                } else {
                    0.0
                };
                let perc = noise_raw * drum_env;

                let mix = (lead + bass + arp + perc).clamp(-0.6, 0.6);
                frame[0] = mix;
                frame[1] = mix;
                sample_idx = sample_idx.wrapping_add(1);
            }
        })
        .ok();

        Self {
            muted,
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

    pub fn has_audio_device(&self) -> bool {
        self._device.is_some()
    }
}
