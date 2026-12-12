use making_wavs::wav::wav::Wav;
use making_wavs::wave_form::wave_form::{WaveForm, WaveType};

use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let samples_per_sec = 44100;
    let bits_per_sample = 16;

    let waveform_1 = WaveForm {
        wave_type: WaveType::HiHatPercussion,
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };

    let waveform_2 = WaveForm {
        wave_type: WaveType::SnarePercussion,
        samples_per_sec,
        bits_per_sample,
        total_time_seconds: 1.0,
    };

    let combined_wave_form = waveform_1.combine(waveform_2, 0.0);

    let wav = Wav {
        samples_per_sec,
        bits_per_sample,
        header_chunk_size: 16,
        data: combined_wave_form.generate_bytes(),
    };

    let mut file = File::create("wav_outputs/combined_hihat_snare.wav")?;

    let bytes = wav.construct_wav_bytes();

    file.write_all(&bytes)
}
