pub mod wav {
    use crate::constants::constants::{
        CHUNK_MARKER, DATA, DATA_HEADER, RIFF, WAV_HEADER_SIGNATURE,
    };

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
        pub block_align: u16,
        pub data: Vec<u8>,
    }

    impl Wav {
        pub fn construct_wav_bytes(&self, file_name: &str) -> Vec<u8> {
            let mut bytes: Vec<u8> = Vec::new();
            let all_bytes = [
                RIFF.as_bytes(),
                &self.riff_chunk_size.to_le_bytes(),
                WAV_HEADER_SIGNATURE.as_bytes(),
                CHUNK_MARKER.as_bytes(),
                &self.header_chunk_size.to_le_bytes(),
                &self.wave_format_type.to_le_bytes(),
                &self.channels.to_le_bytes(),
                &self.samples_per_sec.to_le_bytes(),
                &self.avg_bytes_per_sec.to_le_bytes(),
                &self.block_align.to_le_bytes(),
                &self.bits_per_sample.to_le_bytes(),
                DATA_HEADER.as_bytes(),
                &self.data_chunk_size.to_le_bytes(),
                &DATA,
            ];

            for i in 0..all_bytes.len() {
                let mut item_vec = Vec::from(all_bytes[i]);
                bytes.append(&mut item_vec);
            }

            println!("{:#04X?}", bytes);

            bytes
        }
    }
}
