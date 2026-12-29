use std::io::Cursor;
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub(crate) enum Sound {
    Select,
    Next,
    Back,
    Complete,
}

impl Sound {
    fn wav(self) -> &'static [u8] {
        match self {
            Self::Select => include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/sounds/onboarding-select.wav"
            )),
            Self::Next => include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/sounds/onboarding-next.wav"
            )),
            Self::Back => include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/sounds/onboarding-back.wav"
            )),
            Self::Complete => include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../assets/sounds/onboarding-complete.wav"
            )),
        }
    }
}

pub(crate) fn play(sound: Sound) {
    // Keep rapid slider and option changes from producing a stream of tones.
    static LAST_SELECT: OnceLock<Mutex<Option<Instant>>> = OnceLock::new();
    if matches!(sound, Sound::Select) {
        let mut last = LAST_SELECT
            .get_or_init(Default::default)
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        if last.is_some_and(|time| now.duration_since(time) < Duration::from_millis(100)) {
            return;
        }
        *last = Some(now);
    }

    static PLAYER: OnceLock<Option<mpsc::Sender<Sound>>> = OnceLock::new();
    let player = PLAYER.get_or_init(|| {
        let (sender, receiver) = mpsc::channel::<Sound>();
        std::thread::Builder::new()
            .name("flowspire-onboarding-audio".into())
            .spawn(move || {
                let Ok((_stream, handle)) = rodio::OutputStream::try_default() else {
                    return;
                };
                for sound in receiver {
                    if let (Ok(sink), Ok(source)) = (
                        rodio::Sink::try_new(&handle),
                        rodio::Decoder::new(Cursor::new(sound.wav())),
                    ) {
                        sink.append(source);
                        sink.detach();
                    }
                }
            })
            .ok()
            .map(|_| sender)
    });
    if let Some(sender) = player {
        let _ = sender.send(sound);
    }
}

#[cfg(test)]
mod tests {
    use super::Sound;

    #[test]
    fn generated_sounds_are_wave_files() {
        for sound in [Sound::Select, Sound::Next, Sound::Back, Sound::Complete] {
            let wav = sound.wav();
            assert_eq!(&wav[..4], b"RIFF");
            assert_eq!(&wav[8..12], b"WAVE");
            assert!(wav.len() > 44);
        }
    }
}
