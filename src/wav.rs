pub mod wav {
    use crate::constants::constants::{CHUNK_MARKER, DATA_HEADER, RIFF, WAV_HEADER_SIGNATURE};

    #[derive(Debug)]
    pub struct Wav {
        pub riff_chunk_size: u32,
        pub header_chunk_size: u32,
        pub wave_format_type: u16,
        pub channels: u16,
        pub samples_per_sec: u32,
        pub avg_bytes_per_sec: u32,
        pub bits_per_sample: u32,
        pub data_chunk_size: u32,
        pub data: Vec<u8>,
    }

    impl Wav {
        pub fn construct_file(&self, file_name: &str) -> Vec<u8> {
            // We want this to create a file with file_name
            // We want to return a list of bytes, which can be
            // used to create a file with those bytes.
            let mut bytes: Vec<u8> = Vec::new();

            let mut riff_str = Vec::from(RIFF.as_bytes());
            bytes.append(&mut riff_str);
            println!("{:?}", bytes);
            bytes

            // self.avg_bytes_per_sec.to_le_bytes()
        }
    }
}
// #[derive(Default)]
