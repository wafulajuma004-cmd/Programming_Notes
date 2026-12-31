-- Each migration runs once, in file-name order. sqlx records which ones
-- have run in its own _sqlx_migrations table.
CREATE TABLE variants (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    chrom       TEXT    NOT NULL,
    pos         INTEGER NOT NULL CHECK (pos > 0),
    ref_allele  TEXT    NOT NULL,
    alt_allele  TEXT    NOT NULL,
    gene        TEXT,
    UNIQUE (chrom, pos, ref_allele, alt_allele)
);
