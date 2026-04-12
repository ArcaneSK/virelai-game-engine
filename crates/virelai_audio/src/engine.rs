use virelai_core::{VirelaiError, VirelaiResult};
use kira::AudioManager;
use kira::AudioManagerSettings;
use kira::DefaultBackend;
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::Tween;
use std::path::Path;

/// Wraps the kira audio manager for music playback.
pub struct AudioEngine {
    manager: Option<AudioManager<DefaultBackend>>,
    current_music: Option<StaticSoundHandle>,
}

impl AudioEngine {
    /// Initialize the audio engine. Returns Ok even if no audio device is available (becomes a no-op).
    pub fn new() -> VirelaiResult<Self> {
        let manager = match AudioManager::<DefaultBackend>::new(AudioManagerSettings::default()) {
            Ok(m) => {
                log::info!("Audio engine initialized");
                Some(m)
            }
            Err(e) => {
                log::warn!("Failed to initialize audio: {e} — audio will be disabled");
                None
            }
        };
        Ok(Self {
            manager,
            current_music: None,
        })
    }

    /// Play a music file. Stops any currently playing music.
    pub fn play_music(&mut self, path: &Path) -> VirelaiResult<()> {
        if self.manager.is_none() {
            return Ok(()); // no-op if audio disabled
        }

        // Stop current music before borrowing manager
        self.stop_music();

        let manager = self.manager.as_mut().unwrap();

        let sound_data = StaticSoundData::from_file(path)
            .map_err(|e| VirelaiError::Audio(format!("Failed to load audio {}: {e}", path.display())))?;

        let handle = manager.play(sound_data)
            .map_err(|e| VirelaiError::Audio(format!("Failed to play audio: {e}")))?;

        self.current_music = Some(handle);
        log::info!("Playing music: {}", path.display());
        Ok(())
    }

    /// Stop the current music.
    pub fn stop_music(&mut self) {
        if let Some(mut handle) = self.current_music.take() {
            handle.stop(Tween::default());
        }
    }

    /// Whether music is currently playing.
    pub fn is_playing(&self) -> bool {
        self.current_music.is_some()
    }

    /// Whether the audio engine is available.
    pub fn is_available(&self) -> bool {
        self.manager.is_some()
    }
}
