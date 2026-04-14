use virelai_core::{VirelaiError, VirelaiResult};
use kira::AudioManager;
use kira::AudioManagerSettings;
use kira::DefaultBackend;
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::sound::PlaybackState;
use kira::Tween;
use std::io::Cursor;
use std::path::Path;

/// Wraps the kira audio manager for music playback.
pub struct AudioEngine {
    manager: Option<AudioManager<DefaultBackend>>,
    current_music: Option<StaticSoundHandle>,
    current_voice: Option<StaticSoundHandle>,
    voice_volume_db: f32,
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
            current_voice: None,
            voice_volume_db: 0.0_f32, // 0 dB = full volume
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

    // -- Voice channel ---------------------------------------------------------

    /// Play voice audio from in-memory raw PCM i16 mono samples.
    ///
    /// Converts the raw PCM data into a WAV in memory (by prepending a standard
    /// 44-byte RIFF/WAV header) and plays it through kira.
    pub fn play_voice_audio(&mut self, audio_data: &[u8], sample_rate: u32) -> VirelaiResult<()> {
        if self.manager.is_none() {
            return Ok(());
        }

        self.stop_voice();

        let wav_data = build_wav_from_pcm_i16_mono(audio_data, sample_rate);

        let sound_data = StaticSoundData::from_cursor(Cursor::new(wav_data))
            .map_err(|e| VirelaiError::Audio(format!("Failed to decode voice audio: {e}")))?;

        let sound_data = sound_data.volume(self.voice_volume_db);

        let manager = self.manager.as_mut().unwrap();
        let handle = manager.play(sound_data)
            .map_err(|e| VirelaiError::Audio(format!("Failed to play voice audio: {e}")))?;

        self.current_voice = Some(handle);
        log::info!("Playing voice audio ({} bytes PCM, {} Hz)", audio_data.len(), sample_rate);
        Ok(())
    }

    /// Play a pre-recorded voice audio file (OGG, WAV, etc.).
    pub fn play_voice_file(&mut self, path: &Path) -> VirelaiResult<()> {
        if self.manager.is_none() {
            return Ok(());
        }

        self.stop_voice();

        let sound_data = StaticSoundData::from_file(path)
            .map_err(|e| VirelaiError::Audio(format!("Failed to load voice file {}: {e}", path.display())))?;

        let sound_data = sound_data.volume(self.voice_volume_db);

        let manager = self.manager.as_mut().unwrap();
        let handle = manager.play(sound_data)
            .map_err(|e| VirelaiError::Audio(format!("Failed to play voice file: {e}")))?;

        self.current_voice = Some(handle);
        log::info!("Playing voice file: {}", path.display());
        Ok(())
    }

    /// Stop current voice playback.
    pub fn stop_voice(&mut self) {
        if let Some(mut handle) = self.current_voice.take() {
            handle.stop(Tween::default());
        }
    }

    /// Check if voice audio is currently playing.
    pub fn is_voice_playing(&self) -> bool {
        match &self.current_voice {
            Some(handle) => matches!(
                handle.state(),
                PlaybackState::Playing | PlaybackState::Resuming
            ),
            None => false,
        }
    }

    /// Set voice channel volume.
    ///
    /// `volume` is a linear value in 0.0..=1.0 range. Internally converted to
    /// decibels for kira (0.0 maps to -80 dB silence, 1.0 maps to 0 dB).
    pub fn set_voice_volume(&mut self, volume: f32) {
        let clamped = volume.clamp(0.0, 1.0);
        // Convert linear amplitude to decibels: dB = 20 * log10(amplitude)
        // Treat very small values as silence (-80 dB floor).
        self.voice_volume_db = if clamped < 0.001 {
            -80.0_f32
        } else {
            (20.0_f32 * clamped.log10()).max(-80.0)
        };

        // Apply to currently playing voice if any
        if let Some(handle) = &mut self.current_voice {
            handle.set_volume(self.voice_volume_db, Tween::default());
        }
    }
}

/// Build a standard 44-byte RIFF/WAV header + raw PCM data.
///
/// Assumes signed 16-bit mono samples at the given sample rate.
fn build_wav_from_pcm_i16_mono(pcm_data: &[u8], sample_rate: u32) -> Vec<u8> {
    let num_channels: u16 = 1;
    let bits_per_sample: u16 = 16;
    let byte_rate = sample_rate * u32::from(num_channels) * u32::from(bits_per_sample) / 8;
    let block_align = num_channels * bits_per_sample / 8;
    let data_size = pcm_data.len() as u32;
    let file_size = 36 + data_size; // total file size minus 8 for RIFF header

    let mut wav = Vec::with_capacity(44 + pcm_data.len());

    // RIFF header
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&file_size.to_le_bytes());
    wav.extend_from_slice(b"WAVE");

    // fmt sub-chunk
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes()); // sub-chunk size
    wav.extend_from_slice(&1u16.to_le_bytes());  // PCM format
    wav.extend_from_slice(&num_channels.to_le_bytes());
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&byte_rate.to_le_bytes());
    wav.extend_from_slice(&block_align.to_le_bytes());
    wav.extend_from_slice(&bits_per_sample.to_le_bytes());

    // data sub-chunk
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_size.to_le_bytes());
    wav.extend_from_slice(pcm_data);

    wav
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_structure() {
        // 4 samples of silence (8 bytes of PCM i16 mono)
        let pcm = vec![0u8; 8];
        let wav = build_wav_from_pcm_i16_mono(&pcm, 24000);

        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(&wav[12..16], b"fmt ");
        assert_eq!(&wav[36..40], b"data");

        // data size should equal PCM length
        let data_size = u32::from_le_bytes([wav[40], wav[41], wav[42], wav[43]]);
        assert_eq!(data_size, 8);

        // Total WAV length = 44 header + 8 data
        assert_eq!(wav.len(), 52);
    }

    #[test]
    fn wav_header_sample_rate() {
        let pcm = vec![0u8; 4];
        let wav = build_wav_from_pcm_i16_mono(&pcm, 44100);

        let sr = u32::from_le_bytes([wav[24], wav[25], wav[26], wav[27]]);
        assert_eq!(sr, 44100);
    }

    #[test]
    fn volume_conversion_extremes() {
        let mut engine = AudioEngine {
            manager: None,
            current_music: None,
            current_voice: None,
            voice_volume_db: 0.0_f32,
        };

        // Full volume => 0 dB
        engine.set_voice_volume(1.0);
        assert!((engine.voice_volume_db - 0.0_f32).abs() < 0.01);

        // Silence => -80 dB
        engine.set_voice_volume(0.0);
        assert!((engine.voice_volume_db - (-80.0_f32)).abs() < 0.01);

        // Half volume => ~-6 dB
        engine.set_voice_volume(0.5);
        assert!((engine.voice_volume_db - (-6.02_f32)).abs() < 0.2);
    }
}
