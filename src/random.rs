use std::io::{self, Read};

pub struct Random<R>(pub R);

impl<R: Read> Random<R> {
    // Rejection sampling retains an exact uniform distribution, including
    // ranges whose sizes do not divide 2^128.
    pub fn below(&mut self, bound: u128) -> io::Result<u128> {
        if bound == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "empty random range",
            ));
        }
        let threshold = bound.wrapping_neg() % bound;
        loop {
            let mut bytes = [0; 16];
            self.0.read_exact(&mut bytes)?;
            let draw = u128::from_le_bytes(bytes);
            if draw >= threshold {
                return Ok(draw % bound);
            }
        }
    }

    pub fn byte(&mut self, alphabet: &[u8]) -> io::Result<u8> {
        Ok(alphabet[self.below(alphabet.len() as u128)? as usize])
    }
}

// Keep the unbiased sampling interface identical on both platforms.
// Linux must open /dev/random, not substitute a different OS source.
#[cfg(target_os = "linux")]
pub fn system() -> io::Result<Random<impl Read>> {
    std::fs::File::open("/dev/random").map(Random)
}

#[cfg(windows)]
pub fn system() -> io::Result<Random<impl Read>> {
    struct WindowsRandom;

    impl Read for WindowsRandom {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            // getrandom's Windows backend uses the OS CSPRNG (ProcessPrng
            // on Windows 10+ with this Rust toolchain).
            getrandom::fill(buf).map_err(|error| io::Error::other(error.to_string()))?;
            Ok(buf.len())
        }
    }

    Ok(Random(WindowsRandom))
}
