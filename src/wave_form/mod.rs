pub mod wave_form {
    use rand::prelude::*;

    pub enum WaveType {
        Noise,
        Silence,
        // Use frequency followed by amplitude
        Sine(u32, u32),
        Triangle(u32, u32),
        Sawtooth(u32, u32),
    }

    pub struct WaveForm {
        pub wave_type: WaveType,
    }

    impl WaveForm {
        pub fn generate_bytes(&self) -> Vec<u8> {
            self.generate_noise_bytes()
        }

        fn generate_noise_bytes(&self) -> Vec<u8> {
            let mut output: Vec<u8> = Vec::new();
            for _ in 0..8000 {
                let random_number: u8 = rand::random();
                output.push(random_number);
            }
            output
        }
    }
}
