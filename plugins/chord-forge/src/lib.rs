use nih_plug::prelude::*;
use std::sync::Arc;

mod engine;
mod params;
mod theory;

use engine::{ChordEngine, TransportState};
use params::ChordForgeParams;

pub struct ChordForge {
    params: Arc<ChordForgeParams>,
    engine: ChordEngine,
}

impl Default for ChordForge {
    fn default() -> Self {
        Self {
            params: Arc::new(ChordForgeParams::default()),
            engine: ChordEngine::new(),
        }
    }
}

impl Plugin for ChordForge {
    const NAME: &'static str = "Chord Forge";
    const VENDOR: &'static str = "Claude Studio";
    const URL: &'static str = "https://github.com/alexander-matthew/claude-studio";
    const EMAIL: &'static str = "";

    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    // MIDI generator: no audio I/O, only MIDI output
    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[];

    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const MIDI_OUTPUT: MidiConfig = MidiConfig::Basic;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.engine.set_sample_rate(buffer_config.sample_rate);
        true
    }

    fn reset(&mut self) {
        self.engine.reset();
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        // Snapshot transport state to avoid borrow conflict with context
        let transport_ref = context.transport();
        let transport = TransportState {
            playing: transport_ref.playing,
            tempo: transport_ref.tempo.unwrap_or(120.0),
            pos_beats: transport_ref.pos_beats(),
        };
        let num_samples = buffer.samples() as u32;

        let events = self.engine.process(num_samples, &transport, &self.params);
        for event in events {
            context.send_event(event);
        }

        ProcessStatus::Normal
    }
}

impl ClapPlugin for ChordForge {
    const CLAP_ID: &'static str = "com.claude-studio.chord-forge";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Algorithmic chord progression generator");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::NoteEffect,
        ClapFeature::Utility,
    ];
}

impl Vst3Plugin for ChordForge {
    const VST3_CLASS_ID: [u8; 16] = *b"ChrdFrgClStu0001";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[
        Vst3SubCategory::Instrument,
        Vst3SubCategory::Generator,
    ];
}

nih_export_clap!(ChordForge);
nih_export_vst3!(ChordForge);
