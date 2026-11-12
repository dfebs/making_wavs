#[derive(Default)]
struct Wav {
    pub riff_chunk_size: u32,
    #[default(16)]
    pub header_chunk_size: u32,

    #[default(1)]
    pub wave_format_type: u16,
    pub samples_per_sec: u32,
    pub avg_bytes_per_sec: u32,
    pub bits_per_sample: u32,
    pub data_chunk_size: u32,
}
