use making_wavs::wav::wav::Wav;
use making_wavs::wave_form::wave_form::{WaveForm, WaveType};

use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let samples_per_sec = 44100;
    let bits_per_sample = 16;

    let mut waveform = WaveForm {
        wave_type: WaveType::Silence,
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 8.0,
    };

    let hihat_waveform = WaveForm {
        wave_type: WaveType::HiHatPercussion,
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };

    let kick_waveform = WaveForm {
        wave_type: WaveType::KickPercussion,
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };

    let snare_waveform = WaveForm {
        wave_type: WaveType::SnarePercussion,
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };

    let b5_waveform = WaveForm {
        wave_type: WaveType::Sawtooth(987.7666, 10000.0),
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };

    let c5_waveform = WaveForm {
        wave_type: WaveType::Sawtooth(523.2511, 10000.0),
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };

    let d5_waveform = WaveForm {
        wave_type: WaveType::Sawtooth(587.3295, 10000.0),
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };

    let e5_waveform = WaveForm {
        wave_type: WaveType::Sawtooth(659.2551, 10000.0),
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };

    let g5_waveform = WaveForm {
        wave_type: WaveType::Sawtooth(783.9909, 10000.0),
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };

    let a4_waveform = WaveForm {
        wave_type: WaveType::Sawtooth(440.0, 10000.0),
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };

    waveform.apply_interval(&kick_waveform, 0.0, 7.9, 0.5);
    waveform.apply_interval(&hihat_waveform, 0.25, 7.9, 0.5);

    let mut c_chord_waveform = WaveForm {
        wave_type: WaveType::Sawtooth(523.2511, 10000.0),
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };
    c_chord_waveform.combine(&e5_waveform, 0.0);
    c_chord_waveform.combine(&g5_waveform, 0.0);

    let mut chord_2_waveform = WaveForm {
        wave_type: WaveType::Sawtooth(987.7666, 10000.0),
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };
    chord_2_waveform.combine(&e5_waveform, 0.0);
    chord_2_waveform.combine(&g5_waveform, 0.0);

    let mut chord_3_waveform = WaveForm {
        wave_type: WaveType::Sawtooth(987.7666, 10000.0),
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };
    chord_3_waveform.combine(&d5_waveform, 0.0);
    chord_3_waveform.combine(&g5_waveform, 0.0);

    let mut chord_4_waveform = WaveForm {
        wave_type: WaveType::Sawtooth(440.0, 10000.0),
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };
    chord_4_waveform.combine(&c5_waveform, 0.0);
    chord_4_waveform.combine(&e5_waveform, 0.0);

    waveform.combine(&c_chord_waveform, 0.0);
    waveform.combine(&chord_2_waveform, 2.0);
    waveform.combine(&chord_3_waveform, 4.0);
    waveform.combine(&chord_4_waveform, 6.0);

    let wav = Wav {
        samples_per_sec,
        bits_per_sample,
        header_chunk_size: 16,
        data: waveform.generate_bytes(),
    };

    let mut file = File::create("wav_outputs/wip_track.wav")?;

    let bytes = wav.construct_wav_bytes();

    file.write_all(&bytes)
}
