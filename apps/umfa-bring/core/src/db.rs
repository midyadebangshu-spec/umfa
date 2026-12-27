//! Just enough of SQLite to read Firefox's bookmarks, through the system's own
//! library.

use std::ffi::{c_char, c_int, c_void, CString};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr::{null, null_mut};

#[link(name = "sqlite3")]
extern "C" {
    fn sqlite3_open_v2(file: *const c_char, db: *mut *mut c_void, flags: c_int, vfs: *const c_char) -> c_int;
    fn sqlite3_close(db: *mut c_void) -> c_int;
    fn sqlite3_prepare_v2(db: *mut c_void, sql: *const c_char, len: c_int, statement: *mut *mut c_void, rest: *mut *const c_char) -> c_int;
    fn sqlite3_step(statement: *mut c_void) -> c_int;
    fn sqlite3_column_count(statement: *mut c_void) -> c_int;
    fn sqlite3_column_text(statement: *mut c_void, column: c_int) -> *const u8;
    fn sqlite3_column_bytes(statement: *mut c_void, column: c_int) -> c_int;
    fn sqlite3_finalize(statement: *mut c_void) -> c_int;
}

const OK: c_int = 0;
const ROW: c_int = 100;
const DONE: c_int = 101;
const READ_WRITE: c_int = 2;
const CREATE: c_int = 4;

/// Runs one statement and gives its rows, each value as text; None where it could
/// not. Opening may change a database, so give this only a copy of anyone's
pub fn rows(file: &Path, sql: &str) -> Option<Vec<Vec<Option<String>>>> {
    query(file, sql, READ_WRITE)
}

/// The same, making the database if there is none
pub(crate) fn make(file: &Path, sql: &str) -> Option<()> {
    query(file, sql, READ_WRITE | CREATE).map(|_| ())
}

fn query(file: &Path, sql: &str, flags: c_int) -> Option<Vec<Vec<Option<String>>>> {
    let file = CString::new(file.as_os_str().as_bytes()).ok()?;
    let sql = CString::new(sql).ok()?;
    // SAFETY: the pointers given are to values that outlive the calls, and what
    // SQLite hands back is read before the statement moves on or is closed
    unsafe {
        let (mut db, mut statement) = (null_mut(), null_mut());
        let mut found = None;
        if sqlite3_open_v2(file.as_ptr(), &mut db, flags, null()) == OK && sqlite3_prepare_v2(db, sql.as_ptr(), -1, &mut statement, null_mut()) == OK {
            let mut rows = Vec::new();
            loop {
                match sqlite3_step(statement) {
                    ROW => rows.push(
                        (0..sqlite3_column_count(statement))
                            .map(|column| {
                                let text = sqlite3_column_text(statement, column);
                                let len = sqlite3_column_bytes(statement, column);
                                (!text.is_null()).then(|| String::from_utf8_lossy(std::slice::from_raw_parts(text, len as usize)).into_owned())
                            })
                            .collect(),
                    ),
                    DONE => break found = Some(rows),
                    _ => break,
                }
            }
        }
        sqlite3_finalize(statement);
        sqlite3_close(db);
        found
    }
}
