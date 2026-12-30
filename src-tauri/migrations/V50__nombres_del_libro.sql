-- V50: lo que la persona corrige de los nombres de un libro.
--
-- Los nombres, dónde salen y con quién se cruzan **no se guardan**: se calculan al
-- abrir el libro (`nb_books_lector::mundo`). Lo que sí se guarda es lo que solo sabe
-- quien lee: que dos nombres son la misma persona, o que uno no es un nombre.
--
-- `clave` es el nombre sin tildes y en minúsculas, no una posición: sigue valiendo
-- con otra edición del archivo y con otra letra. `une_a` nulo quiere decir que se
-- oculta.
CREATE TABLE ajustes_de_nombres (
    edition_id TEXT NOT NULL REFERENCES editions(id) ON DELETE CASCADE,
    clave      TEXT NOT NULL CHECK (length(trim(clave)) > 0),
    une_a      TEXT CHECK (une_a IS NULL OR (length(trim(une_a)) > 0 AND une_a <> clave)),

    PRIMARY KEY (edition_id, clave)
) STRICT, WITHOUT ROWID;

-- El teléfono los recibe dentro de la ficha del libro, así que cambiar uno es
-- cambiar la ficha.
CREATE TRIGGER trg_cambios_ajuste_de_nombre_alta AFTER INSERT ON ajustes_de_nombres BEGIN
    DELETE FROM registro_de_cambios WHERE entidad = 'edicion' AND clave = NEW.edition_id;
    INSERT INTO registro_de_cambios (entidad, clave) VALUES ('edicion', NEW.edition_id);
END;
CREATE TRIGGER trg_cambios_ajuste_de_nombre AFTER UPDATE ON ajustes_de_nombres BEGIN
    DELETE FROM registro_de_cambios WHERE entidad = 'edicion' AND clave = NEW.edition_id;
    INSERT INTO registro_de_cambios (entidad, clave) VALUES ('edicion', NEW.edition_id);
END;
-- Al borrar el libro entero sus ajustes caen con él: la ficha ya no existe y su
-- lápida la pone la baja de la edición.
CREATE TRIGGER trg_cambios_ajuste_de_nombre_baja AFTER DELETE ON ajustes_de_nombres
WHEN EXISTS (SELECT 1 FROM editions WHERE id = OLD.edition_id)
BEGIN
    DELETE FROM registro_de_cambios WHERE entidad = 'edicion' AND clave = OLD.edition_id;
    INSERT INTO registro_de_cambios (entidad, clave) VALUES ('edicion', OLD.edition_id);
END;
