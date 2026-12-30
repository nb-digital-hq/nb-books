-- V49: las frases del audio preparado y por dónde se va escuchando.
--
-- # Por qué frases, si ya hay marcas
--
-- Porque una marca es un fragmento de hasta 1.920 caracteres: casi dos minutos
-- de voz. Sirve para mover el lector y no para iluminar lo que se está diciendo.
-- La frase es la unidad que se oye, y al preparar el audio se sintetiza frase a
-- frase, así que su tiempo se **mide** y no se reparte a ojo.
--
-- # Por qué se guarda el texto
--
-- Porque la vista de escucha enseña el texto sin abrir el documento, que puede
-- estar en un disco desconectado. Un libro son unos cientos de kilobytes de texto
-- junto a decenas de megabytes de audio, y se va con él: es derivado.
--
-- # Lo preparado antes de esta versión
--
-- No tiene frases. Sigue sonando y siguiendo el texto por fragmentos; la vista lo
-- dice y ofrece prepararlo de nuevo.

CREATE TABLE audio_lines (
    section_id TEXT NOT NULL REFERENCES audio_sections(id) ON DELETE CASCADE,
    -- El orden en que se dicen.
    ordinal    INTEGER NOT NULL,
    -- La marca a la que pertenece, que es la que tiene el Locator (ADR-004).
    mark       INTEGER NOT NULL,
    start_ms   INTEGER NOT NULL,
    end_ms     INTEGER NOT NULL,
    text       TEXT NOT NULL,
    -- Si con ella empieza un párrafo o un título.
    paragraph  INTEGER NOT NULL DEFAULT 0 CHECK (paragraph IN (0, 1)),

    PRIMARY KEY (section_id, ordinal),
    CHECK (start_ms >= 0 AND end_ms >= start_ms)
) STRICT;

-- Los capítulos, situados en el audio. Salen del índice del documento y se guardan
-- para que estén aunque el documento no: en un disco desconectado, o en el
-- teléfono. Lo preparado antes de esta versión los recibe al abrirlo.
CREATE TABLE audio_chapters (
    section_id TEXT NOT NULL REFERENCES audio_sections(id) ON DELETE CASCADE,
    ordinal    INTEGER NOT NULL,
    title      TEXT NOT NULL,
    start_ms   INTEGER NOT NULL,
    end_ms     INTEGER NOT NULL,

    PRIMARY KEY (section_id, ordinal),
    CHECK (start_ms >= 0 AND end_ms >= start_ms)
) STRICT;

-- Por dónde se va escuchando cada audiolibro.
--
-- Va por edición y alcance, y no por preparación, porque prepararlo de nuevo con
-- otra voz crea otra preparación y nadie espera volver al principio por eso. La
-- posición de verdad es `anchor`, un Locator (ADR-004); `position_ms` solo vale
-- dentro del audio con el que se apuntó, que es `section_id`.
CREATE TABLE audio_listening (
    edition_id  TEXT NOT NULL REFERENCES editions(id) ON DELETE CASCADE,
    scope_key   TEXT NOT NULL,
    section_id  TEXT REFERENCES audio_sections(id) ON DELETE SET NULL,
    anchor      TEXT NOT NULL,
    position_ms INTEGER NOT NULL CHECK (position_ms >= 0),
    -- Si se llegó al final. Volver a escuchar lo quita.
    finished    INTEGER NOT NULL DEFAULT 0 CHECK (finished IN (0, 1)),
    updated_at  TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),

    PRIMARY KEY (edition_id, scope_key),
    CHECK (json_valid(anchor) AND json_type(anchor) = 'object')
) STRICT;

CREATE INDEX idx_audio_listening_updated ON audio_listening(updated_at DESC);
CREATE INDEX idx_audio_listening_section ON audio_listening(section_id);
