"""
make_datasets.py
Creates the synthetic practice datasets used in the Data Science notes.
All data is made up (simulated) but follows real biological patterns.
Run once:  python make_datasets.py
"""
import sqlite3
import numpy as np
import pandas as pd

rng = np.random.default_rng(42)          # fixed seed: everyone gets the same data

# ------------------------------------------------------------------
# 1. expression.csv  -- gene expression (log2 scale) for 120 samples
# ------------------------------------------------------------------
genes = ["TP53", "BRCA1", "MYC", "EGFR", "KRAS", "GAPDH", "ACTB", "CDKN2A",
         "ERBB2", "VEGFA", "MKI67", "ESR1", "PTEN", "CCND1", "BCL2",
         "CDH1", "VIM", "FOXA1", "GATA3", "KRT18"]
n = 120
condition = np.array(["Tumour"] * 60 + ["Normal"] * 60)
rng.shuffle(condition)
expr = rng.normal(loc=8.0, scale=1.0, size=(n, len(genes)))
expr[:, genes.index("GAPDH")] = rng.normal(11.5, 0.3, n)    # housekeeping: high, stable
expr[:, genes.index("ACTB")] = rng.normal(12.0, 0.3, n)
shift = {"MYC": 1.2, "MKI67": 1.5, "ERBB2": 0.8, "VEGFA": 0.6, "CCND1": 0.7,
         "PTEN": -0.9, "CDKN2A": -0.6}                       # tumour vs normal differences
tumour = condition == "Tumour"
for g, d in shift.items():
    expr[tumour, genes.index(g)] += d
# MYC drives MKI67 a little (a correlation to discover)
expr[:, genes.index("MKI67")] += 0.5 * (expr[:, genes.index("MYC")] - 8)

meta = pd.DataFrame({
    "sample_id": [f"S{i:03d}" for i in range(1, n + 1)],
    "condition": condition,
    "age": rng.integers(25, 80, n).astype(float),
    "sex": rng.choice(["F", "M"], n),
    "batch": rng.choice(["A", "B", "C"], n),
})
expression = pd.concat([meta, pd.DataFrame(expr.round(3), columns=genes)], axis=1)

# Add realistic problems for the cleaning lessons
for g, i in [("TP53", 5), ("EGFR", 17), ("BCL2", 33), ("ESR1", 48), ("TP53", 71), ("VIM", 90)]:
    expression.loc[i, g] = np.nan
expression.loc[[12, 64], "age"] = np.nan
expression.loc[[3, 40, 99], "sex"] = ["female", "male", "Female"]
expression = pd.concat([expression, expression.iloc[[7, 25, 58]]], ignore_index=True)  # 3 duplicates
expression.to_csv("expression.csv", index=False)

# ------------------------------------------------------------------
# 2. proteins.csv  -- protein properties and melting temperature
# ------------------------------------------------------------------
m = 300
organisms = rng.choice(["Human", "Mouse", "E. coli", "T. thermophilus"], m, p=[0.4, 0.25, 0.25, 0.1])
length = rng.integers(80, 1200, m)
gravy = rng.normal(-0.3, 0.4, m).clip(-2, 1.5)            # hydrophobicity score
pI = rng.normal(6.8, 1.5, m).clip(3.5, 11.5)
location = rng.choice(["Cytoplasm", "Nucleus", "Membrane", "Secreted"], m, p=[0.4, 0.25, 0.2, 0.15])
gravy[location == "Membrane"] += 0.6                       # membrane proteins are more hydrophobic
tm = (50 + 4.0 * gravy - 0.004 * length + 15 * (organisms == "T. thermophilus")
      + rng.normal(0, 2.5, m))
proteins = pd.DataFrame({
    "protein_id": [f"P{i:04d}" for i in range(1, m + 1)],
    "organism": organisms,
    "length_aa": length,
    "mol_weight_kda": (length * 0.110 + rng.normal(0, 1.5, m)).round(2),
    "isoelectric_point": pI.round(2),
    "gravy": gravy.round(3),
    "location": location,
    "melting_temp_c": tm.round(2),
})
proteins.to_csv("proteins.csv", index=False)

# ------------------------------------------------------------------
# 3. cells.csv  -- single-cell style marker expression, 3 hidden cell types
# ------------------------------------------------------------------
markers = ["CD3E", "CD8A", "CD19", "MS4A1", "CD14", "LYZ", "NKG7", "ACTB"]
profiles = {
    "T cell":   [6, 5, 1, 1, 1, 2, 2, 9],
    "B cell":   [1, 1, 6, 6, 1, 2, 1, 9],
    "Monocyte": [1, 1, 1, 1, 6, 7, 1, 9],
}
rows, labels = [], []
for cell_type, size in [("T cell", 120), ("B cell", 90), ("Monocyte", 90)]:
    rows.append(rng.normal(profiles[cell_type], 0.9, size=(size, len(markers))))
    labels += [cell_type] * size
cells = pd.DataFrame(np.vstack(rows).clip(0).round(3), columns=markers)
cells.insert(0, "cell_id", [f"C{i:04d}" for i in range(1, len(cells) + 1)])
cells["true_type"] = labels               # hidden answer, used only to check clustering
cells = cells.sample(frac=1, random_state=1).reset_index(drop=True)
cells.to_csv("cells.csv", index=False)

# ------------------------------------------------------------------
# 4. sequences.fasta  -- short DNA sequences, half contain a TATA box
# ------------------------------------------------------------------
with open("sequences.fasta", "w") as f:
    for i in range(1, 13):
        seq = "".join(rng.choice(list("ACGT"), rng.integers(60, 121)))
        if i % 2 == 0:                     # plant the motif TATAAA in even sequences
            p = rng.integers(5, len(seq) - 10)
            seq = seq[:p] + "TATAAA" + seq[p + 6:]
        f.write(f">seq{i:02d} sample sequence {i}\n{seq}\n")

# ------------------------------------------------------------------
# 5. variants.db  -- SQLite database of genetic variants
# ------------------------------------------------------------------
gene_table = pd.DataFrame({
    "gene_id": range(1, 9),
    "symbol": ["TP53", "BRCA1", "BRCA2", "KRAS", "EGFR", "PIK3CA", "APC", "PTEN"],
    "chromosome": ["17", "17", "13", "12", "7", "3", "5", "10"],
})
sample_table = pd.DataFrame({
    "sample_id": [f"S{i:03d}" for i in range(1, 41)],
    "patient": [f"PT{(i + 1) // 2:02d}" for i in range(1, 41)],
    "tissue": ["Tumour" if i % 2 else "Normal" for i in range(1, 41)],
    "county": rng.choice(["Nairobi", "Kisumu", "Mombasa", "Nakuru", "Eldoret"], 40),
})
k = 400
w = np.where(sample_table["tissue"] == "Tumour", 2.0, 1.0)      # tumours carry more variants
v_samples = rng.choice(sample_table["sample_id"], k, p=w / w.sum())
variant_table = pd.DataFrame({
    "variant_id": range(1, k + 1),
    "sample_id": v_samples,
    "gene_id": rng.choice(gene_table["gene_id"], k, p=[0.22, 0.12, 0.1, 0.16, 0.12, 0.12, 0.1, 0.06]),
    "position": rng.integers(1_000_000, 90_000_000, k),
    "ref": rng.choice(list("ACGT"), k),
    "alt": rng.choice(list("ACGT"), k),
    "consequence": rng.choice(["missense", "synonymous", "nonsense", "frameshift", "splice"], k,
                              p=[0.45, 0.3, 0.1, 0.1, 0.05]),
    "quality": rng.normal(60, 20, k).clip(5, 99).round(1),
    "allele_freq": rng.beta(2, 5, k).round(3),
})
variant_table.loc[variant_table["ref"] == variant_table["alt"], "alt"] = "T"
variant_table.loc[(variant_table["ref"] == "T") & (variant_table["alt"] == "T"), "alt"] = "C"
con = sqlite3.connect("variants.db")
gene_table.to_sql("genes", con, index=False, if_exists="replace")
sample_table.to_sql("samples", con, index=False, if_exists="replace")
variant_table.to_sql("variants", con, index=False, if_exists="replace")
con.close()

print("Created: expression.csv, proteins.csv, cells.csv, sequences.fasta, variants.db")
