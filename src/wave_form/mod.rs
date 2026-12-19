pub mod wave_form {
    use core::iter::IntoIterator;
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};
    use std::collections::HashMap;
    use std::f64::consts::PI;

    use crate::constants::constants::{
        STANDARD_BITS_PER_SAMPLE, STANDARD_SAMPLES_PER_SECOND,
    };
    use crate::wave_form::wave_form;

    use std::sync::{LazyLock, Mutex};

    pub enum WaveType {
        Noise,
        HiHatPercussion,
        KickPercussion,
        SnarePercussion,
        Silence,
        // Use frequency, amplitude, total time in seconds
        Sine(String, f32),
        Square(String, f32),
        Triangle(String, f32),
        Sawtooth(String, f32),
        Custom(Vec<u8>),
    }

    pub struct WaveForm {
        pub wave_type: WaveType,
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

    static NOTE_MAP: LazyLock<HashMap<&str, f32>> = LazyLock::new(|| {
        HashMap::from([
            ("a1", 55.0),
            ("kick", 60.0),
            ("c3", 130.813),
            ("snare", 150.0),
            ("a4", 440.0),
            ("c5", 523.2511),
            ("d5", 587.3295),
            ("e5", 659.2551),
            ("g5", 783.9909),
            ("b5", 987.7666),
        ])
    });

    impl WaveForm {
        pub fn from_sawtooth_chord(
            notes: Vec<&str>,
            total_time_seconds: f32,
            amplitude: f32,
        ) -> WaveForm {
            let mut output_waveform = WaveForm {
                wave_type: WaveType::Silence,
                total_time_seconds,
            };

            for note in notes.iter() {
                let note_waveform = WaveForm {
                    wave_type: WaveType::Sawtooth(
                        String::from(*note),
                        amplitude,
                    ),
                    total_time_seconds,
                };
                output_waveform.combine(&note_waveform, 0.0);
            }

            output_waveform
        }

        pub fn from_sine_chord(
            notes: Vec<&str>,
            total_time_seconds: f32,
            amplitude: f32,
        ) -> WaveForm {
            let mut output_waveform = WaveForm {
                wave_type: WaveType::Silence,
                total_time_seconds,
            };

            for note in notes.iter() {
                let note_waveform = WaveForm {
                    wave_type: WaveType::Sine(String::from(*note), amplitude),
                    total_time_seconds,
                };
                output_waveform.combine(&note_waveform, 0.0);
            }

            output_waveform
        }

        pub fn from_square_chord(
            notes: Vec<&str>,
            total_time_seconds: f32,
            amplitude: f32,
        ) -> WaveForm {
            let mut output_waveform = WaveForm {
                wave_type: WaveType::Silence,
                total_time_seconds,
            };

            for note in notes.iter() {
                let note_waveform = WaveForm {
                    wave_type: WaveType::Square(String::from(*note), amplitude),
                    total_time_seconds,
                };
                output_waveform.combine(&note_waveform, 0.0);
            }

            output_waveform
        }

        pub fn from_triangle_chord(
            notes: Vec<&str>,
            total_time_seconds: f32,
            amplitude: f32,
        ) -> WaveForm {
            let mut output_waveform = WaveForm {
                wave_type: WaveType::Silence,
                total_time_seconds,
            };

            for note in notes.iter() {
                let note_waveform = WaveForm {
                    wave_type: WaveType::Triangle(
                        String::from(*note),
                        amplitude,
                    ),
                    total_time_seconds,
                };
                output_waveform.combine(&note_waveform, 0.0);
            }

            output_waveform
        }

        pub fn combine(&mut self, waveform: &WaveForm, point_in_time: f32) {
            // TODO make sure the instance that's calling combine
            // is longer or equal in time to the receiver
            let waveform_bytes = waveform.generate_bytes();
            let waveform_samples = convert_bytes_to_samples(&waveform_bytes);

            let intersector =
                (point_in_time * STANDARD_SAMPLES_PER_SECOND as f32) as usize;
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

            self.wave_type = WaveType::Custom(output_waveform_bytes);
        }

        pub fn apply_interval(
            &mut self,
            waveform: &WaveForm,
            start_time: f32,
            stop_time: f32,
            interval: f32,
        ) {
            let mut current_time = start_time;

            while current_time <= stop_time {
                self.combine(waveform, current_time);
                current_time += interval
            }
        }

        pub fn generate_bytes(&self) -> Vec<u8> {
            let generated_bytes: Vec<u8> = match self.wave_type {
                WaveType::Custom(ref bytes) => bytes.clone(),

                WaveType::Sine(ref note, amplitude) => self
                    .generate_sine_bytes(
                        &note,
                        amplitude,
                        self.total_time_seconds,
                    ),

                WaveType::Square(ref note, amplitude) => self
                    .generate_square_bytes(
                        &note,
                        amplitude,
                        self.total_time_seconds,
                    ),

                WaveType::Triangle(ref note, amplitude) => self
                    .generate_triangle_bytes(
                        &note,
                        amplitude,
                        self.total_time_seconds,
                    ),

                WaveType::Sawtooth(ref note, amplitude) => self
                    .generate_sawtooth_bytes(
                        &note,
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
                        "kick",
                        25000.0,
                        self.total_time_seconds,
                    );

                    self.generate_percussion_bytes(&bytes)
                }

                WaveType::SnarePercussion => {
                    let bytes = self.generate_square_bytes(
                        "snare",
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
            let total_bytes = (STANDARD_BITS_PER_SAMPLE as f32 / 8.0)
                * STANDARD_SAMPLES_PER_SECOND as f32
                * total_time_seconds as f32;
            (total_bytes / (STANDARD_BITS_PER_SAMPLE as f32 / 8.0)) as u32
        }

        fn generate_sine_bytes(
            &self,
            note: &str,
            amplitude: f32,
            total_time_seconds: f32,
        ) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            // We may be better off using ms here so that
            // you can do this with half-seconds (e.g. 1.5 seconds)
            // For now, total_time_seconds gets rounded down
            // TODO: MAKE THIS NOT HARDCODED
            let total_samples = self.get_total_samples(total_time_seconds);
            let frequency = NOTE_MAP[note];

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
            note: &str,
            amplitude: f32,
            total_time_seconds: f32,
        ) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            // We may be better off using ms here so that
            // you can do this with half-seconds (e.g. 1.5 seconds)
            // For now, total_time_seconds gets rounded down
            // TODO: MAKE THIS NOT HARDCODED
            let total_samples = self.get_total_samples(total_time_seconds);
            let frequency = NOTE_MAP[note];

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
            note: &str,
            amplitude: f32,
            total_time_seconds: f32,
        ) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            let frequency = NOTE_MAP[note];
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
            note: &str,
            amplitude: f32,
            total_time_seconds: f32,
        ) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            let frequency = NOTE_MAP[note];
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
        use std::fs;

        fn create_wave_form(wave_type: WaveType) -> WaveForm {
            WaveForm {
                wave_type,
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
                "src/wave_form/test_fixtures/sine_c3_130_813_a_10000.wav",
            );
            let wave_form =
                create_wave_form(WaveType::Sine("c3".to_owned(), 10000.0));

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = wave_form.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn makes_triangle_wave() {
            let bytes = get_test_file_bytes(
                "src/wave_form/test_fixtures/triangle_c3_130_813_a_10000.wav",
            );

            let wave_form =
                create_wave_form(WaveType::Triangle("c3".to_owned(), 10000.0));

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = wave_form.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn makes_square_wave() {
            let bytes = get_test_file_bytes(
                "src/wave_form/test_fixtures/square_c3_130_813_a_10000.wav",
            );
            let wave_form =
                create_wave_form(WaveType::Square("c3".to_owned(), 10000.0));

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = wave_form.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn makes_sawtooth_wave() {
            let bytes = get_test_file_bytes(
                "src/wave_form/test_fixtures/sawtooth_c3_130_813_a_10000.wav",
            );
            let wave_form =
                create_wave_form(WaveType::Sawtooth("c3".to_owned(), 10000.0));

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

            let mut wave_form_1 = create_wave_form(WaveType::HiHatPercussion);
            let wave_form_2 = create_wave_form(WaveType::SnarePercussion);

            wave_form_1.combine(&wave_form_2, 0.0);

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = wave_form_1.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn makes_sick_beats() {
            let bytes = get_test_file_bytes(
                "src/wave_form/test_fixtures/fast_boots.wav",
            );

            let mut waveform = WaveForm {
                wave_type: WaveType::Silence,
                total_time_seconds: 8.0,
            };
            let hihat_waveform = create_wave_form(WaveType::HiHatPercussion);
            let kick_waveform = create_wave_form(WaveType::KickPercussion);

            waveform.apply_interval(&kick_waveform, 0.0, 3.0, 0.5);
            waveform.apply_interval(&hihat_waveform, 0.25, 2.76, 0.5);

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = waveform.generate_bytes();

            assert_eq!(expected_wave_form_bytes, actual_wave_form_bytes);
        }

        #[test]
        fn makes_chord() {
            let bytes =
                get_test_file_bytes("src/wave_form/test_fixtures/chord.wav");

            let waveform = WaveForm::from_sawtooth_chord(
                Vec::from(["a4", "c5", "e5"]),
                1.0,
                10000.0,
            );

            let expected_wave_form_bytes = &bytes[44..];
            let actual_wave_form_bytes = waveform.generate_bytes();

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
