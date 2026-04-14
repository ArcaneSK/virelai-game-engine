/// Viseme variants for lip-sync animation.
/// Based on a simplified set covering the major mouth shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Viseme {
    /// Mouth closed / silence.
    Silent,
    /// Bilabial plosives: P, B, M.
    PP,
    /// Labiodental fricatives: F, V.
    FF,
    /// Dental fricatives: TH (voiced and voiceless).
    TH,
    /// Alveolar plosives/taps: T, D, N, L.
    DD,
    /// Velar plosives: K, G, NG.
    KK,
    /// Affricates / postalveolar: CH, J, SH, ZH.
    CH,
    /// Alveolar fricatives: S, Z.
    SS,
    /// Nasal: N, M, NG (when distinguished from plosive context).
    NN,
    /// Rhotic: R.
    RR,
    /// Open vowel: AH, AA, AE.
    AA,
    /// Front mid/close vowel: EH, IH, IY, EY.
    EE,
    /// Rounded vowel: OW, UW, OO, UH.
    OO,
}

/// A single viseme event with timing information.
#[derive(Debug, Clone, PartialEq)]
pub struct VisemeEvent {
    /// Time offset in milliseconds from the start of the utterance.
    pub time_ms: u32,
    /// The viseme at this time.
    pub viseme: Viseme,
    /// Duration of this viseme in milliseconds.
    pub duration_ms: u32,
}

/// A sequence of viseme events for an entire utterance.
#[derive(Debug, Clone)]
pub struct VisemeData {
    pub events: Vec<VisemeEvent>,
    pub total_duration_ms: u32,
}

impl VisemeData {
    /// Return the viseme active at `elapsed_ms` into the utterance.
    /// Returns `Viseme::Silent` if no event covers the given time.
    pub fn viseme_at(&self, elapsed_ms: u32) -> Viseme {
        // Walk events in reverse to find the last event whose start <= elapsed
        for event in self.events.iter().rev() {
            if elapsed_ms >= event.time_ms && elapsed_ms < event.time_ms + event.duration_ms {
                return event.viseme;
            }
        }
        Viseme::Silent
    }

    /// Returns true if the elapsed time exceeds the total duration.
    pub fn is_finished(&self, elapsed_ms: u32) -> bool {
        elapsed_ms >= self.total_duration_ms
    }
}

/// Map a phoneme string (ARPABET or IPA) to a Viseme.
/// Returns `Viseme::Silent` for unrecognized phonemes.
pub fn phoneme_to_viseme(phoneme: &str) -> Viseme {
    // Normalize: uppercase, strip trailing stress digits (ARPABET convention)
    let upper = phoneme.to_uppercase();
    let trimmed = upper.trim_end_matches(|c: char| c.is_ascii_digit());

    match trimmed {
        // Bilabial plosives / nasals
        "P" | "B" | "M" | "p" | "b" | "m" => Viseme::PP,
        // Labiodental fricatives
        "F" | "V" | "f" | "v" => Viseme::FF,
        // Dental fricatives (ARPABET: TH = voiceless, DH = voiced)
        "TH" | "DH" => Viseme::TH,
        // Alveolar plosives / laterals
        "T" | "D" | "L" => Viseme::DD,
        // Velar plosives
        "K" | "G" | "NG" => Viseme::KK,
        // Affricates / postalveolar
        "CH" | "JH" | "SH" | "ZH" => Viseme::CH,
        // Alveolar fricatives
        "S" | "Z" => Viseme::SS,
        // Nasals (standalone mapping -- in practice PP often covers M)
        "N" => Viseme::NN,
        // Rhotic
        "R" | "ER" => Viseme::RR,
        // Open vowels
        "AA" | "AE" | "AH" | "AO" | "AW" | "AY" => Viseme::AA,
        // Front vowels
        "EH" | "EY" | "IH" | "IY" => Viseme::EE,
        // Rounded vowels
        "OW" | "OY" | "UH" | "UW" => Viseme::OO,
        // Glottal / approximants -- map to silent or nearest
        "HH" | "W" | "Y" => Viseme::Silent,
        // Silence / unknown
        _ => Viseme::Silent,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viseme_at_returns_correct_viseme() {
        let data = VisemeData {
            events: vec![
                VisemeEvent { time_ms: 0, viseme: Viseme::PP, duration_ms: 100 },
                VisemeEvent { time_ms: 100, viseme: Viseme::AA, duration_ms: 200 },
                VisemeEvent { time_ms: 300, viseme: Viseme::DD, duration_ms: 150 },
            ],
            total_duration_ms: 450,
        };

        assert_eq!(data.viseme_at(0), Viseme::PP);
        assert_eq!(data.viseme_at(50), Viseme::PP);
        assert_eq!(data.viseme_at(100), Viseme::AA);
        assert_eq!(data.viseme_at(250), Viseme::AA);
        assert_eq!(data.viseme_at(300), Viseme::DD);
        assert_eq!(data.viseme_at(449), Viseme::DD);
    }

    #[test]
    fn viseme_at_returns_silent_outside_events() {
        let data = VisemeData {
            events: vec![
                VisemeEvent { time_ms: 100, viseme: Viseme::AA, duration_ms: 50 },
            ],
            total_duration_ms: 200,
        };

        // Before any event
        assert_eq!(data.viseme_at(0), Viseme::Silent);
        // After event ends but before total duration
        assert_eq!(data.viseme_at(150), Viseme::Silent);
        // After total duration
        assert_eq!(data.viseme_at(500), Viseme::Silent);
    }

    #[test]
    fn is_finished_works() {
        let data = VisemeData {
            events: vec![],
            total_duration_ms: 1000,
        };

        assert!(!data.is_finished(0));
        assert!(!data.is_finished(999));
        assert!(data.is_finished(1000));
        assert!(data.is_finished(2000));
    }

    #[test]
    fn empty_data_returns_silent() {
        let data = VisemeData {
            events: vec![],
            total_duration_ms: 0,
        };

        assert_eq!(data.viseme_at(0), Viseme::Silent);
        assert_eq!(data.viseme_at(100), Viseme::Silent);
        assert!(data.is_finished(0));
    }

    #[test]
    fn phoneme_to_viseme_maps_correctly() {
        assert_eq!(phoneme_to_viseme("P"), Viseme::PP);
        assert_eq!(phoneme_to_viseme("B"), Viseme::PP);
        assert_eq!(phoneme_to_viseme("M"), Viseme::PP);
        assert_eq!(phoneme_to_viseme("F"), Viseme::FF);
        assert_eq!(phoneme_to_viseme("V"), Viseme::FF);
        assert_eq!(phoneme_to_viseme("TH"), Viseme::TH);
        assert_eq!(phoneme_to_viseme("DH"), Viseme::TH);
        assert_eq!(phoneme_to_viseme("T"), Viseme::DD);
        assert_eq!(phoneme_to_viseme("D"), Viseme::DD);
        assert_eq!(phoneme_to_viseme("K"), Viseme::KK);
        assert_eq!(phoneme_to_viseme("G"), Viseme::KK);
        assert_eq!(phoneme_to_viseme("NG"), Viseme::KK);
        assert_eq!(phoneme_to_viseme("CH"), Viseme::CH);
        assert_eq!(phoneme_to_viseme("JH"), Viseme::CH);
        assert_eq!(phoneme_to_viseme("SH"), Viseme::CH);
        assert_eq!(phoneme_to_viseme("S"), Viseme::SS);
        assert_eq!(phoneme_to_viseme("Z"), Viseme::SS);
        assert_eq!(phoneme_to_viseme("N"), Viseme::NN);
        assert_eq!(phoneme_to_viseme("R"), Viseme::RR);
        assert_eq!(phoneme_to_viseme("ER"), Viseme::RR);
        assert_eq!(phoneme_to_viseme("AA"), Viseme::AA);
        assert_eq!(phoneme_to_viseme("AE"), Viseme::AA);
        assert_eq!(phoneme_to_viseme("AH"), Viseme::AA);
        assert_eq!(phoneme_to_viseme("EH"), Viseme::EE);
        assert_eq!(phoneme_to_viseme("IY"), Viseme::EE);
        assert_eq!(phoneme_to_viseme("OW"), Viseme::OO);
        assert_eq!(phoneme_to_viseme("UW"), Viseme::OO);
    }

    #[test]
    fn phoneme_to_viseme_strips_stress_digits() {
        // ARPABET phonemes often have stress markers like AA1, EH0
        assert_eq!(phoneme_to_viseme("AA1"), Viseme::AA);
        assert_eq!(phoneme_to_viseme("EH0"), Viseme::EE);
        assert_eq!(phoneme_to_viseme("IY2"), Viseme::EE);
    }

    #[test]
    fn phoneme_to_viseme_unknown_returns_silent() {
        assert_eq!(phoneme_to_viseme("???"), Viseme::Silent);
        assert_eq!(phoneme_to_viseme(""), Viseme::Silent);
        assert_eq!(phoneme_to_viseme("HH"), Viseme::Silent);
    }
}
