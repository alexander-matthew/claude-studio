use nih_plug::prelude::Enum;

/// MIDI note numbers: C=0, C#=1, ..., B=11
#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum Note {
    C,
    #[name = "C#"]
    Cs,
    D,
    #[name = "D#"]
    Ds,
    E,
    F,
    #[name = "F#"]
    Fs,
    G,
    #[name = "G#"]
    Gs,
    A,
    #[name = "A#"]
    As,
    B,
}

impl Note {
    pub fn semitone(self) -> u8 {
        self as u8
    }

    /// MIDI note number for this note at a given octave (octave 4 = middle C = 60).
    pub fn midi(self, octave: u8) -> u8 {
        (octave + 1) * 12 + self.semitone()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum Scale {
    Major,
    #[name = "Natural Minor"]
    NaturalMinor,
    #[name = "Harmonic Minor"]
    HarmonicMinor,
    #[name = "Melodic Minor"]
    MelodicMinor,
    Dorian,
    Phrygian,
    Lydian,
    Mixolydian,
    Locrian,
    #[name = "Whole Tone"]
    WholeTone,
    Diminished,
    Blues,
    Pentatonic,
    #[name = "Minor Pentatonic"]
    MinorPentatonic,
}

impl Scale {
    /// Intervals (in semitones from root) that define this scale.
    pub fn intervals(self) -> &'static [u8] {
        match self {
            Scale::Major => &[0, 2, 4, 5, 7, 9, 11],
            Scale::NaturalMinor => &[0, 2, 3, 5, 7, 8, 10],
            Scale::HarmonicMinor => &[0, 2, 3, 5, 7, 8, 11],
            Scale::MelodicMinor => &[0, 2, 3, 5, 7, 9, 11],
            Scale::Dorian => &[0, 2, 3, 5, 7, 9, 10],
            Scale::Phrygian => &[0, 1, 3, 5, 7, 8, 10],
            Scale::Lydian => &[0, 2, 4, 6, 7, 9, 11],
            Scale::Mixolydian => &[0, 2, 4, 5, 7, 9, 10],
            Scale::Locrian => &[0, 1, 3, 5, 6, 8, 10],
            Scale::WholeTone => &[0, 2, 4, 6, 8, 10],
            Scale::Diminished => &[0, 2, 3, 5, 6, 8, 9, 11],
            Scale::Blues => &[0, 3, 5, 6, 7, 10],
            Scale::Pentatonic => &[0, 2, 4, 7, 9],
            Scale::MinorPentatonic => &[0, 3, 5, 7, 10],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum ChordQuality {
    Auto,
    Major,
    Minor,
    Diminished,
    Augmented,
    Dom7,
    Maj7,
    Min7,
    MinMaj7,
    Dim7,
    HalfDim7,
    Aug7,
    Add9,
    Maj9,
    Min9,
    Dom9,
    Sus2,
    Sus4,
}

impl ChordQuality {
    /// Intervals from root for the given chord quality.
    fn intervals(self) -> &'static [u8] {
        match self {
            ChordQuality::Auto => &[0, 4, 7], // placeholder, overridden by scale logic
            ChordQuality::Major => &[0, 4, 7],
            ChordQuality::Minor => &[0, 3, 7],
            ChordQuality::Diminished => &[0, 3, 6],
            ChordQuality::Augmented => &[0, 4, 8],
            ChordQuality::Dom7 => &[0, 4, 7, 10],
            ChordQuality::Maj7 => &[0, 4, 7, 11],
            ChordQuality::Min7 => &[0, 3, 7, 10],
            ChordQuality::MinMaj7 => &[0, 3, 7, 11],
            ChordQuality::Dim7 => &[0, 3, 6, 9],
            ChordQuality::HalfDim7 => &[0, 3, 6, 10],
            ChordQuality::Aug7 => &[0, 4, 8, 10],
            ChordQuality::Add9 => &[0, 4, 7, 14],
            ChordQuality::Maj9 => &[0, 4, 7, 11, 14],
            ChordQuality::Min9 => &[0, 3, 7, 10, 14],
            ChordQuality::Dom9 => &[0, 4, 7, 10, 14],
            ChordQuality::Sus2 => &[0, 2, 7],
            ChordQuality::Sus4 => &[0, 5, 7],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum Extensions {
    Triads,
    #[name = "7ths"]
    Sevenths,
    #[name = "9ths"]
    Ninths,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum Voicing {
    Close,
    Open,
    Drop2,
    Drop3,
    Spread,
    Shell,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum Inversion {
    Root,
    First,
    Second,
    Third,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum ChordRate {
    #[name = "1 Bar"]
    WholeBar,
    #[name = "1/2"]
    Half,
    #[name = "1/4"]
    Quarter,
    #[name = "1/8"]
    Eighth,
}

impl ChordRate {
    /// Number of beats per chord change (assuming 4/4 time).
    pub fn beats(self) -> f64 {
        match self {
            ChordRate::WholeBar => 4.0,
            ChordRate::Half => 2.0,
            ChordRate::Quarter => 1.0,
            ChordRate::Eighth => 0.5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum ProgressionPattern {
    #[name = "I-IV-V-I"]
    OneForFiveOne,
    #[name = "I-V-vi-IV"]
    OneFiveSixFour,
    #[name = "ii-V-I"]
    TwoFiveOne,
    #[name = "I-vi-ii-V"]
    OneSixTwoFive,
    #[name = "vi-IV-I-V"]
    SixFourOneFive,
    #[name = "I-IV-vi-V"]
    OneFourSixFive,
    #[name = "iii-vi-ii-V"]
    ThreeSixTwoFive,
    #[name = "I-bVII-IV-I"]
    OneFlatSevenFourOne,
    #[name = "12-Bar Blues"]
    TwelveBarBlues,
}

/// Scale degree with optional alteration (for borrowed chords like bVII).
#[derive(Debug, Clone, Copy)]
pub struct Degree {
    /// 0-based scale degree index (0 = I, 1 = II, ..., 6 = VII).
    pub index: u8,
    /// Semitone offset from natural scale degree (-1 = flat, +1 = sharp).
    pub alteration: i8,
}

impl Degree {
    pub const fn natural(index: u8) -> Self {
        Self {
            index,
            alteration: 0,
        }
    }

    pub const fn flat(index: u8) -> Self {
        Self {
            index,
            alteration: -1,
        }
    }
}

impl ProgressionPattern {
    pub fn degrees(self) -> &'static [Degree] {
        const I: Degree = Degree::natural(0);
        const II: Degree = Degree::natural(1);
        const III: Degree = Degree::natural(2);
        const IV: Degree = Degree::natural(3);
        const V: Degree = Degree::natural(4);
        const VI: Degree = Degree::natural(5);
        const BVII: Degree = Degree::flat(6);

        match self {
            ProgressionPattern::OneForFiveOne => {
                const P: &[Degree] = &[I, IV, V, I];
                P
            }
            ProgressionPattern::OneFiveSixFour => {
                const P: &[Degree] = &[I, V, VI, IV];
                P
            }
            ProgressionPattern::TwoFiveOne => {
                const P: &[Degree] = &[II, V, I, I];
                P
            }
            ProgressionPattern::OneSixTwoFive => {
                const P: &[Degree] = &[I, VI, II, V];
                P
            }
            ProgressionPattern::SixFourOneFive => {
                const P: &[Degree] = &[VI, IV, I, V];
                P
            }
            ProgressionPattern::OneFourSixFive => {
                const P: &[Degree] = &[I, IV, VI, V];
                P
            }
            ProgressionPattern::ThreeSixTwoFive => {
                const P: &[Degree] = &[III, VI, II, V];
                P
            }
            ProgressionPattern::OneFlatSevenFourOne => {
                const P: &[Degree] = &[I, BVII, IV, I];
                P
            }
            ProgressionPattern::TwelveBarBlues => {
                const P: &[Degree] = &[I, I, I, I, IV, IV, I, I, V, IV, I, V];
                P
            }
        }
    }
}

/// Return absolute MIDI note numbers for a scale starting at a given root + octave.
pub fn scale_degrees(root: Note, scale: Scale, octave: u8) -> Vec<u8> {
    let base = root.midi(octave);
    scale.intervals().iter().map(|&i| base + i).collect()
}

/// Build chord tones from a scale degree.
///
/// When `quality` is `Auto`, the chord quality is derived from the scale (diatonic triads).
/// Otherwise the explicit quality is used.
pub fn chord_from_degree(
    root: Note,
    scale: Scale,
    degree: &Degree,
    quality: ChordQuality,
    extensions: Extensions,
    octave: u8,
) -> Vec<u8> {
    let scale_intervals = scale.intervals();
    let base_midi = root.midi(octave);

    // Compute chord root MIDI note from the degree
    let chord_root = if (degree.index as usize) < scale_intervals.len() {
        let natural = base_midi + scale_intervals[degree.index as usize];
        (natural as i16 + degree.alteration as i16).clamp(0, 127) as u8
    } else {
        // Fallback: wrap degree into scale
        let idx = degree.index as usize % scale_intervals.len();
        let natural = base_midi + scale_intervals[idx];
        (natural as i16 + degree.alteration as i16).clamp(0, 127) as u8
    };

    if quality != ChordQuality::Auto {
        // Explicit quality: use fixed intervals from chord root
        return quality
            .intervals()
            .iter()
            .map(|&i| chord_root + i)
            .filter(|&n| n <= 127)
            .collect();
    }

    // Auto: build diatonic chord by stacking thirds within the scale
    let num_tones = match extensions {
        Extensions::Triads => 3,
        Extensions::Sevenths => 4,
        Extensions::Ninths => 5,
    };

    // Build a three-octave scale from the key root to allow stacking beyond one octave
    let mut full_scale: Vec<u8> = Vec::with_capacity(scale_intervals.len() * 3);
    for octave_offset in 0..3u8 {
        for &iv in scale_intervals {
            let note = base_midi + iv + octave_offset * 12;
            if note <= 127 {
                full_scale.push(note);
            }
        }
    }

    // Find the chord root in the full scale
    let start_idx = full_scale
        .iter()
        .position(|&n| n == chord_root)
        .unwrap_or(0);

    // Stack diatonic thirds (every other scale degree)
    let mut notes = Vec::with_capacity(num_tones);
    for i in 0..num_tones {
        let idx = start_idx + i * 2; // skip every other note = stacking thirds
        if idx < full_scale.len() {
            let note = full_scale[idx];
            if note <= 127 {
                notes.push(note);
            }
        }
    }

    // Fallback: if we got nothing (shouldn't happen), just return root
    if notes.is_empty() {
        notes.push(chord_root);
    }

    notes
}

/// Apply a voicing transformation to a set of chord tones.
pub fn apply_voicing(notes: &[u8], voicing: Voicing, inversion: Inversion) -> Vec<u8> {
    if notes.is_empty() {
        return Vec::new();
    }

    let mut result: Vec<u8> = notes.to_vec();

    // Apply inversion first: rotate notes up by moving bottom notes up an octave
    let inv_count = match inversion {
        Inversion::Root => 0,
        Inversion::First => 1,
        Inversion::Second => 2.min(result.len()),
        Inversion::Third => 3.min(result.len()),
    };

    for _ in 0..inv_count {
        if !result.is_empty() {
            let lowest = result.remove(0);
            let raised = lowest + 12;
            if raised <= 127 {
                result.push(raised);
            } else {
                result.push(lowest); // can't go higher, put it back
            }
        }
    }

    result.sort();

    // Apply voicing
    match voicing {
        Voicing::Close => {
            // Already in close position after sort
        }
        Voicing::Open => {
            // Move every other voice up an octave (starting from the second)
            for i in (1..result.len()).step_by(2) {
                if result[i] + 12 <= 127 {
                    result[i] += 12;
                }
            }
            result.sort();
        }
        Voicing::Drop2 => {
            // Drop the second-from-top voice down an octave
            if result.len() >= 2 {
                let idx = result.len() - 2;
                if result[idx] >= 12 {
                    result[idx] -= 12;
                }
                result.sort();
            }
        }
        Voicing::Drop3 => {
            // Drop the third-from-top voice down an octave
            if result.len() >= 3 {
                let idx = result.len() - 3;
                if result[idx] >= 12 {
                    result[idx] -= 12;
                }
                result.sort();
            }
        }
        Voicing::Spread => {
            // Spread voices across octaves
            if result.len() > 1 {
                for i in 1..result.len() {
                    let shift = (i as u8) * 12;
                    if result[i] + shift <= 127 {
                        result[i] += shift;
                    }
                }
                result.sort();
            }
        }
        Voicing::Shell => {
            // Shell voicing: keep root, 3rd, and 7th only
            if result.len() >= 3 {
                let root = result[0];
                let third = result[1]; // already the 3rd after close voicing
                let seventh = *result.last().unwrap();
                result = vec![root, third, seventh];
            }
        }
    }

    result
}

/// Limit the number of voices in a chord.
pub fn limit_voices(notes: &[u8], max_voices: usize) -> Vec<u8> {
    if notes.len() <= max_voices {
        notes.to_vec()
    } else {
        notes[..max_voices].to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_note_midi() {
        assert_eq!(Note::C.midi(4), 60); // Middle C
        assert_eq!(Note::A.midi(4), 69); // A440
        assert_eq!(Note::C.midi(0), 12);
    }

    #[test]
    fn test_major_scale_intervals() {
        assert_eq!(Scale::Major.intervals(), &[0, 2, 4, 5, 7, 9, 11]);
    }

    #[test]
    fn test_scale_degrees_c_major() {
        let notes = scale_degrees(Note::C, Scale::Major, 4);
        assert_eq!(notes, vec![60, 62, 64, 65, 67, 69, 71]);
    }

    #[test]
    fn test_scale_degrees_a_minor() {
        let notes = scale_degrees(Note::A, Scale::NaturalMinor, 4);
        // A=69, B=71, C=72, D=74, E=76, F=77, G=79
        assert_eq!(notes, vec![69, 71, 72, 74, 76, 77, 79]);
    }

    #[test]
    fn test_chord_from_degree_c_major_triad_auto() {
        let degree = Degree::natural(0); // I chord
        let notes = chord_from_degree(
            Note::C,
            Scale::Major,
            &degree,
            ChordQuality::Auto,
            Extensions::Triads,
            4,
        );
        // C major triad: C(60), E(64), G(67)
        assert_eq!(notes, vec![60, 64, 67]);
    }

    #[test]
    fn test_chord_from_degree_auto_minor() {
        let degree = Degree::natural(1); // ii chord in C major
        let notes = chord_from_degree(
            Note::C,
            Scale::Major,
            &degree,
            ChordQuality::Auto,
            Extensions::Triads,
            4,
        );
        // D minor triad: D(62), F(65), A(69)
        assert_eq!(notes, vec![62, 65, 69]);
    }

    #[test]
    fn test_chord_from_degree_auto_seventh() {
        let degree = Degree::natural(0); // I chord with 7th
        let notes = chord_from_degree(
            Note::C,
            Scale::Major,
            &degree,
            ChordQuality::Auto,
            Extensions::Sevenths,
            4,
        );
        // Cmaj7: C(60), E(64), G(67), B(71)
        assert_eq!(notes, vec![60, 64, 67, 71]);
    }

    #[test]
    fn test_chord_explicit_quality() {
        let degree = Degree::natural(0);
        let notes = chord_from_degree(
            Note::C,
            Scale::Major,
            &degree,
            ChordQuality::Min7,
            Extensions::Triads, // ignored for explicit quality
            4,
        );
        // Cm7: C(60), Eb(63), G(67), Bb(70)
        assert_eq!(notes, vec![60, 63, 67, 70]);
    }

    #[test]
    fn test_apply_voicing_close() {
        let notes = vec![60, 64, 67];
        let result = apply_voicing(&notes, Voicing::Close, Inversion::Root);
        assert_eq!(result, vec![60, 64, 67]);
    }

    #[test]
    fn test_apply_voicing_first_inversion() {
        let notes = vec![60, 64, 67];
        let result = apply_voicing(&notes, Voicing::Close, Inversion::First);
        // E(64), G(67), C(72)
        assert_eq!(result, vec![64, 67, 72]);
    }

    #[test]
    fn test_apply_voicing_drop2() {
        let notes = vec![60, 64, 67, 71]; // Cmaj7 close
        let result = apply_voicing(&notes, Voicing::Drop2, Inversion::Root);
        // Drop the second from top (67) down an octave -> 55
        assert_eq!(result, vec![55, 60, 64, 71]);
    }

    #[test]
    fn test_limit_voices() {
        let notes = vec![60, 64, 67, 71, 74];
        assert_eq!(limit_voices(&notes, 3), vec![60, 64, 67]);
        assert_eq!(limit_voices(&notes, 6), vec![60, 64, 67, 71, 74]);
    }

    #[test]
    fn test_progression_pattern_degrees() {
        let degrees = ProgressionPattern::OneFiveSixFour.degrees();
        assert_eq!(degrees.len(), 4);
        assert_eq!(degrees[0].index, 0); // I
        assert_eq!(degrees[1].index, 4); // V
        assert_eq!(degrees[2].index, 5); // vi
        assert_eq!(degrees[3].index, 3); // IV
    }

    #[test]
    fn test_twelve_bar_blues() {
        let degrees = ProgressionPattern::TwelveBarBlues.degrees();
        assert_eq!(degrees.len(), 12);
    }

    #[test]
    fn test_flat_degree() {
        let degree = Degree::flat(6); // bVII
        let notes = chord_from_degree(
            Note::C,
            Scale::Major,
            &degree,
            ChordQuality::Major,
            Extensions::Triads,
            4,
        );
        // bVII in C major: Bb(70), D(74), F(77)
        assert_eq!(notes, vec![70, 74, 77]);
    }

    #[test]
    fn test_chord_rate_beats() {
        assert_eq!(ChordRate::WholeBar.beats(), 4.0);
        assert_eq!(ChordRate::Half.beats(), 2.0);
        assert_eq!(ChordRate::Quarter.beats(), 1.0);
        assert_eq!(ChordRate::Eighth.beats(), 0.5);
    }

    #[test]
    fn test_shell_voicing() {
        let notes = vec![60, 64, 67, 71]; // Cmaj7
        let result = apply_voicing(&notes, Voicing::Shell, Inversion::Root);
        // Shell keeps root, 3rd, 7th -> C(60), E(64), B(71)
        assert_eq!(result, vec![60, 64, 71]);
    }
}
