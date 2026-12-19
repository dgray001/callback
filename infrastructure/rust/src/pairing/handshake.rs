use std::fs::File;
use std::io::{self, Read};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::partner::LinkError;

const NONCE_BYTES: usize = 32;
const COMMITMENT_CONTEXT: &str = "callback 2026-12 pairing commitment v1";
const CODE_CONTEXT: &str = "callback 2026-12 pairing code v1";
const CODE_MODULUS: u64 = 100_000_000;

type Nonce = [u8; NONCE_BYTES];
type PublicKeyBytes = [u8; 32];

pub(crate) async fn initiate(
    writer: &mut (impl AsyncWrite + Unpin),
    reader: &mut (impl AsyncRead + Unpin),
    own: &PublicKeyBytes,
    peer: &PublicKeyBytes,
) -> Result<String, LinkError> {
    let nonce: Nonce = random_nonce()?;
    writer.write_all(&commitment(&nonce)).await?;
    writer.flush().await?;
    let peer_nonce: Nonce = read_nonce(reader).await?;
    writer.write_all(&nonce).await?;
    writer.shutdown().await?;
    reader.read_to_end(&mut Vec::new()).await?;
    Ok(confirmation_code(own, peer, &nonce, &peer_nonce))
}

pub(crate) async fn respond(
    writer: &mut (impl AsyncWrite + Unpin),
    reader: &mut (impl AsyncRead + Unpin),
    own: &PublicKeyBytes,
    peer: &PublicKeyBytes,
) -> Result<String, LinkError> {
    let peer_commitment: Nonce = read_nonce(reader).await?;
    let nonce: Nonce = random_nonce()?;
    writer.write_all(&nonce).await?;
    writer.flush().await?;
    let peer_nonce: Nonce = read_nonce(reader).await?;
    if commitment(&peer_nonce) != peer_commitment {
        return Err(LinkError::new("pairing commitment did not match"));
    }
    writer.shutdown().await?;
    Ok(confirmation_code(peer, own, &peer_nonce, &nonce))
}

fn random_nonce() -> io::Result<Nonce> {
    let mut nonce: Nonce = [0; NONCE_BYTES];
    File::open("/dev/urandom")?.read_exact(&mut nonce)?;
    Ok(nonce)
}

async fn read_nonce(reader: &mut (impl AsyncRead + Unpin)) -> io::Result<Nonce> {
    let mut nonce: Nonce = [0; NONCE_BYTES];
    reader.read_exact(&mut nonce).await?;
    Ok(nonce)
}

fn commitment(nonce: &Nonce) -> Nonce {
    *blake3::Hasher::new_derive_key(COMMITMENT_CONTEXT)
        .update(nonce)
        .finalize()
        .as_bytes()
}

pub(crate) fn confirmation_code(
    initiator: &PublicKeyBytes,
    responder: &PublicKeyBytes,
    initiator_nonce: &Nonce,
    responder_nonce: &Nonce,
) -> String {
    let mut hasher: blake3::Hasher = blake3::Hasher::new_derive_key(CODE_CONTEXT);
    for part in [initiator, responder, initiator_nonce, responder_nonce] {
        hasher.update(part);
    }
    let mut prefix: [u8; 8] = [0; 8];
    hasher.finalize_xof().fill(&mut prefix);
    format!("{:08}", u64::from_be_bytes(prefix) % CODE_MODULUS)
}

#[cfg(test)]
mod tests {
    use tokio::io::{DuplexStream, duplex};

    use super::*;

    const BUFFER_BYTES: usize = 256;

    #[tokio::test]
    async fn both_sides_derive_the_same_eight_digit_code() -> Result<(), LinkError> {
        let (alice_side, bob_side): (DuplexStream, DuplexStream) = duplex(BUFFER_BYTES);
        let (mut alice_reader, mut alice_writer) = tokio::io::split(alice_side);
        let (mut bob_reader, mut bob_writer) = tokio::io::split(bob_side);
        let (alice, bob): (PublicKeyBytes, PublicKeyBytes) = ([1; 32], [2; 32]);
        let (alice_code, bob_code) = tokio::join!(
            initiate(&mut alice_writer, &mut alice_reader, &alice, &bob),
            respond(&mut bob_writer, &mut bob_reader, &bob, &alice),
        );
        let code: String = alice_code?;
        assert_eq!(code, bob_code?);
        assert_eq!(code.len(), 8);
        assert!(code.chars().all(|digit: char| digit.is_ascii_digit()));
        Ok(())
    }

    #[tokio::test]
    async fn a_nonce_that_breaks_its_commitment_is_rejected() -> Result<(), LinkError> {
        let (attacker_side, bob_side): (DuplexStream, DuplexStream) = duplex(BUFFER_BYTES);
        let (mut attacker_reader, mut attacker_writer) = tokio::io::split(attacker_side);
        let (mut bob_reader, mut bob_writer) = tokio::io::split(bob_side);
        let attacker = async {
            attacker_writer.write_all(&commitment(&[7; 32])).await?;
            read_nonce(&mut attacker_reader).await?;
            attacker_writer.write_all(&[8; 32]).await
        };
        let (attack, outcome) = tokio::join!(
            attacker,
            respond(&mut bob_writer, &mut bob_reader, &[2; 32], &[9; 32]),
        );
        attack?;
        assert!(outcome.is_err());
        Ok(())
    }
}
