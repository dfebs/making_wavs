use making_wavs::wav::wav::Wav;
use making_wavs::wave_form::wave_form::{WaveForm, WaveType};

use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut waveform = WaveForm {
        wave_type: WaveType::Silence,
        total_time_seconds: 8.0,
    };

    let hihat_waveform = WaveForm {
        wave_type: WaveType::HiHatPercussion,
        total_time_seconds: 1.0,
    };

    let kick_waveform = WaveForm {
        wave_type: WaveType::KickPercussion,
        total_time_seconds: 1.0,
    };

    waveform.apply_interval(&kick_waveform, 0.0, 7.9, 0.5);
    waveform.apply_interval(&hihat_waveform, 0.25, 7.9, 0.5);

    waveform.combine(
        &mut WaveForm::from_chord(Vec::from(["a4", "c5", "e5"]), 1.0, 10000.0),
        0.0,
    );

    waveform.combine(
        &mut WaveForm::from_chord(Vec::from(["c5", "e5", "g5"]), 1.0, 10000.0),
        2.0,
    );

    waveform.combine(
        &mut WaveForm::from_chord(Vec::from(["b5", "e5", "g5"]), 1.0, 10000.0),
        4.0,
    );

    waveform.combine(
        &mut WaveForm::from_chord(Vec::from(["b5", "d5", "g5"]), 1.0, 10000.0),
        6.0,
    );

    let wav = Wav {
        header_chunk_size: 16,
        data: waveform.generate_bytes(),
    };

    let mut file = File::create("wav_outputs/wip_song_final_day.wav")?;

    let bytes = wav.construct_wav_bytes();

    file.write_all(&bytes)
}
