//! A file seen in another order: the disk of a phone, or a partition of it, as runs of a file and runs of one repeated word.
//! Nothing is copied to put them in order.

use std::cell::RefCell;
use std::io::{Read, Seek, SeekFrom};
use std::rc::Rc;

use wasmshim_linux_erofs::Source;

/// Where the bytes of a run come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum From {
    /// The file, at this offset.
    File(u64),
    /// Four bytes, again and again.
    Fill([u8; 4]),
}

/// So many bytes, the first of them at `at`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    at: u64,
    size: u64,
    from: From,
}

/// The runs of a file, one after another.
#[derive(Debug)]
pub(crate) struct Pieces<F> {
    file: Rc<RefCell<F>>,
    /// Each begins where the one before it ends.
    runs: Vec<Run>,
    size: u64,
}

impl<F: Read + Seek> Pieces<F> {
    /// None of `file` yet.
    pub(crate) fn none(file: Rc<RefCell<F>>) -> Pieces<F> {
        Pieces {
            file,
            runs: Vec::new(),
            size: 0,
        }
    }

    /// The `size` bytes of `file` from `at` on.
    pub(crate) fn of(file: Rc<RefCell<F>>, at: u64, size: u64) -> Option<Pieces<F>> {
        let mut pieces = Pieces::none(file);
        pieces.add(size, From::File(at))?;
        Some(pieces)
    }

    /// Adds a run at the end; `None` if no file is so large.
    pub(crate) fn add(&mut self, size: u64, from: From) -> Option<()> {
        let end = self.size.checked_add(size)?;
        if let From::File(at) = from {
            at.checked_add(size)?;
        }
        if size > 0 {
            let at = self.size;
            self.runs.push(Run { at, size, from });
        }
        self.size = end;
        Some(())
    }

    /// An empty one of the same file, for [`Pieces::take`].
    pub(crate) fn beside(&self) -> Pieces<F> {
        Pieces::none(self.file.clone())
    }

    /// Adds at the end what `other`, of the same file, has in the `size` bytes from `at` on; `None` if it has not so many.
    pub(crate) fn take(&mut self, other: &Pieces<F>, at: u64, size: u64) -> Option<()> {
        let end = at.checked_add(size)?;
        if end > other.size {
            return None;
        }
        for (run, from, to) in other.within(at, end) {
            let from_there = match run.from {
                From::File(start) => From::File(start + (from - run.at)),
                // A partition begins at a sector, so the word is never cut.
                From::Fill(word) => From::Fill(word),
            };
            self.add(to - from, from_there)?;
        }
        Some(())
    }

    /// The runs that have a part between `at` and `end`, each with where that part begins and ends.
    fn within(&self, at: u64, end: u64) -> impl Iterator<Item = (&Run, u64, u64)> {
        let first = self.runs.partition_point(|run| run.at + run.size <= at);
        let runs = self.runs.iter().skip(first);
        runs.take_while(move |run| run.at < end)
            .map(move |run| (run, run.at.max(at), (run.at + run.size).min(end)))
    }

    /// `N` bytes at `at`.
    pub(crate) fn bytes<const N: usize>(&self, at: u64) -> Option<[u8; N]> {
        let mut bytes = [0; N];
        self.read_at(at, &mut bytes).then_some(bytes)
    }

    /// The number of four bytes at `at`, the lowest first.
    pub(crate) fn u32(&self, at: u64) -> Option<u32> {
        self.bytes(at).map(u32::from_le_bytes)
    }

    /// The number of eight bytes at `at`, the lowest first.
    pub(crate) fn u64(&self, at: u64) -> Option<u64> {
        self.bytes(at).map(u64::from_le_bytes)
    }
}

impl<F: Read + Seek> Source for Pieces<F> {
    fn size(&self) -> u64 {
        self.size
    }

    fn read_at(&self, offset: u64, buf: &mut [u8]) -> bool {
        let Some(end) = offset.checked_add(buf.len() as u64) else {
            return false;
        };
        if end > self.size {
            return false;
        }
        for (run, from, to) in self.within(offset, end) {
            // Both lie within `buf`, whose size is a `usize`.
            let part = (from - offset) as usize..(to - offset) as usize;
            let Some(part) = buf.get_mut(part) else {
                return false;
            };
            match run.from {
                From::File(start) => {
                    let mut file = self.file.borrow_mut();
                    let there = file.seek(SeekFrom::Start(start + (from - run.at)));
                    if there.and_then(|_| file.read_exact(part)).is_err() {
                        return false;
                    }
                }
                From::Fill(word) => {
                    let first = ((from - run.at) % 4) as usize;
                    let words = word.iter().cycle().skip(first);
                    part.iter_mut()
                        .zip(words)
                        .for_each(|(to, from)| *to = *from);
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::io::Cursor;
    use std::rc::Rc;

    use super::{From, Pieces, Source};

    fn read(pieces: &Pieces<Cursor<Vec<u8>>>, at: u64, size: usize) -> Option<Vec<u8>> {
        let mut bytes = vec![0xee; size];
        pieces.read_at(at, &mut bytes).then_some(bytes)
    }

    #[test]
    fn runs_are_read_as_one() {
        let file = Rc::new(RefCell::new(Cursor::new(b"0123456789".to_vec())));
        let mut disk = Pieces::none(file);
        disk.add(3, From::File(5)).unwrap();
        disk.add(8, From::Fill(*b"abcd")).unwrap();
        disk.add(2, From::File(0)).unwrap();
        assert_eq!(disk.size(), 13);
        assert_eq!(read(&disk, 0, 13).unwrap(), b"567abcdabcd01");
        assert_eq!(read(&disk, 4, 3).unwrap(), b"bcd");
        assert_eq!(read(&disk, 12, 2), None);

        let mut part = disk.beside();
        part.take(&disk, 11, 2).unwrap();
        part.take(&disk, 1, 6).unwrap();
        assert_eq!(read(&part, 0, 8).unwrap(), b"0167abcd");
        assert!(part.take(&disk, 13, 1).is_none());
    }

    #[test]
    fn a_file_that_ends_early_is_no_bytes() {
        let file = Rc::new(RefCell::new(Cursor::new(vec![0; 4])));
        let disk = Pieces::of(file.clone(), 2, 4).unwrap();
        assert_eq!(read(&disk, 0, 4), None);
        assert!(Pieces::of(file, u64::MAX, 2).is_none());
    }
}
