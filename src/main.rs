use making_wavs::wav::wav::Wav;
use making_wavs::wave_form::wave_form::{WaveForm, WaveType};

use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let wave_form = WaveForm {
        wave_type: WaveType::Noise,
    };

    let wav = Wav {
        samples_per_sec: 8000,
        bits_per_sample: 8,
        header_chunk_size: 16,
        data: wave_form.generate_bytes(),
    };

    let mut file = File::create("custom_noise.wav")?;

    let bytes = wav.construct_wav_bytes();

    file.write_all(&bytes);
    println!("The wav was created");
    Ok(())
}
