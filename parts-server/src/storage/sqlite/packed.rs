//! Compression of what the SQLite backend stores (zstd): the JSON of parts, models and
//! history entries is written as a compressed BLOB when that is smaller, the rows of
//! earlier versions stay TEXT and are read as they are. Files are compressed when that
//! saves at least an eighth (macros, XML, text; not images or archives) and marked so.

use rusqlite::types::{Value, ValueRef};
use rusqlite::Connection;
use std::io;

/// Fast to write, about as small as the higher levels for JSON.
const LEVEL: i32 = 3;
/// Shorter texts stay plain: compressing them saves next to nothing.
const MIN_TEXT: usize = 256;

fn err(e: impl std::fmt::Display) -> io::Error {
    io::Error::other(format!("database: {e}"))
}

/// The stored form of a JSON text.
pub fn pack(text: String) -> io::Result<Value> {
    if text.len() < MIN_TEXT {
        return Ok(Value::Text(text));
    }
    let packed = zstd::bulk::compress(text.as_bytes(), LEVEL)?;
    Ok(if packed.len() < text.len() { Value::Blob(packed) } else { Value::Text(text) })
}

/// The JSON text of a stored value: TEXT as it is, a BLOB decompressed.
pub fn unpack(value: ValueRef<'_>) -> io::Result<String> {
    match value {
        ValueRef::Text(t) => String::from_utf8(t.to_vec()).map_err(err),
        ValueRef::Blob(b) => String::from_utf8(zstd::stream::decode_all(b)?).map_err(err),
        other => Err(err(format!("unexpected value of type {}", other.data_type()))),
    }
}

/// [`unpack`] of a column that may be NULL.
pub fn unpack_optional(value: ValueRef<'_>) -> io::Result<Option<String>> {
    match value {
        ValueRef::Null => Ok(None),
        v => unpack(v).map(Some),
    }
}

/// The compressed content of a file, if that saves at least an eighth.
pub fn pack_file(data: &[u8]) -> io::Result<Option<Vec<u8>>> {
    let packed = zstd::bulk::compress(data, LEVEL)?;
    Ok((packed.len() <= data.len() - data.len() / 8).then_some(packed))
}

/// The content of a stored file.
pub fn unpack_file(data: Vec<u8>, packed: bool) -> io::Result<Vec<u8>> {
    if packed {
        zstd::stream::decode_all(data.as_slice())
    } else {
        Ok(data)
    }
}

/// Compresses the rows earlier versions stored plain. Returns their number.
pub fn repack(conn: &Connection) -> io::Result<usize> {
    let mut n = 0;
    for (table, key, column) in [("parts", "number", "data"), ("parts", "number", "models"), ("history", "id", "part")] {
        let keys: Vec<Value> = {
            let mut stmt = conn.prepare(&format!("SELECT {key} FROM {table} WHERE typeof({column}) = 'text'")).map_err(err)?;
            let rows = stmt.query_map([], |r| r.get(0)).map_err(err)?;
            rows.collect::<Result<_, _>>().map_err(err)?
        };
        let tx = conn.unchecked_transaction().map_err(err)?;
        {
            let mut read = tx.prepare(&format!("SELECT {column} FROM {table} WHERE {key} = ?1")).map_err(err)?;
            let mut write = tx.prepare(&format!("UPDATE {table} SET {column} = ?2 WHERE {key} = ?1")).map_err(err)?;
            for k in keys {
                let text: String = read.query_row([&k], |r| r.get(0)).map_err(err)?;
                if let Value::Blob(packed) = pack(text)? {
                    write.execute(rusqlite::params![k, packed]).map_err(err)?;
                    n += 1;
                }
            }
        }
        tx.commit().map_err(err)?;
    }
    let ids: Vec<String> = {
        let mut stmt = conn.prepare("SELECT id FROM files WHERE packed = 0").map_err(err)?;
        let rows = stmt.query_map([], |r| r.get(0)).map_err(err)?;
        rows.collect::<Result<_, _>>().map_err(err)?
    };
    let tx = conn.unchecked_transaction().map_err(err)?;
    {
        let mut read = tx.prepare("SELECT data FROM files WHERE id = ?1").map_err(err)?;
        let mut write = tx.prepare("UPDATE files SET data = ?2, packed = 1 WHERE id = ?1").map_err(err)?;
        for id in ids {
            let data: Vec<u8> = read.query_row([&id], |r| r.get(0)).map_err(err)?;
            if let Some(packed) = pack_file(&data)? {
                write.execute(rusqlite::params![id, packed]).map_err(err)?;
                n += 1;
            }
        }
    }
    tx.commit().map_err(err)?;
    Ok(n)
}

#[cfg(test)]
mod tests;
