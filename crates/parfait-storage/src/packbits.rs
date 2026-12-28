use anyhow::{Result, ensure};

pub(crate) fn packbits(encoded: &[u8], out: &mut [u8]) -> Result<()> {
    let mut input = 0;
    let mut output = 0;
    while input < encoded.len() {
        let control = encoded[input] as i8;
        input += 1;
        match control {
            0..=127 => {
                let n = control as usize + 1;
                ensure!(
                    input + n <= encoded.len() && output + n <= out.len(),
                    "Invalid PackBits literal"
                );
                out[output..output + n]
                    .copy_from_slice(&encoded[input..input + n]);
                input += n;
                output += n;
            }
            -127..=-1 => {
                let n = (1 - i16::from(control)) as usize;
                ensure!(
                    input < encoded.len() && output + n <= out.len(),
                    "Invalid PackBits repeat"
                );
                out[output..output + n].fill(encoded[input]);
                input += 1;
                output += n;
            }
            -128 => {}
        }
    }
    ensure!(output == out.len(), "Truncated PackBits row");
    Ok(())
}
