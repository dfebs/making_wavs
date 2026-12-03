pub mod wave_form {
    use rand::prelude::*;
    use std::f64::consts::PI;

    pub enum WaveType {
        Noise,
        Silence,
        // Use frequency followed by amplitude
        Sine(f32, f32),
        Square(f32, f32),
        Triangle(f32, f32),
        Sawtooth(f32, f32),
    }

    pub struct WaveForm {
        pub wave_type: WaveType,
        pub samples_per_sec: u32,
        pub bits_per_sample: u16,
    }

    pub fn sgn(value: i16) -> i16 {
        match value {
            ..0 => -1,
            0 => 0,
            0.. => 1,
        }
    }

    impl WaveForm {
        pub fn generate_bytes(&self) -> Vec<u8> {
            let generated_bytes: Vec<u8> = match self.wave_type {
                WaveType::Sine(frequency, amplitude) => {
                    self.generate_sine_bytes(frequency, amplitude, false)
                }
                WaveType::Square(frequency, amplitude) => {
                    self.generate_sine_bytes(frequency, amplitude, true)
                }
                WaveType::Triangle(frequency, amplitude) => {
                    self.generate_triangle_bytes(frequency, amplitude)
                }
                WaveType::Sawtooth(frequency, amplitude) => {
                    self.generate_sawtooth_bytes(frequency, amplitude)
                }
                _ => Vec::from([1, 2, 3, 4]),
            };

            generated_bytes
        }

        fn generate_noise_bytes(&self) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            for _ in 0..8000 {
                let random_number: u8 = rand::random();
                output.push(random_number);
            }
            output
        }

        fn generate_sine_bytes(
            &self,
            frequency: f32,
            amplitude: f32,
            square: bool,
        ) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            // We may be better off using ms here so that
            // you can do this with half-seconds (e.g. 1.5 seconds)
            // For now, total_time_seconds gets rounded down
            // TODO: MAKE THIS NOT HARDCODED
            let total_time_seconds: f32 = 1.0;

            // This math might be a bit messy, could be simplified
            let total_bytes = (self.bits_per_sample as u32 / 8)
                * self.samples_per_sec
                * total_time_seconds as u32;
            let total_samples = total_bytes / (self.bits_per_sample / 8) as u32;

            for i in 0..total_samples {
                let current_time =
                    (total_time_seconds * i as f32) / total_samples as f32;
                let result = amplitude as f64
                    * (2.0 * PI * current_time as f64 * frequency as f64).sin();

                let final_result = if square {
                    amplitude as i16 * sgn(result as i16)
                } else {
                    result as i16
                };

                let mut output_bytes = Vec::from((final_result).to_le_bytes());
                output.append(&mut output_bytes);
            }
            output
        }

        fn generate_triangle_bytes(
            &self,
            frequency: f32,
            amplitude: f32,
        ) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            let period = 1.0 / frequency;
            let total_time_seconds: f32 = 1.0;

            // This math might be a bit messy, could be simplified
            let total_bytes = (self.bits_per_sample as u32 / 8)
                * self.samples_per_sec
                * total_time_seconds as u32;
            let total_samples = total_bytes / (self.bits_per_sample / 8) as u32;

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
        ) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            let period = 1.0 / frequency;
            let total_time_seconds: f32 = 1.0;

            // This math might be a bit messy, could be simplified
            let total_bytes = (self.bits_per_sample as u32 / 8)
                * self.samples_per_sec
                * total_time_seconds as u32;
            let total_samples = total_bytes / (self.bits_per_sample / 8) as u32;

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
}
