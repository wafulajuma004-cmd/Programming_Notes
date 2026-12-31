ALTER TABLE variants ADD COLUMN significance TEXT NOT NULL DEFAULT 'uncertain';
CREATE INDEX idx_variants_gene ON variants (gene);
