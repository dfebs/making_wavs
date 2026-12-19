use making_wavs::wav::wav::Wav;
use making_wavs::wave_form::wave_form::{WaveForm, WaveType};

use std::fs::File;
use std::io::prelude::*;

fn main() -> std::io::Result<()> {
    let mut waveform = WaveForm {
        wave_type: WaveType::Silence,
        total_time_seconds: 19.0,
    };

    let hihat_waveform = WaveForm {
        wave_type: WaveType::HiHatPercussion,
        total_time_seconds: 1.0,
    };

    let kick_waveform = WaveForm {
        wave_type: WaveType::KickPercussion,
        total_time_seconds: 1.0,
    };

    let baseline = WaveForm {
        wave_type: WaveType::Triangle("a1".to_owned(), 5000.0),
        total_time_seconds: 0.25,
    };

    let e5 = WaveForm {
        wave_type: WaveType::Triangle("e5".to_owned(), 5000.0),
        total_time_seconds: 0.5,
    };

    let c5 = WaveForm {
        wave_type: WaveType::Triangle("c5".to_owned(), 5000.0),
        total_time_seconds: 0.25,
    };

    let a4 = WaveForm {
        wave_type: WaveType::Triangle("a4".to_owned(), 5000.0),
        total_time_seconds: 0.5,
    };

    waveform.apply_interval(&kick_waveform, 0.0, 15.9, 0.5);
    waveform.apply_interval(&hihat_waveform, 0.25, 15.9, 0.5);
    waveform.apply_interval(&baseline, 0.0, 15.9, 0.5);

    waveform.combine(
        &mut WaveForm::from_sine_chord(
            Vec::from(["a4", "c5", "e5"]),
            1.0,
            5000.0,
        ),
        0.0,
    );

    waveform.combine(
        &mut WaveForm::from_sine_chord(
            Vec::from(["c5", "e5", "g5"]),
            1.0,
            5000.0,
        ),
        2.0,
    );

    waveform.combine(
        &mut WaveForm::from_sine_chord(
            Vec::from(["b5", "e5", "g5"]),
            1.0,
            5000.0,
        ),
        4.0,
    );

    waveform.combine(
        &mut WaveForm::from_sine_chord(
            Vec::from(["b5", "d5", "g5"]),
            1.0,
            5000.0,
        ),
        6.0,
    );

    waveform.combine(
        &mut WaveForm::from_sine_chord(
            Vec::from(["a4", "c5", "e5"]),
            1.0,
            5000.0,
        ),
        12.0,
    );

    waveform.combine(
        &mut WaveForm::from_sine_chord(
            Vec::from(["c5", "e5", "g5"]),
            1.0,
            5000.0,
        ),
        14.0,
    );

    waveform.combine(
        &mut WaveForm::from_sine_chord(
            Vec::from(["b5", "e5", "g5"]),
            1.0,
            5000.0,
        ),
        16.0,
    );

    waveform.combine(
        &mut WaveForm::from_sine_chord(
            Vec::from(["b5", "d5", "g5"]),
            1.0,
            5000.0,
        ),
        18.0,
    );

    waveform.combine(&e5, 8.0);
    waveform.combine(&c5, 8.25);
    waveform.combine(&c5, 8.5);
    waveform.combine(&a4, 9.0);
    waveform.combine(&a4, 10.0);
    waveform.combine(&e5, 11.0);
    waveform.combine(&c5, 11.25);
    waveform.combine(&c5, 11.5);
    waveform.combine(&a4, 12.0);
    waveform.combine(&e5, 13.0);
    waveform.combine(&c5, 13.25);
    waveform.combine(&c5, 13.5);
    waveform.combine(&a4, 14.0);
    waveform.combine(&a4, 15.0);
    waveform.combine(&e5, 16.0);
    waveform.combine(&c5, 16.25);
    waveform.combine(&c5, 16.5);
    waveform.combine(&a4, 17.0);

    let wav = Wav {
        header_chunk_size: 16,
        data: waveform.generate_bytes(),
    };

    let mut file = File::create("wav_outputs/wip_song_final_day_12sec.wav")?;

    let bytes = wav.construct_wav_bytes();

    file.write_all(&bytes)
}
