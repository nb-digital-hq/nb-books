-- V51: al terminar de indexar un libro cambia su ficha.
--
-- La ficha que recibe el teléfono dice lo largo que es el libro, y eso se mide por los
-- fragmentos del índice de búsqueda. El índice se hace en segundo plano, después de
-- importar: sin esto, un teléfono que sincronice entre medias se quedaría sin saberlo
-- hasta que cambiara otra cosa del libro.
--
-- Contrato: docs/architecture/mobile-contract.md, sección 4.
CREATE TRIGGER trg_cambios_edicion_indexada AFTER UPDATE OF state ON search_status
WHEN NEW.state = 'searchable'
BEGIN
    DELETE FROM registro_de_cambios WHERE entidad = 'edicion' AND clave = NEW.edition_id;
    INSERT INTO registro_de_cambios (entidad, clave) VALUES ('edicion', NEW.edition_id);
END;
