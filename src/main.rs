use making_wavs::constants::constants::DATA;
use making_wavs::wav::wav::Wav;
fn main() {
    let wav = Wav {
        riff_chunk_size: 8036,
        samples_per_sec: 8000,
        avg_bytes_per_sec: 8000,
        bits_per_sample: 8,
        data_chunk_size: 8000,
        header_chunk_size: 16,
        wave_format_type: 1,
        channels: 1,
        data: Vec::from(DATA),
    };

    // println!("{:?}", wav);
    wav.construct_file("sound.wav");
}
