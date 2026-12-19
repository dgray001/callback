use std::io::{Error, ErrorKind};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

const MAX_ENTRIES: u32 = 4096;
const MAX_ID_BYTES: u16 = 256;
const MAX_MESSAGE_BYTES: u32 = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SyncEntry {
    pub(crate) document_id: String,
    pub(crate) message: Vec<u8>,
}

pub(crate) async fn write_batch(
    writer: &mut (impl AsyncWrite + Unpin),
    entries: &[SyncEntry],
) -> Result<(), Error> {
    writer
        .write_u32(length_within(entries.len(), MAX_ENTRIES)?)
        .await?;
    for entry in entries {
        let id_length: u16 = u16::try_from(entry.document_id.len())
            .ok()
            .filter(|length| *length <= MAX_ID_BYTES)
            .ok_or_else(|| invalid("document id too long"))?;
        writer.write_u16(id_length).await?;
        writer.write_all(entry.document_id.as_bytes()).await?;
        writer
            .write_u32(length_within(entry.message.len(), MAX_MESSAGE_BYTES)?)
            .await?;
        writer.write_all(&entry.message).await?;
    }
    writer.flush().await
}

pub(crate) async fn read_batch(
    reader: &mut (impl AsyncRead + Unpin),
) -> Result<Option<Vec<SyncEntry>>, Error> {
    let count: u32 = match reader.read_u32().await {
        Ok(count) => count,
        Err(error) if error.kind() == ErrorKind::UnexpectedEof => return Ok(None),
        Err(error) => return Err(error),
    };
    if count > MAX_ENTRIES {
        return Err(invalid("too many entries"));
    }
    let mut entries: Vec<SyncEntry> = Vec::new();
    for _ in 0..count {
        let id_length: u16 = reader.read_u16().await?;
        if id_length > MAX_ID_BYTES {
            return Err(invalid("document id too long"));
        }
        let id_bytes: Vec<u8> = read_exactly(reader, usize::from(id_length)).await?;
        let document_id: String =
            String::from_utf8(id_bytes).map_err(|_| invalid("document id is not utf-8"))?;
        let message_length: u32 = reader.read_u32().await?;
        if message_length > MAX_MESSAGE_BYTES {
            return Err(invalid("message too large"));
        }
        let message_length: usize =
            usize::try_from(message_length).map_err(|_| invalid("message too large"))?;
        let message: Vec<u8> = read_exactly(reader, message_length).await?;
        entries.push(SyncEntry {
            document_id,
            message,
        });
    }
    Ok(Some(entries))
}

async fn read_exactly(
    reader: &mut (impl AsyncRead + Unpin),
    length: usize,
) -> Result<Vec<u8>, Error> {
    let mut buffer: Vec<u8> = vec![0; length];
    reader.read_exact(&mut buffer).await?;
    Ok(buffer)
}

fn length_within(length: usize, maximum: u32) -> Result<u32, Error> {
    u32::try_from(length)
        .ok()
        .filter(|length| *length <= maximum)
        .ok_or_else(|| invalid("length over protocol limit"))
}

fn invalid(reason: &'static str) -> Error {
    Error::new(ErrorKind::InvalidData, reason)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn batches_round_trip_and_end_of_stream_reads_as_none() -> Result<(), Error> {
        let (mut writer, mut reader) = tokio::io::duplex(1024);
        let entries: Vec<SyncEntry> = vec![
            SyncEntry {
                document_id: "shopping/shared".to_owned(),
                message: vec![1, 2, 3],
            },
            SyncEntry {
                document_id: "fitness/log".to_owned(),
                message: Vec::new(),
            },
        ];
        write_batch(&mut writer, &entries).await?;
        write_batch(&mut writer, &[]).await?;
        drop(writer);
        assert_eq!(read_batch(&mut reader).await?, Some(entries));
        assert_eq!(read_batch(&mut reader).await?, Some(Vec::new()));
        assert_eq!(read_batch(&mut reader).await?, None);
        Ok(())
    }

    #[tokio::test]
    async fn oversized_entry_counts_are_rejected() -> Result<(), Error> {
        let (mut writer, mut reader) = tokio::io::duplex(64);
        writer.write_u32(MAX_ENTRIES + 1).await?;
        assert!(read_batch(&mut reader).await.is_err());
        Ok(())
    }
}
