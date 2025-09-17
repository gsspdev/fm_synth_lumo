
#[cfg(feature = "cli")]
use clap::Parser;
use hound::{WavSpec, WavWriter};

// ---------------------------------------------------
//  IMPORT THE SYNTHESIZER FROM THE LIBRARY PART
// ---------------------------------------------------
use fm_synth::fm_synthesize;   // <-- ←←←  THIS LINE IS IMPORTANT

#[cfg(feature = "cli")]
#[derive(Parser, Debug)]
#[command(author, version, about = "Simple FM synth written in Rust")]
struct Args {
    /// Output WAV file path
    #[arg(short, long, default_value = "output.wav")]
    out: String,

    /// Duration in seconds
    #[arg(short, long, default_value_t = 3.0)]
    duration: f32,

    /// Carrier frequency (Hz)
    #[arg(short = 'c', long, default_value_t = 440.0)]
    carrier: f32,

    /// Modulator frequency (Hz)
    #[arg(short = 'm', long, default_value_t = 220.0)]
    modulator: f32,

    /// Modulation index (depth)
    #[arg(short = 'i', long, default_value_t = 2.0)]
    index: f32,

    /// Amplitude (0.0–1.0)
    #[arg(short = 'a', long, default_value_t = 0.8)]
    amp: f32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "cli")]
    let args = Args::parse();

    // -----------------------------------------------------------------
    //  Parameter handling – CLI vs. hard‑coded defaults (when CLI off)
    // -----------------------------------------------------------------
    #[cfg(not(feature = "cli"))]
    let (out_path, dur, carr, modl, idx, amp) = (
        "output.wav".to_string(),
        3.0_f32,
        440.0_f32,
        220.0_f32,
        2.0_f32,
        0.8_f32,
    );

    #[cfg(feature = "cli")]
    let (out_path, dur, carr, modl, idx, amp) = (
        args.out,
        args.duration,
        args.carrier,
        args.modulator,
        args.index,
        args.amp,
    );

    // Fixed sample rate – 44.1 kHz works everywhere.
    const SAMPLE_RATE: u32 = 44_100;

    // Generate the raw PCM data using the library function.
    let samples = fm_synthesize(SAMPLE_RATE, dur, carr, modl, idx, amp);

    // Set up WAV header.
    let spec = WavSpec {
        channels: 1,
        sample_rate: SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = WavWriter::create(out_path, spec)?;

    for s in samples {
        writer.write_sample(s)?;
    }
    writer.finalize()?;
    println!("✅ Finished! Check the generated WAV file.");
    Ok(())
}
