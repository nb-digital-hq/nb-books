//! Lo que la persona corrige del mundo de un libro: qué nombres son el mismo y
//! cuáles no lo son.
//!
//! El cálculo está en el motor de lectura ([`nb_books_lector::mundo`]), que comparten
//! el PC y el teléfono; aquí solo se guarda y se lee la corrección.

use rusqlite::Connection;

pub use nb_books_lector::mundo::{
    avanzar, clave, Ajuste, Ajustes, BookWorld, NameChange, Recorrido, WorldPassage,
    MAXIMO_DE_PASAJES,
};

use crate::error::{NbError, NbResult};

fn fallo(error: &rusqlite::Error) -> NbError {
    tracing::error!(error = %error, "fallo en las correcciones de los nombres");
    NbError::StorageFailure
}

/// Las correcciones de un libro.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la consulta falla.
pub fn ajustes(conn: &Connection, edition_id: &str) -> NbResult<Ajustes> {
    let mut stmt = conn
        .prepare("SELECT clave, une_a FROM ajustes_de_nombres WHERE edition_id = ?1")
        .map_err(|e| fallo(&e))?;
    let filas = stmt
        .query_map([edition_id], |f| {
            Ok((f.get::<_, String>(0)?, f.get::<_, Option<String>>(1)?))
        })
        .and_then(Iterator::collect::<rusqlite::Result<Vec<_>>>)
        .map_err(|e| fallo(&e))?;
    Ok(filas
        .into_iter()
        .map(|(clave, une_a)| (clave, une_a.map_or(Ajuste::Ocultar, Ajuste::Unir)))
        .collect())
}

/// Guarda una corrección.
///
/// # Errors
///
/// - [`NbError::Internal`] si el nombre está vacío o se une a sí mismo.
/// - [`NbError::StorageFailure`] si la escritura falla.
pub fn corregir(
    conn: &mut Connection,
    edition_id: &str,
    nombre: &str,
    cambio: &NameChange,
) -> NbResult<()> {
    let tx = crate::db::write_transaction(conn)?;
    if !aplicar(&tx, edition_id, nombre, cambio)? {
        return Err(NbError::Internal);
    }
    tx.commit().map_err(|e| fallo(&e))
}

/// Aplica una corrección dentro de una transacción. Falso si no se puede admitir.
///
/// # Errors
///
/// [`NbError::StorageFailure`] si la escritura falla.
pub(crate) fn aplicar(
    conn: &Connection,
    edition_id: &str,
    nombre: &str,
    cambio: &NameChange,
) -> NbResult<bool> {
    let previos = ajustes(conn, edition_id)?;
    let mut nuevos = previos.clone();
    if !nb_books_lector::mundo::corregir(&mut nuevos, nombre, cambio) {
        return Ok(false);
    }
    for clave in previos.keys().filter(|c| !nuevos.contains_key(*c)) {
        conn.execute(
            "DELETE FROM ajustes_de_nombres WHERE edition_id = ?1 AND clave = ?2",
            [edition_id, clave],
        )
        .map_err(|e| fallo(&e))?;
    }
    for (clave, ajuste) in nuevos.iter().filter(|(c, a)| previos.get(*c) != Some(*a)) {
        let une_a = match ajuste {
            Ajuste::Unir(otra) => Some(otra),
            Ajuste::Ocultar => None,
        };
        conn.execute(
            "INSERT INTO ajustes_de_nombres (edition_id, clave, une_a) VALUES (?1, ?2, ?3)
             ON CONFLICT (edition_id, clave) DO UPDATE SET une_a = excluded.une_a",
            rusqlite::params![edition_id, clave, une_a],
        )
        .map_err(|e| fallo(&e))?;
    }
    Ok(true)
}
