use making_wavs::constants::constants::DATA;
use making_wavs::wav::wav::Wav;

use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let wav = Wav {
        samples_per_sec: 8000,
        bits_per_sample: 8,
        header_chunk_size: 16,
        data: Vec::from(DATA),
    };

    let mut file = File::create("custom_sine.wav")?;

    let bytes = wav.construct_wav_bytes();

    file.write_all(&bytes);
    Ok(())
}
