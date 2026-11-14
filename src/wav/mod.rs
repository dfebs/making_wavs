pub mod test_fixtures;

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
        pub bits_per_sample: u16,
        pub data_chunk_size: u32,
        pub block_align: u16,
        pub data: Vec<u8>,
    }

    impl Wav {
        pub fn construct_wav_bytes(&self) -> Vec<u8> {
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

    #[cfg(test)]
    mod tests {
        use super::Wav;
        use crate::constants::constants::DATA;
        use crate::wav::test_fixtures::EXPECTED_WAV_BYTES;
        use std::iter::zip;

        #[test]
        fn constructs_wav_bytes() {
            let expected_bytes = Vec::from(EXPECTED_WAV_BYTES);

            let wav = Wav {
                riff_chunk_size: 8036,
                samples_per_sec: 8000,
                avg_bytes_per_sec: 8000,
                bits_per_sample: 8,
                data_chunk_size: 8000,
                header_chunk_size: 16,
                wave_format_type: 1,
                channels: 1,
                block_align: 1,
                data: Vec::from(DATA),
            };

            let bytes = wav.construct_wav_bytes();

            assert_eq!(bytes.len(), expected_bytes.len());
            let is_equal = zip(bytes, expected_bytes).all(|(a, b)| a == b);

            assert!(is_equal)
        }
    }
}
