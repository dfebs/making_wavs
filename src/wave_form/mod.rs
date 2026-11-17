pub mod wave_form {
    use rand::prelude::*;
    use std::f64::consts::PI;

    pub enum WaveType {
        Noise,
        Silence,
        // Use frequency followed by amplitude
        Sine(u32, f32),
        Triangle(u32, f32),
        Sawtooth(u32, f32),
    }

    pub struct WaveForm {
        pub wave_type: WaveType,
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

        fn generate_sine_bytes(&self, frequency: u32, amplitude: f32) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            for i in 0..8000 {
                output.push(
                    ((2.0 * PI as f32 * frequency as f32 * i as f32).sin() * amplitude) as u8,
                );
            }
            output
        }
    }
}
