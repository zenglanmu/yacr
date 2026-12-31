//! Shared cursor, error and retention helpers for the typed proxy records.

use cad_domain::{CadError, CadResult, Point3};

use crate::{ReplayState, RetainedRecord};

pub(super) fn corrupt(message: &str) -> CadError {
    CadError::CorruptData(message.to_string())
}

pub(super) fn need<T>(value: Option<T>, what: &str) -> CadResult<T> {
    value.ok_or_else(|| {
        CadError::CorruptData(format!("proxy LwPolyline {what} is truncated or invalid"))
    })
}

pub(super) fn retain(
    state: &mut ReplayState,
    record_type: u32,
    name: &str,
    reason: &str,
    data: &[u8],
) {
    state.retained.push(RetainedRecord {
        record_type,
        name: name.to_string(),
        reason: reason.to_string(),
        data: data.to_vec(),
    });
    state.note_partial(reason);
}

/// A byte cursor over one record payload. Every fixed command must consume the
/// whole payload: a short read or trailing bytes is `CorruptData`.
pub(super) struct Input<'a> {
    pub(super) bytes: &'a [u8],
    pub(super) offset: usize,
}

impl<'a> Input<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Self {
        Input { bytes, offset: 0 }
    }

    pub(super) fn take<const N: usize>(&mut self) -> CadResult<[u8; N]> {
        let end = self
            .offset
            .checked_add(N)
            .ok_or_else(|| corrupt("proxy record offset overflows"))?;
        let slice = self
            .bytes
            .get(self.offset..end)
            .ok_or_else(|| corrupt("proxy record payload is truncated"))?;
        let mut value = [0u8; N];
        value.copy_from_slice(slice);
        self.offset = end;
        Ok(value)
    }

    pub(super) fn word(&mut self) -> CadResult<u32> {
        Ok(u32::from_le_bytes(self.take()?))
    }

    pub(super) fn number(&mut self) -> CadResult<f64> {
        let value = f64::from_le_bytes(self.take()?);
        if value.is_finite() {
            Ok(value)
        } else {
            Err(corrupt("proxy record contains a non-finite number"))
        }
    }

    pub(super) fn point(&mut self) -> CadResult<Point3> {
        Ok(Point3 {
            x: self.number()?,
            y: self.number()?,
            z: self.number()?,
        })
    }

    pub(super) fn flag(&mut self) -> CadResult<bool> {
        match self.word()? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(corrupt("proxy record has an invalid boolean flag")),
        }
    }

    /// Byte string: bytes up to a `0` terminator, then padded to a 4-byte
    /// boundary relative to the payload start (the upstream `byte_text`).
    pub(super) fn byte_text(&mut self) -> CadResult<&'a [u8]> {
        let bytes = self.bytes;
        let start = self.offset;
        loop {
            let byte = self.take::<1>()?[0];
            if byte == 0 {
                break;
            }
        }
        let end = self.offset - 1;
        while !self.offset.is_multiple_of(4) {
            self.take::<1>()?;
        }
        Ok(&bytes[start..end])
    }

    /// UTF-16LE unit string terminated by `0x0000`, then padded to a 4-byte
    /// boundary relative to the payload start.
    pub(super) fn unicode_text(&mut self) -> CadResult<String> {
        let mut units = Vec::new();
        loop {
            let unit = u16::from_le_bytes(self.take::<2>()?);
            if unit == 0 {
                break;
            }
            units.push(unit);
        }
        while !self.offset.is_multiple_of(4) {
            self.take::<1>()?;
        }
        String::from_utf16(&units).map_err(|_| corrupt("proxy record has invalid UTF-16 text"))
    }

    /// The remaining bytes, consuming them.
    pub(super) fn rest(&mut self) -> &'a [u8] {
        let bytes = self.bytes;
        let rest = bytes.get(self.offset..).unwrap_or_default();
        self.offset = bytes.len();
        rest
    }

    pub(super) fn finish(&self) -> CadResult<()> {
        if self.offset == self.bytes.len() {
            Ok(())
        } else {
            Err(corrupt("proxy record payload has trailing bytes"))
        }
    }
}

pub(super) fn read_point_count(input: &mut Input<'_>) -> CadResult<usize> {
    let count = input.word()? as usize;
    if count > input.bytes.len().saturating_sub(4) / 24 {
        return Err(corrupt("proxy point-list count exceeds the payload length"));
    }
    Ok(count)
}
