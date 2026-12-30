-- V52: una materia por etiqueta.
--
-- Muchos EPUB traen todas sus materias en un solo `dc:subject` separado por comas
-- («Novela, Fantástico, Infantil»), y cada combinación acababa siendo una materia aparte:
-- el libro no salía ni en Novela ni en Fantástico. Aquí se separan las que ya estaban; las
-- nuevas las separa `Subject::separar` al importar, con la misma regla.
--
-- No toda coma separa materias: «Historia, 1939-1945», «Tolkien, J. R. R.» o «Kings and
-- rulers, in literature» son una sola. Con cifras, puntos, `--` o un trozo que empieza en
-- minúscula se dejan como están. Las etiquetas que escribe la persona llevan otro esquema
-- y no se tocan.
CREATE TABLE partes_de_materia (
    subject_id TEXT NOT NULL,
    parte      TEXT NOT NULL
) STRICT;

WITH RECURSIVE trozos (id, parte, resto) AS (
    SELECT id, '', replace(label, ';', ',') || ','
      FROM subjects
     WHERE scheme = 'local'
       AND (instr(label, ',') > 0 OR instr(label, ';') > 0)
       AND label NOT GLOB '*[0-9]*'
       AND instr(label, '.') = 0
       AND instr(label, '--') = 0
    UNION ALL
    SELECT id, trim(substr(resto, 1, instr(resto, ',') - 1)), substr(resto, instr(resto, ',') + 1)
      FROM trozos
     WHERE resto <> ''
)
INSERT INTO partes_de_materia (subject_id, parte)
SELECT DISTINCT id, parte FROM trozos WHERE parte <> '';

DELETE FROM partes_de_materia
 WHERE subject_id IN (SELECT subject_id FROM partes_de_materia WHERE parte GLOB '[a-zà-öø-ÿ]*')
    OR subject_id IN (SELECT subject_id FROM partes_de_materia GROUP BY subject_id HAVING count(*) < 2);

INSERT OR IGNORE INTO subjects (scheme, label)
SELECT DISTINCT 'local', parte FROM partes_de_materia;

-- Un teléfono que recibía una de estas materias sigue recibiendo los mismos libros, ni uno
-- más: pasan a estar elegidos uno a uno.
INSERT OR IGNORE INTO seleccion_de_dispositivos (dispositivo_id, tipo, clave)
SELECT s.dispositivo_id, 'edicion', es.edition_id
  FROM seleccion_de_dispositivos s
  JOIN edition_subjects es ON es.subject_id = s.clave
 WHERE s.tipo = 'materia' AND s.clave IN (SELECT subject_id FROM partes_de_materia);

DELETE FROM seleccion_de_dispositivos
 WHERE tipo = 'materia' AND clave IN (SELECT subject_id FROM partes_de_materia);

INSERT OR IGNORE INTO edition_subjects (edition_id, subject_id)
SELECT es.edition_id, nueva.id
  FROM edition_subjects es
  JOIN partes_de_materia p ON p.subject_id = es.subject_id
  JOIN subjects nueva ON nueva.scheme = 'local' AND nueva.label = p.parte;

DELETE FROM edition_subjects WHERE subject_id IN (SELECT subject_id FROM partes_de_materia);
DELETE FROM subjects WHERE id IN (SELECT subject_id FROM partes_de_materia);

DROP TABLE partes_de_materia;
