//! `android.database.Cursor`.

use core::ops::Deref;

use oxidroid_jni::{Class, ClassCell, Env, Error, Is, JString, Local, Method, Object};

/// `public interface android.database.Cursor`: the rows of an answer; it stands before the first.
#[repr(transparent)]
pub struct Cursor(Object);

// SAFETY: generated from `android/database/Cursor.class`: `#[repr(transparent)]` over `Object`, its
// superclass; its own cell.
unsafe impl Class for Cursor {
    const NAME: &'static str = "android/database/Cursor";
    type Super = Object;
    fn cell() -> &'static ClassCell {
        static CELL: ClassCell = ClassCell::new(Cursor::NAME);
        &CELL
    }
}

// SAFETY: itself.
unsafe impl Is<Cursor> for Cursor {}

impl Deref for Cursor {
    type Target = Object;
    fn deref(&self) -> &Object {
        &self.0
    }
}

impl Cursor {
    /// `boolean moveToFirst()`.
    pub fn move_to_first<'l>(&self, env: &mut Env<'l>) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("moveToFirst");
        env.call::<Cursor, _, _>(self, &M, ())
    }

    /// `@IntRange(from=0xffffffff) int getColumnIndex(String columnName)`: -1 where there is no
    /// such column.
    pub fn get_column_index<'l>(
        &self,
        env: &mut Env<'l>,
        column_name: Option<&JString>,
    ) -> Result<i32, Error<'l>> {
        static M: Method = Method::new("getColumnIndex");
        env.call::<Cursor, _, _>(self, &M, (column_name,))
    }

    /// `boolean isNull(@IntRange(from=0) int columnIndex)`.
    pub fn is_null<'l>(&self, env: &mut Env<'l>, column_index: i32) -> Result<bool, Error<'l>> {
        static M: Method = Method::new("isNull");
        env.call::<Cursor, _, _>(self, &M, (column_index,))
    }

    /// `String getString(@IntRange(from=0) int columnIndex)`.
    pub fn get_string<'l>(
        &self,
        env: &mut Env<'l>,
        column_index: i32,
    ) -> Result<Option<Local<'l, JString>>, Error<'l>> {
        static M: Method = Method::new("getString");
        env.call::<Cursor, _, _>(self, &M, (column_index,))
    }

    /// `long getLong(@IntRange(from=0) int columnIndex)`.
    pub fn get_long<'l>(&self, env: &mut Env<'l>, column_index: i32) -> Result<i64, Error<'l>> {
        static M: Method = Method::new("getLong");
        env.call::<Cursor, _, _>(self, &M, (column_index,))
    }

    /// `void close()`.
    pub fn close<'l>(&self, env: &mut Env<'l>) -> Result<(), Error<'l>> {
        static M: Method = Method::new("close");
        env.call::<Cursor, _, _>(self, &M, ())
    }
}
