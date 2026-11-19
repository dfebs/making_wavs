pub mod wave_form {
    use rand::prelude::*;
    use std::f64::consts::PI;

    pub enum WaveType {
        Noise,
        Silence,
        // Use frequency followed by amplitude
        Sine(f32, f32),
        Triangle(u32, f32),
        Sawtooth(u32, f32),
    }

    pub struct WaveForm {
        pub wave_type: WaveType,
        pub samples_per_sec: u32,
        pub bits_per_sample: u16,
    }

    impl WaveForm {
        pub fn generate_bytes(&self) -> Vec<u8> {
            let generated_bytes: Vec<u8> = match self.wave_type {
                WaveType::Sine(frequency, amplitude) => {
                    self.generate_sine_bytes(frequency, amplitude)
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

        fn generate_sine_bytes(&self, frequency: f32, amplitude: f32) -> Vec<u8> {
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
                let current_time = (total_time_seconds * i as f32) / total_samples as f32;
                let result =
                    amplitude as f64 * (2.0 * PI * current_time as f64 * frequency as f64).sin();

                if i == 0 {
                    println!("{:?}", result);
                }

                let mut output_bytes = Vec::from((result as i16).to_le_bytes());
                output.append(&mut output_bytes);
            }
            output
        }
    }
}
