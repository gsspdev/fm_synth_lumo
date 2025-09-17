
/// FM synthesizer core – produces a vector of interleaved samples.
///
/// * `sample_rate` – Samples per second (e.g., 44_100).
/// * `duration_secs` – Length of the output in seconds.
/// * `carrier_hz` – Carrier frequency in Hz.
/// * `modulator_hz` – Modulator frequency in Hz.
/// * `mod_index` – Modulation index (depth). Typical values: 0.0–10.0.
/// * `amplitude` – Peak amplitude (0.0–1.0). Will be scaled to i16 later.
///
/// Returns a `Vec<i16>` ready for writing to a PCM‑16 WAV file.
pub fn fm_synthesize(
    sample_rate: u32,
    duration_secs: f32,
    carrier_hz: f32,
    modulator_hz: f32,
    mod_index: f32,
    amplitude: f32,
) -> Vec<i16> {
    let total_samples = (sample_rate as f32 * duration_secs) as usize;
    let two_pi = std::f32::consts::TAU; // TAU = 2π
    let mut buffer = Vec::with_capacity(total_samples);

    for n in 0..total_samples {
        let t = n as f32 / sample_rate as f32;

        // Instantaneous phase of the carrier, modulated by the sine of the modulator.
        let carrier_phase = two_pi * carrier_hz * t
            + mod_index * (two_pi * modulator_hz * t).sin();

        // Sample value in the range [-1.0, 1.0].
        let sample = amplitude * carrier_phase.sin();

        // Convert to 16‑bit signed integer.
        let int_sample = (sample * i16::MAX as f32) as i16;
        buffer.push(int_sample);
    }

    buffer
}
