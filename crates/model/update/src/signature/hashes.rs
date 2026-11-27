// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/16 08:42:21.422189
//+ Revised: 	2026/11/16 08:42:22.229014
// -----------------------------------------------------------------------------

//! The two hashes of a release file, taken in one pass over its bytes.

use blake2::{Blake2b512, Digest};

/// The BLAKE2b-512 hash of a file: what a minisign signature is made over.
pub type Prehash = [u8; 64];

/// Both hashes of one file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Hashes {
    /// BLAKE3, in lowercase hex: what the `.b3` file holds.
    pub checksum: String,
    /// BLAKE2b-512: what the `.minisig` signature covers.
    pub prehash: Prehash,
}

/// Hashes a file as its bytes go by. It is a [`std::io::Write`], so `std::io::copy` fills it.
#[derive(Default)]
pub struct FileHasher {
    blake3: blake3::Hasher,
    blake2: Blake2b512,
}

impl FileHasher {
    pub fn update(&mut self, bytes: &[u8]) {
        self.blake3.update(bytes);
        self.blake2.update(bytes);
    }

    pub fn finish(self) -> Hashes {
        Hashes {
            checksum: self.blake3.finalize().to_hex().to_string(),
            prehash: self.blake2.finalize().into(),
        }
    }
}

impl std::io::Write for FileHasher {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Both hashes of `bytes` held in memory.
pub fn hashes_of(bytes: &[u8]) -> Hashes {
    let mut hasher = FileHasher::default();
    hasher.update(bytes);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unit_both_hashes_match_their_reference_values() {
        // BLAKE3 and BLAKE2b-512 of the empty input, from each algorithm's own test vectors.
        let empty = hashes_of(b"");
        assert_eq!(
            empty.checksum,
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
        );
        assert_eq!(
            super::super::encode(&empty.prehash),
            "786a02f742015903c6c6fd852552d272912f4740e15847618a86e217f71f5419\
             d25e1031afee585313896444934eb04b903a685b1448b755d56f701afe9be2ce"
        );
    }

    #[test]
    fn unit_hashing_in_pieces_equals_hashing_at_once() {
        let bytes: Vec<u8> = (0..=255).cycle().take(200_000).collect();
        let mut hasher = FileHasher::default();
        std::io::copy(&mut bytes.as_slice(), &mut hasher).unwrap();
        assert_eq!(hasher.finish(), hashes_of(&bytes));
        assert_ne!(hashes_of(&bytes), hashes_of(&bytes[1..]));
    }
}
