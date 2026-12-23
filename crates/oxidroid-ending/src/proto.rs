//! A protobuf message read field by field, as far as a tombstone needs it. Any bytes may come: what
//! is no field ends the message.

/// A field's value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Value<'a> {
    /// A number.
    Number(u64),
    /// A text, bytes or a message.
    Bytes(&'a [u8]),
    /// Of a width nothing here is read in.
    Fixed,
}

/// The fields of a message, in their order: each its number and its value.
#[derive(Clone, Copy)]
pub(crate) struct Fields<'a>(pub(crate) &'a [u8]);

impl<'a> Fields<'a> {
    fn varint(&mut self) -> Option<u64> {
        let mut value = 0_u64;
        for shift in (0..64).step_by(7) {
            let (&byte, rest) = self.0.split_first()?;
            self.0 = rest;
            value |= u64::from(byte & 0x7f) << shift;
            if byte & 0x80 == 0 {
                return Some(value);
            }
        }
        None
    }

    fn take(&mut self, len: u64) -> Option<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(usize::try_from(len).ok()?)?;
        self.0 = rest;
        Some(taken)
    }

    fn field(&mut self) -> Option<(u64, Value<'a>)> {
        let key = self.varint()?;
        let value = match key & 7 {
            0 => Value::Number(self.varint()?),
            1 => self.take(8).map(|_| Value::Fixed)?,
            2 => {
                let len = self.varint()?;
                Value::Bytes(self.take(len)?)
            }
            5 => self.take(4).map(|_| Value::Fixed)?,
            _ => return None,
        };
        Some((key >> 3, value))
    }

    /// The number of field `n`, 0 when it is not there, as protobuf has it.
    pub(crate) fn number(self, n: u64) -> u64 {
        self.filter_map(|(at, v)| match v {
            Value::Number(v) if at == n => Some(v),
            _ => None,
        })
        .last()
        .unwrap_or(0)
    }

    /// Every one of field `n` that is text, bytes or a message.
    pub(crate) fn all(self, n: u64) -> impl Iterator<Item = &'a [u8]> {
        self.filter_map(move |(at, v)| match v {
            Value::Bytes(v) if at == n => Some(v),
            _ => None,
        })
    }

    /// The text of field `n`, empty when it is not there.
    pub(crate) fn text(self, n: u64) -> String {
        let last = self.all(n).last().unwrap_or_default();
        String::from_utf8_lossy(last).into_owned()
    }

    /// The message of field `n`, an empty one when it is not there.
    pub(crate) fn message(self, n: u64) -> Fields<'a> {
        Fields(self.all(n).last().unwrap_or_default())
    }
}

impl<'a> Iterator for Fields<'a> {
    type Item = (u64, Value<'a>);
    fn next(&mut self) -> Option<Self::Item> {
        let field = self.field();
        if field.is_none() {
            self.0 = &[];
        }
        field
    }
}
