use making_wavs::wav::wav::Wav;
use making_wavs::wave_form::wave_form::{WaveForm, WaveType};

use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let samples_per_sec = 44100;
    let bits_per_sample = 16;

    let silence_waveform = WaveForm {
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

    let combined_wave_form = silence_waveform.combine(&kick_waveform, 0.0);
    let combined_wave_form = combined_wave_form.combine(&hihat_waveform, 0.25);
    let combined_wave_form = combined_wave_form.combine(&kick_waveform, 0.5);
    let combined_wave_form = combined_wave_form.combine(&hihat_waveform, 0.75);
    let combined_wave_form = combined_wave_form.combine(&kick_waveform, 1.0);
    let combined_wave_form = combined_wave_form.combine(&hihat_waveform, 1.25);
    let combined_wave_form = combined_wave_form.combine(&kick_waveform, 1.5);
    let combined_wave_form = combined_wave_form.combine(&hihat_waveform, 1.75);
    let combined_wave_form = combined_wave_form.combine(&kick_waveform, 2.0);
    let combined_wave_form = combined_wave_form.combine(&hihat_waveform, 2.25);
    let combined_wave_form = combined_wave_form.combine(&kick_waveform, 2.5);
    let combined_wave_form = combined_wave_form.combine(&hihat_waveform, 2.75);
    let combined_wave_form = combined_wave_form.combine(&kick_waveform, 3.0);

    let wav = Wav {
        samples_per_sec,
        bits_per_sample,
        header_chunk_size: 16,
        data: combined_wave_form.generate_bytes(),
    };

    let mut file = File::create("wav_outputs/fast_boots.wav")?;

    let bytes = wav.construct_wav_bytes();

    file.write_all(&bytes)
}
