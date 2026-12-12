pub mod wave_form {
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};
    use std::f64::consts::PI;

    pub enum WaveType {
        Noise,
        HiHatPercussion,
        KickPercussion,
        SnarePercussion,
        Silence,
        // Use frequency, amplitude, total time in seconds
        Sine(f32, f32),
        Square(f32, f32),
        Triangle(f32, f32),
        Sawtooth(f32, f32),
        Custom(Vec<u8>),
    }

    pub struct WaveForm {
        pub wave_type: WaveType,
        pub samples_per_sec: u32,
        pub bits_per_sample: u16,
        pub total_time_seconds: f32,
    }

    pub fn sgn(value: i16) -> i16 {
        match value {
            ..0 => -1,
            0 => 0,
            0.. => 1,
        }
    }

    pub fn convert_bytes_to_samples(bytes: &[u8]) -> Vec<i16> {
        bytes
            .chunks_exact(2)
            .into_iter()
            .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
            .collect()
    }
    pub fn convert_samples_to_bytes(samples: &[i16]) -> Vec<u8> {
        let mut output: Vec<u8> = Vec::new();

        for i in 0..samples.len() {
            let mut byte_pair: Vec<u8> =
                Vec::from(i16::to_le_bytes(samples[i]));
            output.append(&mut byte_pair);
        }

        output
    }

    impl WaveForm {
        pub fn combine(
            &self,
            waveform: &WaveForm,
            point_in_time: f32,
        ) -> WaveForm {
            // TODO make sure the instance that's calling combine
            // is longer or equal in time to the receiver
            let waveform_bytes = waveform.generate_bytes();
            let waveform_samples = convert_bytes_to_samples(&waveform_bytes);

            let intersector =
                (point_in_time * self.samples_per_sec as f32) as usize;
            let mut waveform_index = 0;

            let self_bytes = self.generate_bytes();
            let self_samples = convert_bytes_to_samples(&self_bytes);

            let mut output_samples: Vec<i16> = Vec::new();

            for i in 0..self_samples.len() {
                if i >= intersector && i < waveform_samples.len() + intersector
                {
                    output_samples.push(
                        waveform_samples[waveform_index]
                            .saturating_add(self_samples[i]),
                    );

                    waveform_index += 1;
                } else {
                    output_samples.push(self_samples[i])
                }
            }

            let output_waveform_bytes =
                convert_samples_to_bytes(&output_samples);

            WaveForm {
                wave_type: WaveType::Custom(output_waveform_bytes),
                samples_per_sec: 44100,
                bits_per_sample: 16,
                total_time_seconds: self.total_time_seconds,
            }
        }

        pub fn generate_bytes(&self) -> Vec<u8> {
            let generated_bytes: Vec<u8> = match self.wave_type {
                WaveType::Custom(ref bytes) => bytes.clone(),

                WaveType::Sine(frequency, amplitude) => self
                    .generate_sine_bytes(
                        frequency,
                        amplitude,
                        self.total_time_seconds,
                    ),

                WaveType::Square(frequency, amplitude) => self
                    .generate_square_bytes(
                        frequency,
                        amplitude,
                        self.total_time_seconds,
                    ),

                WaveType::Triangle(frequency, amplitude) => self
                    .generate_triangle_bytes(
                        frequency,
                        amplitude,
                        self.total_time_seconds,
                    ),

                WaveType::Sawtooth(frequency, amplitude) => self
                    .generate_sawtooth_bytes(
                        frequency,
                        amplitude,
                        self.total_time_seconds,
                    ),

                WaveType::Noise => {
                    self.generate_noise_bytes(self.total_time_seconds)
                }

                WaveType::Silence => self.generate_silence_bytes(),

                WaveType::HiHatPercussion => {
                    let noise_bytes =
                        self.generate_noise_bytes(self.total_time_seconds);
                    self.generate_percussion_bytes(&noise_bytes)
                }

                WaveType::KickPercussion => {
                    let bytes = self.generate_sine_bytes(
                        60.0,
                        25000.0,
                        self.total_time_seconds,
                    );

                    self.generate_percussion_bytes(&bytes)
                }

                WaveType::SnarePercussion => {
                    let bytes = self.generate_square_bytes(
                        150.0,
                        25000.0,
                        self.total_time_seconds,
                    );

                    self.generate_percussion_bytes(&bytes)
                }
            };

            generated_bytes
        }

        fn generate_noise_bytes(&self, total_time_seconds: f32) -> Vec<u8> {
            // Why are we inputting total_time_seconds here if it is a property of WF
            let mut output: Vec<u8> = Vec::new();
            let total_samples = 2 * self.get_total_samples(total_time_seconds);

            let mut rng = StdRng::seed_from_u64(45);

            for _ in 0..total_samples {
                let random_number: u8 = rng.random();
                output.push(random_number);
            }
            output
        }

        fn generate_silence_bytes(&self) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            let total_samples =
                2 * self.get_total_samples(self.total_time_seconds);

            for _ in 0..total_samples {
                output.push(0);
            }

            output
        }

        fn generate_percussion_bytes(&self, waveform_bytes: &[u8]) -> Vec<u8> {
            let sample_collection = convert_bytes_to_samples(waveform_bytes);

            let mut volume_reducer = 10000;
            let mut output_sample_collection: Vec<i16> = Vec::new();
            for i in 0..sample_collection.len() {
                let sample =
                    sample_collection[i].abs().checked_sub(volume_reducer);

                let mut result = match sample {
                    Some(value) => value,
                    None => 0,
                };

                result = result.clamp(0, sample_collection[i].abs());

                if sample_collection[i] < 0 {
                    result = -result
                }

                output_sample_collection.push(result);
                volume_reducer = match volume_reducer.checked_add(5) {
                    Some(value) => value,
                    None => i16::MAX,
                }
            }
            convert_samples_to_bytes(&output_sample_collection)
        }

        fn get_total_samples(&self, total_time_seconds: f32) -> u32 {
            let total_bytes = (self.bits_per_sample as u32 / 8)
                * self.samples_per_sec
                * total_time_seconds as u32;
            total_bytes / (self.bits_per_sample / 8) as u32
        }

        fn generate_sine_bytes(
            &self,
            frequency: f32,
            amplitude: f32,
            total_time_seconds: f32,
        ) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            // We may be better off using ms here so that
            // you can do this with half-seconds (e.g. 1.5 seconds)
            // For now, total_time_seconds gets rounded down
            // TODO: MAKE THIS NOT HARDCODED
            let total_samples = self.get_total_samples(total_time_seconds);

            for i in 0..total_samples {
                let current_time =
                    (total_time_seconds * i as f32) / total_samples as f32;
                let result = amplitude as f64
                    * (2.0 * PI * current_time as f64 * frequency as f64).sin();

                let final_result = result as i16;

                let mut output_bytes = Vec::from((final_result).to_le_bytes());
                output.append(&mut output_bytes);
            }
            output
        }

        fn generate_square_bytes(
            &self,
            frequency: f32,
            amplitude: f32,
            total_time_seconds: f32,
        ) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            // We may be better off using ms here so that
            // you can do this with half-seconds (e.g. 1.5 seconds)
            // For now, total_time_seconds gets rounded down
            // TODO: MAKE THIS NOT HARDCODED
            let total_samples = self.get_total_samples(total_time_seconds);

            for i in 0..total_samples {
                let current_time =
                    (total_time_seconds * i as f32) / total_samples as f32;
                let result = amplitude as f64
                    * (2.0 * PI * current_time as f64 * frequency as f64).sin();

                let final_result = amplitude as i16 * sgn(result as i16);

                let mut output_bytes = Vec::from((final_result).to_le_bytes());
                output.append(&mut output_bytes);
            }
            output
        }

        fn generate_triangle_bytes(
            &self,
            frequency: f32,
            amplitude: f32,
            total_time_seconds: f32,
        ) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            let period = 1.0 / frequency;
            let total_samples = self.get_total_samples(total_time_seconds);

            for i in 0..total_samples {
                let current_time =
                    (total_time_seconds * i as f32) / total_samples as f32;

                let result = (4.0 * amplitude / period)
                    * (((current_time - period / 4.0) % period)
                        - (period / 2.0))
                        .abs()
                    - amplitude;

                let final_result = result as i16;

                let mut output_bytes = Vec::from((final_result).to_le_bytes());
                output.append(&mut output_bytes);
            }
            output
        }

        fn generate_sawtooth_bytes(
            &self,
            frequency: f32,
            amplitude: f32,
            total_time_seconds: f32,
        ) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            let period = 1.0 / frequency;
            let total_samples = self.get_total_samples(total_time_seconds);

            for i in 0..total_samples {
                let current_time =
                    (total_time_seconds * i as f32) / total_samples as f32;

                let result = amplitude
                    * ((current_time / period)
                        - (current_time / period).floor());

                let final_result = result as i16;

                let mut output_bytes = Vec::from((final_result).to_le_bytes());
                output.append(&mut output_bytes);
            }
            output
        }
    }
    #[cfg(test)]
    mod tests {
        use super::WaveForm;
        use super::WaveType;
        use crate::constants::constants::STANDARD_BITS_PER_SAMPLE;
        use crate::constants::constants::STANDARD_SAMPLES_PER_SECOND;
        use std::fs;

        fn create_wave_form(wave_type: WaveType) -> WaveForm {
            WaveForm {
                wave_type,
                samples_per_sec: STANDARD_SAMPLES_PER_SECOND,
                bits_per_sample: STANDARD_BITS_PER_SAMPLE,
                total_time_seconds: 1.0,
            }
        }

        fn get_test_file_bytes(file_name: &str) -> Vec<u8> {
            let bytes: Vec<u8> = match fs::read(file_name) {
                Err(why) => panic!("{}", why),
                Ok(bytes) => bytes,
            };

            bytes
        }

        #[test]
        fn makes_sine_wave() {
            let bytes = get_test_file_bytes(
                "src/wave_form/test_fixtures/sine_f_130_813_a_10000.wav",
            );
            let wave_form = create_wave_form(WaveType::Sine(130.813, 10000.0));

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = wave_form.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn makes_triangle_wave() {
            let bytes = get_test_file_bytes(
                "src/wave_form/test_fixtures/triangle_f_130_813_a_10000.wav",
            );

            let wave_form =
                create_wave_form(WaveType::Triangle(130.813, 10000.0));

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = wave_form.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn makes_square_wave() {
            let bytes = get_test_file_bytes(
                "src/wave_form/test_fixtures/square_f_130_813_a_10000.wav",
            );
            let wave_form =
                create_wave_form(WaveType::Square(130.813, 10000.0));

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = wave_form.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn makes_sawtooth_wave() {
            let bytes = get_test_file_bytes(
                "src/wave_form/test_fixtures/sawtooth_f_130_813_a_10000.wav",
            );
            let wave_form =
                create_wave_form(WaveType::Sawtooth(130.813, 10000.0));

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = wave_form.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn makes_kick_wave() {
            let bytes =
                get_test_file_bytes("src/wave_form/test_fixtures/kick.wav");
            let wave_form = create_wave_form(WaveType::KickPercussion);

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = wave_form.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn makes_snare_wave() {
            let bytes =
                get_test_file_bytes("src/wave_form/test_fixtures/snare.wav");
            let wave_form = create_wave_form(WaveType::SnarePercussion);

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = wave_form.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn makes_hi_hat_wave() {
            let bytes =
                get_test_file_bytes("src/wave_form/test_fixtures/hihat.wav");
            let wave_form = create_wave_form(WaveType::HiHatPercussion);

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = wave_form.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn combines_wave_forms() {
            let bytes = get_test_file_bytes(
                "src/wave_form/test_fixtures/combined_hihat_snare.wav",
            );

            let wave_form_1 = create_wave_form(WaveType::HiHatPercussion);
            let wave_form_2 = create_wave_form(WaveType::SnarePercussion);

            let combined_wave_form = wave_form_1.combine(&wave_form_2, 0.0);

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = combined_wave_form.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn makes_sick_beats() {
            let bytes = get_test_file_bytes(
                "src/wave_form/test_fixtures/fast_boots.wav",
            );

            let silence_waveform = WaveForm {
                wave_type: WaveType::Silence,
                samples_per_sec: STANDARD_SAMPLES_PER_SECOND,
                bits_per_sample: STANDARD_BITS_PER_SAMPLE,
                total_time_seconds: 8.0,
            };
            let hihat_waveform = create_wave_form(WaveType::HiHatPercussion);
            let kick_waveform = create_wave_form(WaveType::KickPercussion);

            let combined_wave_form =
                silence_waveform.combine(&kick_waveform, 0.0);
            let combined_wave_form =
                combined_wave_form.combine(&hihat_waveform, 0.25);
            let combined_wave_form =
                combined_wave_form.combine(&kick_waveform, 0.5);
            let combined_wave_form =
                combined_wave_form.combine(&hihat_waveform, 0.75);
            let combined_wave_form =
                combined_wave_form.combine(&kick_waveform, 1.0);
            let combined_wave_form =
                combined_wave_form.combine(&hihat_waveform, 1.25);
            let combined_wave_form =
                combined_wave_form.combine(&kick_waveform, 1.5);
            let combined_wave_form =
                combined_wave_form.combine(&hihat_waveform, 1.75);
            let combined_wave_form =
                combined_wave_form.combine(&kick_waveform, 2.0);
            let combined_wave_form =
                combined_wave_form.combine(&hihat_waveform, 2.25);
            let combined_wave_form =
                combined_wave_form.combine(&kick_waveform, 2.5);
            let combined_wave_form =
                combined_wave_form.combine(&hihat_waveform, 2.75);
            let combined_wave_form =
                combined_wave_form.combine(&kick_waveform, 3.0);

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = combined_wave_form.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn creates_silence_wave() {
            let bytes =
                get_test_file_bytes("src/wave_form/test_fixtures/silence.wav");

            let waveform = create_wave_form(WaveType::Silence);

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = waveform.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }
    }
}
