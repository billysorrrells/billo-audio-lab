//! Compressor math demo — prints the static transfer curve (input dB -> gain
//! reduction dB -> output dB) for hard and soft knee, so the curve can be
//! verified by eye against the compressor equations.

use billo_dsp::Compressor;

fn main() {
    let fs = 48000.0f32;
    let hard = Compressor::new(-18.0, 4.0, 0.0, 0.001, 0.05, 0.0, fs);
    let soft = Compressor::new(-18.0, 4.0, 6.0, 0.001, 0.05, 0.0, fs);

    println!("input_db\thard_gr_db\thard_out_db\tsoft_gr_db\tsoft_out_db");
    for i in 0..=24 {
        let input_db = -36.0 + (i as f32) * 2.0; // -36 .. +12 dB
        let hgr = hard.static_gain_reduction_db(input_db);
        let sgr = soft.static_gain_reduction_db(input_db);
        println!(
            "{input_db:.1}\t{hgr:.2}\t{:.2}\t{sgr:.2}\t{:.2}",
            input_db - hgr,
            input_db - sgr
        );
    }
}
