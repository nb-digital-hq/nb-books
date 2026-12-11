-- ADR-017 / Hub: revisiones de recursos compartidos sin romper la tabla de preferencias.
CREATE TABLE resource_revisions (
    resource TEXT PRIMARY KEY,
    sequence INTEGER NOT NULL CHECK (sequence BETWEEN 0 AND 9007199254740991)
) STRICT;

INSERT INTO resource_revisions (resource, sequence) VALUES ('backup_frequency', 0);
