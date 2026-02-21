use nih_plug::prelude::*;

use crate::theory::{
    ChordQuality, ChordRate, Extensions, Inversion, Note, ProgressionPattern, Scale, Voicing,
};

#[derive(Params)]
pub struct ChordForgeParams {
    #[id = "root"]
    pub root_note: EnumParam<Note>,

    #[id = "scale"]
    pub scale: EnumParam<Scale>,

    #[id = "prog"]
    pub progression: EnumParam<ProgressionPattern>,

    #[id = "quality"]
    pub chord_quality: EnumParam<ChordQuality>,

    #[id = "ext"]
    pub extensions: EnumParam<Extensions>,

    #[id = "voicing"]
    pub voicing: EnumParam<Voicing>,

    #[id = "inv"]
    pub inversion: EnumParam<Inversion>,

    #[id = "rate"]
    pub chord_rate: EnumParam<ChordRate>,

    #[id = "oct"]
    pub octave: IntParam,

    #[id = "vel"]
    pub velocity: FloatParam,

    #[id = "gate"]
    pub gate_length: FloatParam,

    #[id = "hum"]
    pub humanize: FloatParam,

    #[id = "voices"]
    pub num_voices: IntParam,
}

impl Default for ChordForgeParams {
    fn default() -> Self {
        Self {
            root_note: EnumParam::new("Root Note", Note::C),
            scale: EnumParam::new("Scale", Scale::Major),
            progression: EnumParam::new("Progression", ProgressionPattern::OneFiveSixFour),
            chord_quality: EnumParam::new("Chord Quality", ChordQuality::Auto),
            extensions: EnumParam::new("Extensions", Extensions::Triads),
            voicing: EnumParam::new("Voicing", Voicing::Close),
            inversion: EnumParam::new("Inversion", Inversion::Root),
            chord_rate: EnumParam::new("Chord Rate", ChordRate::WholeBar),
            octave: IntParam::new("Octave", 4, IntRange::Linear { min: 1, max: 7 }),
            velocity: FloatParam::new(
                "Velocity",
                0.8,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_percentage(0))
            .with_string_to_value(formatters::s2v_f32_percentage()),
            gate_length: FloatParam::new(
                "Gate Length",
                0.9,
                FloatRange::Linear { min: 0.01, max: 1.0 },
            )
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_percentage(0))
            .with_string_to_value(formatters::s2v_f32_percentage()),
            humanize: FloatParam::new(
                "Humanize",
                0.0,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            )
            .with_unit(" %")
            .with_value_to_string(formatters::v2s_f32_percentage(0))
            .with_string_to_value(formatters::s2v_f32_percentage()),
            num_voices: IntParam::new("Voices", 4, IntRange::Linear { min: 1, max: 6 }),
        }
    }
}
