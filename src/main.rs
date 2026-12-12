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

    waveform.apply_interval(&kick_waveform, 0.0, 3.0, 0.5);
    waveform.apply_interval(&hihat_waveform, 0.25, 2.76, 0.5);

    let wav = Wav {
        samples_per_sec,
        bits_per_sample,
        header_chunk_size: 16,
        data: waveform.generate_bytes(),
    };

    let mut file = File::create("wav_outputs/fast_boots_new_wave.wav")?;

    let bytes = wav.construct_wav_bytes();

    file.write_all(&bytes)
}
