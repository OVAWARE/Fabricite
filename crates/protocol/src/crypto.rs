use aes::Aes128;
use aes::cipher::generic_array::GenericArray;
use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use sha1::{Digest, Sha1};

pub const SECRET_BYTES: usize = 16;

pub struct Cipher {
    encryptor: cfb8::Encryptor<Aes128>,
    decryptor: cfb8::Decryptor<Aes128>,
    state: CipherState,
}

/// Everything needed to carry an encrypted connection on in another process: AES/CFB8's shift register in each
/// direction is the last 16 bytes of ciphertext that passed through it (the secret itself at the start).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CipherState {
    pub secret: [u8; SECRET_BYTES],
    pub sent: [u8; SECRET_BYTES],
    pub received: [u8; SECRET_BYTES],
}

fn roll(register: &mut [u8; SECRET_BYTES], ciphertext: &[u8]) {
    if ciphertext.len() >= SECRET_BYTES {
        register.copy_from_slice(&ciphertext[ciphertext.len() - SECRET_BYTES..]);
    } else if !ciphertext.is_empty() {
        register.rotate_left(ciphertext.len());
        register[SECRET_BYTES - ciphertext.len()..].copy_from_slice(ciphertext);
    }
}

impl Cipher {
    pub fn new(secret: &[u8]) -> Option<Cipher> {
        let secret: [u8; SECRET_BYTES] = secret.try_into().ok()?;
        Cipher::resume(&CipherState { secret, sent: secret, received: secret })
    }

    /// Picks up an encrypted connection where [`Cipher::state`] left it, possibly in another process.
    pub fn resume(state: &CipherState) -> Option<Cipher> {
        Some(Cipher {
            encryptor: cfb8::Encryptor::new_from_slices(&state.secret, &state.sent).ok()?,
            decryptor: cfb8::Decryptor::new_from_slices(&state.secret, &state.received).ok()?,
            state: state.clone(),
        })
    }

    pub fn state(&self) -> CipherState {
        self.state.clone()
    }

    pub fn encrypt(&mut self, bytes: &mut [u8]) {
        for byte in bytes.iter_mut() {
            self.encryptor
                .encrypt_block_mut(GenericArray::from_mut_slice(std::slice::from_mut(byte)));
        }
        roll(&mut self.state.sent, bytes);
    }

    pub fn decrypt(&mut self, bytes: &mut [u8]) {
        roll(&mut self.state.received, bytes);
        for byte in bytes {
            self.decryptor
                .decrypt_block_mut(GenericArray::from_mut_slice(std::slice::from_mut(byte)));
        }
    }
}

pub fn server_hash(secret: &[u8], public_key: &[u8]) -> String {
    let digest: [u8; 20] = Sha1::new()
        .chain_update(secret)
        .chain_update(public_key)
        .finalize()
        .into();
    java_signed_hex(&digest)
}

fn java_signed_hex(bytes: &[u8]) -> String {
    let negative = bytes.first().is_some_and(|byte| byte & 0x80 != 0);
    let mut magnitude = bytes.to_vec();
    if negative {
        let mut carry = true;
        for byte in magnitude.iter_mut().rev() {
            *byte = !*byte;
            if carry {
                let (sum, overflow) = byte.overflowing_add(1);
                *byte = sum;
                carry = overflow;
            }
        }
    }
    let hex: String = magnitude.iter().map(|byte| format!("{byte:02x}")).collect();
    let digits = match hex.trim_start_matches('0') {
        "" => "0",
        digits => digits,
    };
    if negative {
        format!("-{digits}")
    } else {
        digits.to_owned()
    }
}


#[cfg(test)]
mod resume_tests {
    use super::*;

    #[test]
    fn resumed_cipher_continues_the_stream() {
        let secret = [7u8; SECRET_BYTES];
        let plain: Vec<u8> = (0..200u8).collect();
        let mut whole = plain.clone();
        Cipher::new(&secret).unwrap().encrypt(&mut whole);
        for split in [0, 1, 5, 15, 16, 17, 100, 199] {
            let mut first = Cipher::new(&secret).unwrap();
            let mut part = plain.clone();
            first.encrypt(&mut part[..split]);
            let mut second = Cipher::resume(&first.state()).unwrap();
            second.encrypt(&mut part[split..]);
            assert_eq!(part, whole, "split at {split}");
            let mut reader = Cipher::new(&secret).unwrap();
            let mut back = whole.clone();
            reader.decrypt(&mut back[..split]);
            let mut resumed = Cipher::resume(&reader.state()).unwrap();
            resumed.decrypt(&mut back[split..]);
            assert_eq!(back, plain, "decrypt split at {split}");
        }
    }
}
