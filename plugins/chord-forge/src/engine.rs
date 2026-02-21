use nih_plug::prelude::*;
use rand::Rng;
use std::sync::Arc;

use crate::params::ChordForgeParams;
use crate::theory::{apply_voicing, chord_from_degree, limit_voices};

/// Tracks chord scheduling state and produces MIDI events.
pub struct ChordEngine {
    /// Currently sounding MIDI notes (so we can send NoteOff).
    active_notes: Vec<u8>,
    /// Index of the current chord in the progression.
    current_chord_index: Option<usize>,
    /// Beat position when the current chord's gate started.
    chord_start_beat: f64,
    /// Whether we've already sent NoteOff for the current chord's gate.
    gate_off_sent: bool,
    /// Whether the transport was playing on the last process call.
    was_playing: bool,
    /// Sample rate for timing calculations.
    sample_rate: f32,
}

/// Snapshot of transport state needed by the engine.
pub struct TransportState {
    pub playing: bool,
    pub tempo: f64,
    pub pos_beats: Option<f64>,
}

impl ChordEngine {
    pub fn new() -> Self {
        Self {
            active_notes: Vec::with_capacity(6),
            current_chord_index: None,
            chord_start_beat: 0.0,
            gate_off_sent: false,
            was_playing: false,
            sample_rate: 44100.0,
        }
    }

    pub fn set_sample_rate(&mut self, sr: f32) {
        self.sample_rate = sr;
    }

    pub fn reset(&mut self) {
        self.active_notes.clear();
        self.current_chord_index = None;
        self.chord_start_beat = 0.0;
        self.gate_off_sent = false;
        self.was_playing = false;
    }

    /// Main process function. Called once per buffer.
    ///
    /// Returns a list of NoteEvents to send. The caller is responsible for
    /// sending these via `context.send_event()`.
    pub fn process(
        &mut self,
        num_samples: u32,
        transport: &TransportState,
        params: &Arc<ChordForgeParams>,
    ) -> Vec<NoteEvent<()>> {
        let mut events: Vec<NoteEvent<()>> = Vec::new();

        let playing = transport.playing;
        let tempo = transport.tempo;

        // Handle transport stop: send all notes off
        if !playing && self.was_playing {
            self.collect_all_notes_off(&mut events, 0);
            self.current_chord_index = None;
            self.gate_off_sent = false;
        }
        self.was_playing = playing;

        if !playing {
            return events;
        }

        let pos_beats = match transport.pos_beats {
            Some(b) => b,
            None => return events,
        };

        // Read parameters
        let root = params.root_note.value();
        let scale = params.scale.value();
        let progression = params.progression.value();
        let quality = params.chord_quality.value();
        let extensions = params.extensions.value();
        let voicing = params.voicing.value();
        let inversion = params.inversion.value();
        let chord_rate = params.chord_rate.value();
        let octave = params.octave.value() as u8;
        let velocity_param = params.velocity.value();
        let gate_length = params.gate_length.value();
        let humanize = params.humanize.value();
        let max_voices = params.num_voices.value() as usize;

        let beats_per_chord = chord_rate.beats();
        let degrees = progression.degrees();
        let progression_len = degrees.len();

        // Calculate beat positions at start and end of this buffer
        let seconds_per_beat = 60.0 / tempo;
        let buffer_duration_seconds = num_samples as f64 / self.sample_rate as f64;
        let buffer_duration_beats = buffer_duration_seconds / seconds_per_beat;
        let end_beats = pos_beats + buffer_duration_beats;

        // Determine which chord index is active at the start of the buffer
        let chord_index_at_start =
            ((pos_beats / beats_per_chord).floor() as usize) % progression_len;
        let chord_boundary = (pos_beats / beats_per_chord).floor() * beats_per_chord;

        // Check if we need to trigger a new chord
        let need_new_chord = match self.current_chord_index {
            None => true,
            Some(prev) => prev != chord_index_at_start,
        };

        if need_new_chord {
            // Calculate sample offset for the chord boundary within this buffer
            let offset_beats = (chord_boundary - pos_beats).max(0.0);
            let offset_samples =
                ((offset_beats * seconds_per_beat * self.sample_rate as f64) as u32)
                    .min(num_samples.saturating_sub(1));

            // Send NoteOff for previous chord
            self.collect_all_notes_off(&mut events, offset_samples);

            // Build new chord
            let degree = &degrees[chord_index_at_start];
            let mut notes =
                chord_from_degree(root, scale, degree, quality, extensions, octave);
            notes = apply_voicing(&notes, voicing, inversion);
            notes = limit_voices(&notes, max_voices);

            // Apply humanization to velocity
            let mut rng = rand::thread_rng();
            let vel_base = (velocity_param * 127.0) as u8;

            for &note in &notes {
                let vel = if humanize > 0.0 {
                    let variation = rng.gen_range(-humanize..humanize) * 20.0;
                    (vel_base as f32 + variation).clamp(1.0, 127.0) as u8
                } else {
                    vel_base
                };

                events.push(NoteEvent::NoteOn {
                    timing: offset_samples,
                    voice_id: None,
                    channel: 0,
                    note,
                    velocity: vel as f32 / 127.0,
                });
            }

            self.active_notes = notes;
            self.current_chord_index = Some(chord_index_at_start);
            self.chord_start_beat = chord_boundary;
            self.gate_off_sent = false;
        }

        // Check gate length: send NoteOff when gate expires
        if !self.gate_off_sent && !self.active_notes.is_empty() {
            let gate_end_beat =
                self.chord_start_beat + beats_per_chord * gate_length as f64;

            if end_beats >= gate_end_beat {
                let offset_beats = (gate_end_beat - pos_beats).max(0.0);
                let offset_samples =
                    ((offset_beats * seconds_per_beat * self.sample_rate as f64) as u32)
                        .min(num_samples.saturating_sub(1));

                self.collect_all_notes_off(&mut events, offset_samples);
                self.gate_off_sent = true;
            }
        }

        events
    }

    fn collect_all_notes_off(&mut self, events: &mut Vec<NoteEvent<()>>, timing: u32) {
        for &note in &self.active_notes {
            events.push(NoteEvent::NoteOff {
                timing,
                voice_id: None,
                channel: 0,
                note,
                velocity: 0.0,
            });
        }
        self.active_notes.clear();
    }
}
