//! Generate original Flowspire onboarding tones using only the Rust standard library.
//! Run from the repository root with `rustc scripts/generate-onboarding-sounds.rs`.

use std::f64::consts::TAU;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

const RATE: u32 = 44_100;

// Start time, body frequency, duration, level, stereo position.
type Note = (f64, f64, f64, f64, f64);

fn render(name: &str, duration: f64, notes: &[Note]) -> io::Result<()> {
    let frames = (duration * RATE as f64).round() as u32;
    let data_size = frames * 4;
    let mut wav = Vec::with_capacity((44 + data_size) as usize);
    wav.write_all(b"RIFF")?;
    wav.write_all(&(36 + data_size).to_le_bytes())?;
    wav.write_all(b"WAVEfmt ")?;
    wav.write_all(&16u32.to_le_bytes())?;
    wav.write_all(&1u16.to_le_bytes())?;
    wav.write_all(&2u16.to_le_bytes())?;
    wav.write_all(&RATE.to_le_bytes())?;
    wav.write_all(&(RATE * 4).to_le_bytes())?;
    wav.write_all(&4u16.to_le_bytes())?;
    wav.write_all(&16u16.to_le_bytes())?;
    wav.write_all(b"data")?;
    wav.write_all(&data_size.to_le_bytes())?;
    let mut random = 0x5a17_83cdu32;
    let (mut noise_low, mut noise_mid) = (0.0, 0.0);
    for frame in 0..frames {
        let time = frame as f64 / RATE as f64;
        // A short, band-limited texture gives each tap a dry, tactile onset.
        random ^= random << 13;
        random ^= random >> 17;
        random ^= random << 5;
        let white = random as f64 / u32::MAX as f64 * 2.0 - 1.0;
        noise_low += 0.269 * (white - noise_low);
        noise_mid += 0.101 * (noise_low - noise_mid);
        let texture = noise_low - noise_mid;
        let (mut left, mut right) = (0.0, 0.0);
        for &(start, frequency, length, level, pan) in notes {
            let age = time - start;
            if !(0.0..length).contains(&age) {
                continue;
            }
            let attack = (age / 0.0015).min(1.0);
            let release = ((length - age) / 0.008).min(1.0);
            let phase = TAU * frequency * (age + 0.025 * 0.006 * (1.0 - (-age / 0.006).exp()));
            let body = phase.sin() * (-age / 0.014).exp();
            let resonance = 0.19 * (1.83 * phase).sin() * (-age / 0.007).exp();
            let onset = 0.50 * texture * (-age / 0.0035).exp();
            let tone = (body + resonance + onset) * level * attack * release;
            left += tone * ((1.0 - pan) / 2.0).sqrt();
            right += tone * ((1.0 + pan) / 2.0).sqrt();
        }
        for sample in [left, right] {
            wav.write_all(&((sample * 32767.0).round() as i16).to_le_bytes())?;
        }
    }
    fs::write(
        Path::new("assets/sounds").join(format!("onboarding-{name}.wav")),
        wav,
    )
}

fn main() -> io::Result<()> {
    fs::create_dir_all("assets/sounds")?;
    render("select", 0.065, &[(0.0, 285.0, 0.06, 0.12, 0.0)])?;
    render(
        "next",
        0.14,
        &[
            (0.0, 265.0, 0.06, 0.11, -0.1),
            (0.055, 325.0, 0.065, 0.095, 0.1),
        ],
    )?;
    render("back", 0.085, &[(0.0, 235.0, 0.075, 0.12, 0.0)])?;
    render(
        "complete",
        0.22,
        &[
            (0.0, 260.0, 0.065, 0.11, -0.1),
            (0.06, 300.0, 0.065, 0.10, 0.0),
            (0.12, 340.0, 0.075, 0.09, 0.1),
        ],
    )
}
