use std::io::{self, Write};

/// Write a sector-aligned record without copying its payload into a second
/// buffer on hosts with writev. Use the existing single contiguous write on
/// other hosts, where a file may not implement vectored writes efficiently.
pub(super) fn write_sectors(
    out: &mut impl Write,
    header: &[u8; 5],
    payload: &[u8],
    padding: usize,
) -> io::Result<()> {
    let used = header.len() + payload.len();
    let len = used + padding;
    if len <= super::SECTOR {
        // A single, small sector is cheaper with one plain write.
        let mut data = [0; super::SECTOR];
        data[..header.len()].copy_from_slice(header);
        data[header.len()..used].copy_from_slice(payload);
        return out.write_all(&data[..len]);
    }
    #[cfg(unix)]
    {
        static ZERO: [u8; super::SECTOR] = [0; super::SECTOR];
        let mut parts = [
            io::IoSlice::new(header),
            io::IoSlice::new(payload),
            io::IoSlice::new(&ZERO[..padding]),
        ];
        let mut pending = &mut parts[..];
        while !pending.is_empty() {
            match out.write_vectored(pending) {
                Ok(0) if pending.iter().all(|part| part.is_empty()) => return Ok(()),
                Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
                Ok(written) => io::IoSlice::advance_slices(&mut pending, written),
                Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
                Err(err) => return Err(err),
            }
        }
        Ok(())
    }
    #[cfg(not(unix))]
    {
        let mut data = Vec::with_capacity(header.len() + payload.len() + padding);
        data.extend_from_slice(header);
        data.extend_from_slice(payload);
        data.resize(data.len() + padding, 0);
        out.write_all(&data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_keeps_header_payload_and_zero_padding_across_short_writes() {
        #[derive(Default)]
        struct ShortWriter {
            interrupted: bool,
            bytes: Vec<u8>,
        }
        impl Write for ShortWriter {
            fn write(&mut self, data: &[u8]) -> io::Result<usize> {
                if !self.interrupted {
                    self.interrupted = true;
                    return Err(io::ErrorKind::Interrupted.into());
                }
                let count = data.len().min(2);
                self.bytes.extend_from_slice(&data[..count]);
                Ok(count)
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let mut sink = ShortWriter::default();
        write_sectors(&mut sink, &[0, 0, 0, 4, 2], &[1, 2, 3], 3).unwrap();
        assert_eq!(sink.bytes, [0, 0, 0, 4, 2, 1, 2, 3, 0, 0, 0]);
        let mut stub = ShortWriter::default();
        write_sectors(&mut stub, &[0, 0, 0, 1, 130], &[], 2).unwrap();
        assert_eq!(stub.bytes, [0, 0, 0, 1, 130, 0, 0]);

        let payload = vec![0xa7; super::super::SECTOR + 3];
        let mut big = ShortWriter::default();
        write_sectors(&mut big, &[0, 0, 16, 4, 2], &payload, 17).unwrap();
        assert_eq!(&big.bytes[..5], &[0, 0, 16, 4, 2]);
        assert_eq!(&big.bytes[5..5 + payload.len()], payload);
        assert_eq!(&big.bytes[5 + payload.len()..], &[0; 17]);
    }
}
