use making_wavs::constants::constants::DATA;
use making_wavs::wav::wav::Wav;
fn main() {
    let wav = Wav {
        samples_per_sec: 8000,
        bits_per_sample: 8,
        header_chunk_size: 16,
        data: Vec::from(DATA),
    };

    let bytes = wav.construct_wav_bytes();
}
