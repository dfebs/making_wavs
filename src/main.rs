use making_wavs::wav::wav::Wav;
use making_wavs::wave_form::wave_form::{WaveForm, WaveType};

use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let samples_per_sec = 44100;
    let bits_per_sample = 16;

    let wave_form = WaveForm {
        wave_type: WaveType::Percussion(1.0),
        samples_per_sec,
        bits_per_sample,
    };

    let wav = Wav {
        samples_per_sec,
        bits_per_sample,
        header_chunk_size: 16,
        data: wave_form.generate_bytes(),
    };

    let mut file = File::create("wav_outputs/percussion_attempt2_1_5s.wav")?;

    let bytes = wav.construct_wav_bytes();

    file.write_all(&bytes)
}
