pub mod test_fixtures;

pub mod wav {
    use crate::constants::constants::{
        CHANNELS, CHUNK_MARKER, DATA, DATA_HEADER, RIFF, WAV_HEADER_SIGNATURE, WAVE_FORMAT_TYPE,
    };

    #[derive(Debug)]
    pub struct Wav {
        pub header_chunk_size: u32,
        pub samples_per_sec: u32,
        pub bits_per_sample: u16,
        pub data: Vec<u8>,
    }

    impl Wav {
        pub fn construct_wav_bytes(&self) -> Vec<u8> {
            let mut bytes: Vec<u8> = Vec::new();
            let all_bytes = [
                RIFF.as_bytes(),
                &self.get_riff_chunk_size().to_le_bytes(),
                WAV_HEADER_SIGNATURE.as_bytes(),
                CHUNK_MARKER.as_bytes(),
                &self.header_chunk_size.to_le_bytes(),
                &WAVE_FORMAT_TYPE.to_le_bytes(),
                &CHANNELS.to_le_bytes(),
                &self.samples_per_sec.to_le_bytes(),
                &self.get_avg_bytes_per_sec().to_le_bytes(),
                &self.get_block_align().to_le_bytes(),
                &self.bits_per_sample.to_le_bytes(),
                DATA_HEADER.as_bytes(),
                &self.get_data_chunk_size().to_le_bytes(),
                &DATA,
            ];

            for i in 0..all_bytes.len() {
                let mut item_vec = Vec::from(all_bytes[i]);
                bytes.append(&mut item_vec);
            }

            println!("{:#04X?}", bytes);

            bytes
        }

        fn get_riff_chunk_size(&self) -> u32 {
            (self.data.len() + 36) as u32
        }

        fn get_avg_bytes_per_sec(&self) -> u32 {
            CHANNELS as u32 * self.samples_per_sec * self.bits_per_sample as u32 / 8
        }

        fn get_block_align(&self) -> u16 {
            CHANNELS * self.bits_per_sample / 8
        }

        fn get_data_chunk_size(&self) -> u32 {
            self.data.len() as u32
        }
    }

    #[cfg(test)]
    mod tests {
        use super::Wav;
        use crate::constants::constants::DATA;
        use crate::wav::test_fixtures::EXPECTED_WAV_BYTES;
        use std::iter::zip;

        fn create_generic_wav() -> Wav {
            Wav {
                samples_per_sec: 8000,
                bits_per_sample: 8,
                header_chunk_size: 16,
                data: Vec::from(DATA),
            }
        }

        #[test]
        fn gets_riff_chunk_size() {
            let wav = create_generic_wav();
            assert_eq!(wav.get_riff_chunk_size(), 8036);
        }

        #[test]
        fn gets_avg_bytes_per_sec() {
            let wav = create_generic_wav();
            assert_eq!(wav.get_avg_bytes_per_sec(), 8000)
        }

        #[test]
        fn gets_block_align() {
            let wav = create_generic_wav();
            assert_eq!(wav.get_block_align(), 1)
        }

        #[test]
        fn gets_data_chunk_size() {
            let wav = create_generic_wav();
            assert_eq!(wav.get_data_chunk_size(), 8000)
        }

        #[test]
        fn constructs_wav_bytes() {
            let expected_bytes = Vec::from(EXPECTED_WAV_BYTES);

            let wav = create_generic_wav();

            let bytes = wav.construct_wav_bytes();

            assert_eq!(bytes.len(), expected_bytes.len());
            let is_equal = zip(bytes.clone(), expected_bytes.clone()).all(|(a, b)| a == b);

            assert!(is_equal)
        }
    }
}
