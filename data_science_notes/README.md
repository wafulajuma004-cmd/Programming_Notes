# Data science notes: essential concepts with bioinformatics examples

Wafula Juma · December 2026

> **Companion notes:** [Statistical analysis with statsmodels](../statsmodels_notes/) — regression summaries, assumption checks, ANOVA, logistic and count models, mixed effects, multiple testing correction, power analysis and time series. The Word and PDF versions, the worked notebook and the datasets are all in `../statsmodels_notes/`.

## Introduction

Data science is the practice of turning raw data into answers: collect it, clean it, explore it, model it and explain the result. These notes cover the nine core areas for beginners, each with plain explanations and working Python code. Every example uses simulated biological data (gene expression, DNA sequences, proteins, single cells and genetic variants), so the skills transfer directly to bioinformatics.

### The data science workflow

1. **Ask** a clear question: “Which genes differ between tumour and normal tissue?”
2. **Collect** data: files, databases, instruments, public repositories (NCBI GEO, UniProt, Ensembl).
3. **Clean** it: fix missing values, duplicates, inconsistent labels.
4. **Explore** it (EDA): summaries and plots to understand patterns.
5. **Model** it: statistics or machine learning.
6. **Evaluate**: is the result reliable on new data?
7. **Communicate**: charts, reports, dashboards.

### Installations

**Option A: Anaconda (recommended for beginners).** One installer gives you Python, Jupyter and most data science libraries.

1. Download from anaconda.com/download (Windows, macOS or Linux) and install with the default options.
2. Open **Anaconda Prompt** (Windows) or a terminal (macOS/Linux) and create an environment for these notes:

```bash
conda create -n datasci python=3.13 numpy pandas scipy matplotlib seaborn scikit-learn statsmodels jupyterlab
conda activate datasci
jupyter lab
```

**Option B: plain Python and pip** (lighter). Install Python 3.12 or newer from python.org (tick *Add python.exe to PATH* on Windows), then:

```bash
python -m venv datasci            # Windows: py -m venv datasci
datasci\Scripts\activate          # Windows
source datasci/bin/activate       # Linux / macOS
pip install numpy pandas scipy matplotlib seaborn scikit-learn statsmodels jupyterlab
jupyter lab
```

**Option C: Google Colab** (nothing to install). Open colab.research.google.com, sign in with a Google account and create a notebook. Most libraries are already installed, and free GPUs are available for deep learning.

**Extra packages, installed when you reach them**

| Package | Install | Used for | Section |
| --- | --- | --- | --- |
| Biopython | `pip install biopython` | reading FASTA and other biology file formats | 1 |
| statsmodels | `pip install statsmodels` | statistical tests and regression tables | 2 |
| PyTorch | `pip install torch` (CPU) or the command from pytorch.org | deep learning | 7 |
| TensorFlow / Keras | `pip install tensorflow` | deep learning (alternative) | 7 |
| xgboost | `pip install xgboost` | gradient boosting models | 9 |
| imbalanced-learn | `pip install imbalanced-learn` | rare-class problems (fraud, rare disease) | 9 |

Check what you have:

```python
import numpy, pandas, sklearn, matplotlib, seaborn, scipy
for m in [numpy, pandas, sklearn, matplotlib, seaborn, scipy]:
    print(m.__name__, m.__version__)
```

The code in these notes was run with Python 3.13, NumPy 2.5, pandas 3.0, SciPy 1.18, scikit-learn 1.9, Matplotlib 3.11 and Seaborn 0.13. The deep learning examples in section 7 that use PyTorch were not run; test them in Colab.

### The practice datasets

All five datasets are simulated with a fixed random seed, so everyone who runs the script gets identical data and the same results as these notes. They follow real biological patterns but contain no real patients.

| File | What it holds | Size | Used in |
| --- | --- | --- | --- |
| `expression.csv` | log2 expression of 20 genes in tumour and normal samples, with age, sex and batch; contains deliberate errors to clean | 123 rows (120 + 3 duplicates) x 25 columns | 2, 3, 4, 6 |
| `proteins.csv` | 300 proteins: organism, length, weight, isoelectric point, hydrophobicity (GRAVY), location, melting temperature | 300 x 8 | 3, 4, 6, 9 |
| `cells.csv` | single-cell style marker expression for 300 immune cells of 3 hidden types | 300 x 10 | 6, 9 |
| `sequences.fasta` | 12 DNA sequences; the even-numbered ones contain the TATA box motif `TATAAA` | 12 sequences | 1, 7 |
| `variants.db` | SQLite database: 40 samples, 8 cancer genes, 400 variants | 3 tables | 5 |

Patterns hidden in the data, for you to discover: seven genes differ between tumour and normal (MYC, MKI67, ERBB2, VEGFA, CCND1 higher in tumour; PTEN and CDKN2A lower); MKI67 rises with MYC; heat-loving *T. thermophilus* proteins melt at higher temperatures; membrane proteins are more hydrophobic.

### The script that creates the datasets

Save this as `make_datasets.py` in your working folder and run `python make_datasets.py` once.

It is printed whole here because it is a file to save. Notebook `00_setup_and_data.ipynb` walks through the same script in small pieces, explaining each one.

```python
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
```

### The notebooks

These notes come with ten Jupyter notebooks, one per section, where the same material is broken into short cells with an explanation before each one. Use the notes for reading and reference, and the notebooks for doing.

```bash
pip install notebook nbclassic
cd notebooks
jupyter nbclassic
```

Your browser opens at `http://localhost:8888`. Click `00_setup_and_data.ipynb` first and run it from the top: it creates the five datasets everything else needs. Press **Shift+Enter** to run a cell.

| Notebook | Covers |
| --- | --- |
| `00_setup_and_data.ipynb` | builds the datasets, step by step |
| `01_python.ipynb` | section 1 |
| `02_statistics.ipynb` | section 2 |
| `03_numpy_pandas.ipynb` | section 3 |
| `04_visualisation.ipynb` | section 4 |
| `05_sql.ipynb` | section 5 |
| `06_machine_learning.ipynb` | section 6 |
| `07_deep_learning.ipynb` | section 7 |
| `08_tools.ipynb` | section 8 |
| `09_projects.ipynb` | section 9, six complete projects |

Each notebook ends with exercises, followed by a cell holding the answers. Try them before you look.

No Python on your computer? Upload the notebooks to [Google Colab](https://colab.research.google.com) and they run in a browser, with nothing to install.

## 1. Python programming

Python is the main language of data science because it reads almost like English and has libraries for every task. This section teaches the core language using DNA, genes and proteins; outputs are shown as `# comments`.

### 1.1 Python basics

- Python runs instructions **top to bottom**, one line at a time.
- **Indentation** (4 spaces) groups lines into blocks; it is part of the language, not decoration.
- `#` starts a comment, which Python ignores.
- `print()` shows a value; `input()` reads typed text.
- Run code in a Jupyter cell (Shift+Enter), or save it as `file.py` and run `python file.py`.

```python
# My first program
print("Hello, bioinformatics!")
name = input("Your name: ")
print("Karibu,", name)
```

### 1.2 Variables and data types

A variable is a name that points to a value. Python works out the type by itself.

```python
gene_name = "BRCA1"      # str   (text)
chromosome = 17          # int   (whole number)
gc_content = 0.42        # float (decimal)
is_oncogene = False      # bool  (True or False)
nothing = None           # NoneType (no value yet)

print(type(gene_name), type(chromosome), type(gc_content), type(is_oncogene))
# <class 'str'> <class 'int'> <class 'float'> <class 'bool'>

length_text = "1863"
print(int(length_text) * 3)     # 5589   (convert text to a number first)
```

Conversions: `int()`, `float()`, `str()`, `bool()`. Arithmetic: `+ - * /`, `//` (whole-number division), `%` (remainder), `**` (power).

**Strings are sequences, just like DNA.**

```python
dna = "ATGGCCATTGTAATGGGCCGCTGAAAGGGTGCCCGATAG"
len(dna)          # 39
dna[0], dna[-1]   # ('A', 'G')     indexing starts at 0; -1 is the last letter
dna[0:3]          # 'ATG'          slicing: start included, end excluded
dna.count("G")    # 14
dna.find("TGA")   # 21             position of the first match (-1 if absent)
dna.lower()       # 'atggccattg...'
dna.replace("T", "U")              # DNA to RNA

gc = (dna.count("G") + dna.count("C")) / len(dna)
print(f"GC content: {gc:.2%}")     # GC content: 56.41%
```

An **f-string** (`f"...{value}..."`) puts values inside text; `:.2%` shows a percentage with 2 decimals, `:.3f` a number with 3 decimals.

### 1.3 Conditional statements

```python
if gc > 0.6:
    label = "GC-rich"
elif gc < 0.4:
    label = "AT-rich"
else:
    label = "balanced"
print(label)        # balanced
```

Comparisons: `==`, `!=`, `>`, `<`, `>=`, `<=`. Combine with `and`, `or`, `not`. Membership: `"TATAAA" in dna`.

### 1.4 Loops

```python
# for: repeat for each item
counts = {"A": 0, "C": 0, "G": 0, "T": 0}
for base in dna:
    counts[base] += 1
print(counts)        # {'A': 9, 'C': 8, 'G': 14, 'T': 8}

# range(start, stop, step): split DNA into codons
codons = [dna[i:i+3] for i in range(0, len(dna) - 2, 3)]
# ['ATG', 'GCC', 'ATT', 'GTA', 'ATG', 'GGC', 'CGC', 'TGA', ...]

# enumerate gives the position too; break stops the loop
for i, codon in enumerate(codons):
    if codon in ("TAA", "TAG", "TGA"):
        print(f"Stop codon {codon} at codon {i + 1}")   # Stop codon TGA at codon 8
        break

# while: repeat while a condition is true
reads = 0
while reads < 3:
    reads += 1
```

`continue` skips to the next item; `zip(a, b)` loops over two lists together.

### 1.5 Functions

A function packages code so you can reuse it.

```python
COMPLEMENT = {"A": "T", "T": "A", "G": "C", "C": "G"}

def reverse_complement(seq):
    """Return the reverse complement of a DNA sequence."""   # docstring: what it does
    return "".join(COMPLEMENT[b] for b in reversed(seq.upper()))

reverse_complement("ATGCCG")       # 'CGGCAT'

def gc_and_length(seq, decimals=2):   # decimals has a default value
    gc = (seq.count("G") + seq.count("C")) / len(seq)
    return round(gc, decimals), len(seq)   # return two values (a tuple)

gc_and_length("ATGCGC")            # (0.67, 6)

# lambda: a tiny one-line function, often used for sorting
sorted(["MYC", "TP53", "EGFR"], key=lambda g: len(g))   # ['MYC', 'TP53', 'EGFR']
```

Variables created inside a function exist only inside it (**local scope**).

### 1.6 Lists, tuples, sets and dictionaries

| Type | Example | Ordered | Changeable | Duplicates | Use for |
| --- | --- | --- | --- | --- | --- |
| list | `["TP53", "MYC"]` | yes | yes | yes | a sequence of items |
| tuple | `("chr17", 7668402, 7687550)` | yes | no | yes | fixed records, such as coordinates |
| set | `{"TP53", "KRAS"}` | no | yes | no | unique items, overlaps |
| dict | `{"symbol": "TP53"}` | yes (insertion order) | yes | keys unique | look-ups by name |

```python
# list
genes = ["TP53", "BRCA1", "MYC"]
genes.append("EGFR"); genes.insert(0, "KRAS"); genes.remove("MYC")
print(genes, genes[1:3])     # ['KRAS', 'TP53', 'BRCA1', 'EGFR'] ['TP53', 'BRCA1']

# tuple: unpack into separate variables
chrom, start, end = ("chr17", 7668402, 7687550)
print(end - start)           # 19148   (length of the TP53 region)

# set: genes mutated in two tumour samples
sample1 = {"TP53", "KRAS", "EGFR", "PIK3CA"}
sample2 = {"TP53", "BRCA1", "PIK3CA"}
sample1 & sample2            # {'TP53', 'PIK3CA'}             in both (intersection)
sample1 | sample2            # all five genes                 in either (union)
sample1 - sample2            # {'KRAS', 'EGFR'}               only in sample 1

# dict: key -> value
gene_info = {"symbol": "TP53", "chromosome": "17", "protein_length": 393}
gene_info["function"] = "tumour suppressor"        # add a key
gene_info["protein_length"]                        # 393
gene_info.get("strand", "unknown")                 # 'unknown' (no error if missing)
for key, value in gene_info.items():
    print(key, "->", value)
```

### 1.7 List comprehensions

A comprehension builds a list (or set or dict) in one readable line: `[expression for item in collection if condition]`.

```python
seqs = ["ATGC", "GGGCCC", "ATAT", "GCGCGA"]
gc = lambda s: (s.count("G") + s.count("C")) / len(s)

[len(s) for s in seqs]                 # [4, 6, 4, 6]
[s for s in seqs if gc(s) > 0.5]       # ['GGGCCC', 'GCGCGA']
{s: round(gc(s), 2) for s in seqs}     # {'ATGC': 0.5, 'GGGCCC': 1.0, 'ATAT': 0.0, 'GCGCGA': 0.83}
{b for b in "AACGTTTGA"}               # {'A', 'C', 'G', 'T'}  (a set comprehension)
```

### 1.8 Object-oriented programming (OOP)

A **class** is a blueprint; an **object** is one thing made from it. Classes bundle data (**attributes**) with the functions that use it (**methods**). **Inheritance** lets a class reuse and extend another.

**First, an error of our own.** Giving the failure its own type lets callers catch exactly this problem and no other.

```python
class InvalidSequenceError(ValueError):
    """Raised when a sequence contains letters that are not allowed."""
```

**The base class.** `alphabet` is shared by every object of the class. `__init__` runs when an object is created: it checks the letters and stores the data, with `self` meaning the object being built. The two names in double underscores are **special methods** Python already knows: `__len__` makes `len(obj)` work and `__repr__` decides how the object prints.

```python
class Sequence:
    alphabet = set("ACGT")                     # class attribute, shared by all objects

    def __init__(self, seq_id, seq):           # runs when an object is created
        seq = seq.upper()
        bad = set(seq) - self.alphabet         # letters that should not be there
        if bad:
            raise InvalidSequenceError(f"{seq_id}: invalid letters {sorted(bad)}")
        self.seq_id = seq_id                   # instance attributes
        self.seq = seq

    def __len__(self):
        return len(self.seq)

    def __repr__(self):
        return f"{type(self).__name__}('{self.seq_id}', length={len(self)})"

    def gc_content(self):
        return (self.seq.count("G") + self.seq.count("C")) / len(self.seq)
```

**The specialised classes.** `DNASequence(Sequence)` means “a DNA sequence is a sequence”: it inherits the checking, the length and the GC calculation, and adds two methods of its own. `RNASequence` inherits the same machinery but replaces the alphabet, because RNA has U where DNA has T.

```python
class DNASequence(Sequence):
    def transcribe(self):
        return RNASequence(self.seq_id, self.seq.replace("T", "U"))

    def translate(self):
        protein = ""
        for i in range(0, len(self.seq) - 2, 3):
            aa = CODON_TABLE[self.seq[i:i+3]]
            if aa == "*":                      # stop codon: translation ends here
                break
            protein += aa
        return protein


class RNASequence(Sequence):
    alphabet = set("ACGU")                     # overrides the parent's alphabet
```

**Using them.** Note that `len()` and printing work without any extra code: those came from the parent.

```python
d = DNASequence("demo", "atggccattgtaatgggccgctgaaagggtgcccgatag")

print(d)                        # DNASequence('demo', length=39)
print(len(d))                   # 39
print(round(d.gc_content(), 3)) # 0.564
print(d.transcribe())           # RNASequence('demo', length=39)
print(d.translate())            # MAIVMGR
```

`CODON_TABLE` is the standard genetic code as a dictionary of 64 codons:

```python
CODON_TABLE = {
    'ATA':'I','ATC':'I','ATT':'I','ATG':'M','ACA':'T','ACC':'T','ACG':'T','ACT':'T',
    'AAC':'N','AAT':'N','AAA':'K','AAG':'K','AGC':'S','AGT':'S','AGA':'R','AGG':'R',
    'CTA':'L','CTC':'L','CTG':'L','CTT':'L','CCA':'P','CCC':'P','CCG':'P','CCT':'P',
    'CAC':'H','CAT':'H','CAA':'Q','CAG':'Q','CGA':'R','CGC':'R','CGG':'R','CGT':'R',
    'GTA':'V','GTC':'V','GTG':'V','GTT':'V','GCA':'A','GCC':'A','GCG':'A','GCT':'A',
    'GAC':'D','GAT':'D','GAA':'E','GAG':'E','GGA':'G','GGC':'G','GGG':'G','GGT':'G',
    'TCA':'S','TCC':'S','TCG':'S','TCT':'S','TTC':'F','TTT':'F','TTA':'L','TTG':'L',
    'TAC':'Y','TAT':'Y','TAA':'*','TAG':'*','TGC':'C','TGT':'C','TGA':'*','TGG':'W',
}
```

The four ideas of OOP: **encapsulation** (data and methods together), **inheritance** (reuse a parent class), **polymorphism** (the same method name behaves differently per class) and **abstraction** (hide details behind simple methods).

### 1.9 Exception handling

An exception is an error raised while the program runs. Handle it so the program can respond instead of crashing.

```python
try:
    bad = DNASequence("bad1", "ATGXXC")
except InvalidSequenceError as err:
    print("Error:", err)               # Error: bad1: invalid letters ['X']

def safe_ratio(a, b):
    try:
        r = a / b
    except ZeroDivisionError:
        print("Cannot divide by zero; returning None")
        return None
    else:                              # runs only if no error happened
        return r
    finally:                           # always runs
        print("ratio checked")
```

Common exceptions: `ValueError` (right type, wrong value), `TypeError` (wrong type), `KeyError` (missing dict key), `IndexError` (position out of range), `FileNotFoundError`, `ZeroDivisionError`. Use `raise` to signal your own errors, and catch specific exceptions rather than a bare `except:`.

### 1.10 File handling

Always open files with `with`, which closes them automatically. Modes: `"r"` read (default), `"w"` write (replaces the file), `"a"` append.

**Reading a FASTA file**

```python
def read_fasta(path):
    """Return a dict {sequence_id: sequence} from a FASTA file."""
    records, name = {}, None
    with open(path) as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            if line.startswith(">"):               # header line
                name = line[1:].split()[0]
                records[name] = []
            else:                                  # sequence line(s)
                records[name].append(line)
    return {k: "".join(v) for k, v in records.items()}

seqs = read_fasta("sequences.fasta")
print(len(seqs), list(seqs)[:3])      # 12 ['seq01', 'seq02', 'seq03']
```

**Writing a CSV summary**

```python
import csv
with open("sequence_summary.csv", "w", newline="") as out:
    w = csv.writer(out)
    w.writerow(["id", "length", "gc", "has_tata"])
    for sid, s in seqs.items():
        gc = (s.count("G") + s.count("C")) / len(s)
        w.writerow([sid, len(s), round(gc, 3), "TATAAA" in s])
```

The first rows of the file:

```csv
id,length,gc,has_tata
seq01,73,0.493,False
seq02,104,0.538,True
seq03,61,0.639,False
seq04,67,0.507,True
```

**JSON** stores dictionaries and lists as text:

```python
import json
with open("gene_info.json", "w") as f:
    json.dump(gene_info, f, indent=2)
with open("gene_info.json") as f:
    info = json.load(f)
```

**The same tasks with Biopython** (`pip install biopython`), the standard library for biological files:

```python
from Bio import SeqIO
from Bio.Seq import Seq

for record in SeqIO.parse("sequences.fasta", "fasta"):
    print(record.id, len(record.seq))

Seq("ATGGCCATTGTAATGGGCCGCTGA").translate(to_stop=True)   # Seq('MAIVMGR')
Seq("ATGCCG").reverse_complement()                       # Seq('CGGCAT')
```

Writing the functions yourself first, as above, teaches how they work; in real projects, use Biopython.

## 2. Mathematics and statistics

Statistics tells you what your data says and how sure you can be; linear algebra and calculus are the machinery inside machine learning. Every example below runs on `expression.csv` (duplicates removed, so 120 samples) unless stated.

```python
import numpy as np, pandas as pd
from scipy import stats
df = pd.read_csv("expression.csv").drop_duplicates()
myc = df["MYC"]
```

### 2.1 Mean, median and mode

- **Mean**: the average; add the values and divide by how many there are.
- **Median**: the middle value when sorted; not pulled by extreme values.
- **Mode**: the most common value; useful for categories.

```python
myc.mean()                   # 8.485
myc.median()                 # 8.434
df["age"].dropna().mode()    # 54 and 62 (two modes)
```

One outlier moves the mean but not the median:

```python
small = [7.1, 7.4, 7.8, 8.0, 8.2, 8.3, 14.9]   # 14.9 may be a measurement error
np.mean(small)     # 8.81
np.median(small)   # 8.0
```

Use the median for skewed data such as raw read counts or incomes.

### 2.2 Variance and standard deviation

They measure **spread**: how far values typically are from the mean.

```latex
s^2 = \frac{1}{n-1}\sum_{i=1}^{n}(x_i - \bar{x})^2 \qquad s = \sqrt{s^2}
```

```python
myc.var()            # 1.314   variance (in squared units)
myc.std()            # 1.146   standard deviation (same units as the data)
myc.max() - myc.min()                         # 5.241  range
myc.quantile(0.75) - myc.quantile(0.25)       # 1.477  interquartile range (IQR)
```

Pandas divides by n - 1 (the *sample* formula); NumPy’s `np.std` divides by n unless you pass `ddof=1`. The **coefficient of variation** (sd / mean) compares spread across genes with different average levels.

### 2.3 Probability basics

Probability is a number from 0 (impossible) to 1 (certain).

| Rule | Formula | Example |
| --- | --- | --- |
| Complement | P(not A) = 1 - P(A) | P(base is not G) = 1 - 0.25 = 0.75 |
| AND (independent events) | P(A and B) = P(A) x P(B) | P(two G bases in a row) = 0.25 x 0.25 = 0.0625 |
| OR (exclusive events) | P(A or B) = P(A) + P(B) | P(base is A or T) = 0.5 |
| Conditional | P(A given B) = P(A and B) / P(B) | see Bayes below |

```python
# A site mutates with probability 0.02. Chance of at least one mutation in 10 sites:
p = 0.02
(1 - p) ** 10          # 0.8171  none mutated
1 - (1 - p) ** 10      # 0.1829  at least one
```

**Bayes’ theorem** updates a probability with new evidence:

```latex
P(D \mid +) = \frac{P(+ \mid D)\,P(D)}{P(+)}
```

A genetic test for a disease that affects 1% of people has 95% sensitivity and 90% specificity. If someone tests positive:

```python
prev, sens, spec = 0.01, 0.95, 0.90
p_pos = sens * prev + (1 - spec) * (1 - prev)    # 0.1085
sens * prev / p_pos                              # 0.0876: under 9%!
```

Most positives are false positives because the disease is rare. This is why screening results are confirmed with a second test.

### 2.4 Permutations and combinations

- **Permutation**: an arrangement where **order matters**: nPr = n! / (n - r)!
- **Combination**: a selection where **order does not matter**: nCr = n! / (r! (n - r)!)

```python
from math import comb, perm, factorial
4 ** 3           # 64    possible codons (4 bases, 3 positions, repeats allowed)
factorial(4)     # 24    orders of the 4 bases A, C, G, T
perm(20, 3)      # 6840  ordered choices of 3 genes from 20
comb(20, 3)      # 1140  gene panels of 3 from 20
comb(20, 2)      # 190   gene pairs to test for interaction
```

The **binomial distribution** uses combinations: the chance of exactly k successes in n tries.

```python
stats.binom.pmf(2, 10, 0.2)    # 0.302   exactly 2 of 10 reads carry a variant at 20% frequency
stats.binom.sf(2, 10, 0.2)     # 0.3222  more than 2
```

### 2.5 The normal distribution

The bell-shaped curve, described by its mean (centre) and standard deviation (width). Many measurements, such as log-transformed expression or height, are roughly normal.

- About **68%** of values lie within 1 sd of the mean, **95%** within 2 sd (1.96 exactly) and **99.7%** within 3 sd.
- A **z-score** says how many sd a value is from the mean: z = (x - mean) / sd.

```python
stats.norm.cdf(10, loc=8, scale=1)       # 0.9772  share of values below 10
1 - stats.norm.cdf(10, loc=8, scale=1)   # 0.0228  share above 10
stats.norm.ppf(0.975)                    # 1.96    the value that leaves 2.5% in the top tail

z = (myc - myc.mean()) / myc.std()
(z.abs() > 2).sum()                      # 5 samples are unusually high or low

# Is it plausibly normal? Shapiro-Wilk test (p > 0.05: no evidence against normality)
stats.shapiro(df.loc[df.condition == "Normal", "MYC"]).pvalue    # 0.857
```

**Central limit theorem**: averages of many samples are approximately normal even when the data is not. This is why many tests work on means.

### 2.6 Correlation and covariance

- **Covariance**: do two variables move together? Its size depends on units, so it is hard to compare.
- **Pearson correlation (r)**: covariance scaled to between -1 and +1; measures a **straight-line** relationship.
- **Spearman correlation**: Pearson on ranks; handles curved but steadily rising relationships and outliers.

```python
df["MYC"].cov(df["MKI67"])                       # 0.804
df["MYC"].corr(df["MKI67"])                      # 0.473
df["MYC"].corr(df["MKI67"], method="spearman")   # 0.47
r, p = stats.pearsonr(df["MYC"], df["MKI67"])    # r = 0.473, p = 5.0e-08
```

Rough guide to |r|: below 0.3 weak, 0.3 to 0.7 moderate, above 0.7 strong. **Correlation is not causation**: here MYC really does drive MKI67 because the data was built that way, but in real data both could be driven by a third factor, such as tumour growth.

### 2.7 Hypothesis testing

The steps:

1. **Null hypothesis (H0)**: no effect. “MYC expression is the same in tumour and normal tissue.”
2. **Alternative (H1)**: there is an effect. “MYC expression differs.”
3. Choose a **significance level** alpha, usually 0.05.
4. Run a test, which gives a **p-value**.
5. If p < alpha, **reject H0**; otherwise, you lack evidence to reject it (which is not proof that H0 is true).

**Choosing a test**

| Question | Data | Test | SciPy |
| --- | --- | --- | --- |
| Do two groups differ? | numeric, roughly normal | t-test (Welch’s if spreads differ) | `ttest_ind(a, b, equal_var=False)` |
| Do two groups differ? | numeric, not normal or small | Mann-Whitney U | `mannwhitneyu(a, b)` |
| Before vs after on the same samples | paired numeric | paired t-test / Wilcoxon | `ttest_rel`, `wilcoxon` |
| Do 3+ groups differ? | numeric | ANOVA / Kruskal-Wallis | `f_oneway`, `kruskal` |
| Are two categories related? | counts | chi-square | `chi2_contingency(table)` |
| Are two numbers related? | numeric pairs | Pearson / Spearman | `pearsonr`, `spearmanr` |

**Example: is MYC higher in tumours?**

```python
tumour = df.loc[df.condition == "Tumour", "MYC"]
normal = df.loc[df.condition == "Normal", "MYC"]
tumour.mean(), normal.mean()          # 8.943, 8.027: a difference of 0.916 log2 units

res = stats.ttest_ind(tumour, normal, equal_var=False)
res.statistic, res.pvalue             # t = 4.761, p = 5.7e-06
stats.mannwhitneyu(tumour, normal).pvalue   # 1.3e-05 (same conclusion without assuming normality)
```

p is far below 0.05, so we reject H0: MYC is higher in tumours. On the log2 scale, a difference of 0.916 means about 2^0.916 = 1.9 times higher expression.

**Example: is batch related to condition?** (a check for a badly designed experiment)

```python
table = pd.crosstab(df["batch"], df["condition"])
chi = stats.chi2_contingency(table)
chi.statistic, chi.pvalue             # 1.378, 0.502: no evidence that batches are unbalanced
```

**Testing many genes at once: the multiple-testing problem.** Testing 20 genes at alpha = 0.05 gives about one false positive by chance; with 20,000 genes, about 1,000. Correct the p-values with the **Benjamini-Hochberg** false discovery rate (FDR):

```python
rows = []
for g in df.columns[5:]:                              # the 20 gene columns
    a = df.loc[df.condition == "Tumour", g].dropna()
    b = df.loc[df.condition == "Normal", g].dropna()
    rows.append((g, a.mean() - b.mean(), stats.ttest_ind(a, b, equal_var=False).pvalue))

results = pd.DataFrame(rows, columns=["gene", "log2FC", "p"])
results["p_adj"] = stats.false_discovery_control(results["p"], method="bh")
results.sort_values("p").head(8)
```

| gene | log2FC | p | p\_adj |
| --- | --- | --- | --- |
| MKI67 | 2.199 | <0.0001 | <0.0001 |
| MYC | 0.916 | <0.0001 | 0.0001 |
| PTEN | -0.721 | 0.0002 | 0.0016 |
| ERBB2 | 0.589 | 0.0016 | 0.0082 |
| CDKN2A | -0.549 | 0.0022 | 0.0089 |
| VEGFA | 0.590 | 0.0059 | 0.0197 |
| CCND1 | 0.383 | 0.0259 | 0.0740 |
| BRCA1 | -0.280 | 0.1521 | 0.3632 |

Seven genes pass p < 0.05 but only six pass the corrected p\_adj < 0.05. CCND1 really is higher in tumours in this data, but its effect is small for 120 samples: a reminder that “not significant” can also mean “not enough data” (low **statistical power**). This table, log2 fold change plus adjusted p-value, is the core of **differential expression analysis** in genomics.

**Two kinds of error**

|  | H0 true | H0 false |
| --- | --- | --- |
| Reject H0 | Type I error (false positive), rate alpha | correct (power) |
| Do not reject | correct | Type II error (false negative) |

### 2.8 P-values and confidence intervals

- A **p-value** is the probability of seeing data at least this extreme **if H0 were true**. It is not the probability that H0 is true, and it does not measure how large or important an effect is.
- A **95% confidence interval (CI)** is a range built by a method that captures the true value in 95% of repeated studies. It shows both the size of an effect and its uncertainty.

```python
# 95% CI for the difference in MYC means (tumour - normal)
ci = res.confidence_interval(0.95)
ci.low, ci.high                      # 0.535 to 1.298

# 95% CI for the mean MYC level in normal tissue
m, se = normal.mean(), stats.sem(normal)
stats.t.interval(0.95, len(normal) - 1, loc=m, scale=se)    # 7.731 to 8.323 (mean 8.027)
```

The CI for the difference does not include 0, which agrees with p < 0.05. Always report the effect size and its CI, not only the p-value.

### 2.9 Linear algebra basics

Data tables are **matrices**: rows are samples, columns are features (genes). Machine learning is mostly matrix arithmetic.

- **Scalar**: one number. **Vector**: a list of numbers (one sample’s expression profile). **Matrix**: a grid (the whole dataset).
- **Dot product**: multiply matching entries and add: a single number that measures how aligned two vectors are.
- **Matrix multiplication** combines rows of the first with columns of the second; the inner sizes must match (m x n times n x p gives m x p).
- **Transpose** (A.T) swaps rows and columns.
- **Inverse**: A times A-inverse gives the identity matrix; used to solve equations.
- **Eigenvectors and eigenvalues**: directions a matrix only stretches, and by how much. PCA (section 6) uses the eigenvectors of the covariance matrix to find the directions of greatest variation.

```python
a = np.array([2, 1, 3]); b = np.array([1, 0, 2])
a + b                  # [3 1 5]
a * b                  # [2 0 6]   element by element
a @ b                  # 8         dot product
np.linalg.norm(a)      # 3.742     length of the vector

A = np.array([[2, 1], [1, 3]]); x = np.array([1, 2])
A @ x                  # [4 7]     matrix times vector
A.T                    # transpose
np.linalg.det(A)       # 5.0       determinant (non-zero, so A has an inverse)
np.linalg.inv(A)       # [[ 0.6 -0.2] [-0.2  0.4]]
np.linalg.solve(A, np.array([5, 10]))   # [1. 3.]  solves 2x + y = 5 and x + 3y = 10
np.linalg.eigh(A)[0]   # [1.382 3.618]  eigenvalues
```

### 2.10 Calculus fundamentals

- A **derivative** is the slope: how fast a function changes. For f(x) = x² - 4x + 5, the derivative is f'(x) = 2x - 4, so at x = 3 the slope is 2.
- At a **minimum**, the slope is 0 (here at x = 2).
- A **gradient** is the set of slopes for a function of many variables; it points uphill.
- **Gradient descent** finds a minimum by repeatedly stepping downhill. This is how almost every machine learning model is trained: the function being minimised is the model’s error (the **loss**).
- An **integral** is the area under a curve; for a probability distribution, the area gives a probability.
- The **chain rule** (the derivative of f(g(x)) is f'(g(x)) times g'(x)) is what backpropagation in neural networks uses (section 7).

```python
f = lambda x: x**2 - 4*x + 5
h = 1e-5
(f(3 + h) - f(3 - h)) / (2 * h)     # 2.0   numerical derivative at x = 3

x, lr = 0.0, 0.1                    # start point and learning rate (step size)
for _ in range(50):
    x -= lr * (2 * x - 4)           # step against the slope
x                                   # 2.0   the minimum

from scipy import integrate
integrate.quad(stats.norm.pdf, -1.96, 1.96)[0]   # 0.95  area under the normal curve
```

**Gradient descent fitting a line**: predict protein melting temperature from (standardised) length, starting from a slope and intercept of zero.

```python
p = pd.read_csv("proteins.csv")
X = (p.length_aa - p.length_aa.mean()) / p.length_aa.std()
y = p.melting_temp_c.values
w = b = 0.0
for _ in range(500):
    err = (w * X + b) - y                 # prediction error
    w -= 0.05 * 2 * (err * X).mean()      # derivative of mean squared error w.r.t. w
    b -= 0.05 * 2 * err.mean()            # ... and w.r.t. b
w, b                                      # (-1.448, 48.511)
np.polyfit(X, y, 1)                       # [-1.448, 48.511]: the exact answer agrees
```

Longer proteins melt slightly lower in this data: about 1.45 °C less for each standard deviation of extra length.

## 3. Data analysis and manipulation

NumPy handles fast arithmetic on grids of numbers; pandas adds labelled tables (DataFrames) for loading, cleaning, reshaping and summarising data. Real data is messy, and cleaning usually takes most of a project’s time.

### 3.1 NumPy

A NumPy **array** holds numbers of one type and does maths on all of them at once (**vectorisation**), far faster than a Python loop.

```python
import numpy as np

# 4 samples (rows) x 3 genes (columns), log2 expression
expr = np.array([[8.2,  9.1, 7.5],
                 [8.0, 10.3, 7.9],
                 [7.6,  9.8, 8.4],
                 [8.8, 11.0, 7.2]])
expr.shape, expr.ndim, expr.dtype      # (4, 3), 2, float64

expr[0]            # [8.2 9.1 7.5]          first sample
expr[:, 1]         # [ 9.1 10.3  9.8 11. ]  second gene in every sample
expr[1, 2]         # 7.9                    row 1, column 2
expr[1:3, 0:2]     # rows 1-2, columns 0-1

expr.mean(axis=0)  # [ 8.15 10.05  7.75]    mean of each gene (down the columns)
expr.mean(axis=1)  # [8.267 8.733 8.6 9.0]  mean of each sample (across the rows)
2 ** expr          # undo the log2: linear expression values
```

**Broadcasting** stretches a smaller array to fit a larger one, so you can centre every gene in one line:

```python
centered = expr - expr.mean(axis=0)    # each column minus its own mean
```

**Boolean masks** select rows that meet a condition:

```python
expr[expr[:, 1] > 10]                     # samples where gene 2 is above 10
np.where(expr > 9, "high", "low")         # label every value
```

Useful creators: `np.arange(0, 10, 2)` gives `[0 2 4 6 8]`, `np.linspace(0, 1, 5)`, `np.zeros((2, 3))`, `np.ones(...)`, and random numbers with `rng = np.random.default_rng(0)` then `rng.normal(8, 1, 3)` or `rng.choice(list("ACGT"), 8)`.

**One-hot encoding DNA**, the input format for deep learning on sequences (section 7):

```python
def one_hot(seq):
    idx = {"A": 0, "C": 1, "G": 2, "T": 3}
    m = np.zeros((len(seq), 4), dtype=int)
    m[np.arange(len(seq)), [idx[b] for b in seq]] = 1
    return m

one_hot("ACGTA")
# [[1 0 0 0]    A
#  [0 1 0 0]    C
#  [0 0 1 0]    G
#  [0 0 0 1]    T
#  [1 0 0 0]]   A
```

### 3.2 Pandas: loading and looking

A **DataFrame** is a table with named columns; one column is a **Series**.

```python
import pandas as pd
df = pd.read_csv("expression.csv")     # also: pd.read_excel, pd.read_sql, pd.read_json
df.shape            # (123, 25)
df.head()           # first 5 rows (df.tail() for the last)
df.info()           # column names, types, non-missing counts
df.describe()       # count, mean, std, min, quartiles, max for numeric columns
df["condition"].value_counts()          # Tumour 62, Normal 61 (before removing duplicates)
df.columns, df.dtypes
```

`df.info()` already reveals problems: `age` has 121 values out of 123, and TP53, EGFR, ESR1, BCL2 and VIM have gaps.

**Selecting data**

```python
df["MYC"]                                # one column (a Series)
df[["sample_id", "MYC", "PTEN"]]         # several columns (a DataFrame)
df.loc[5, "MYC"]                         # by label: row 5, column MYC
df.iloc[0:3, 0:8]                        # by position: first 3 rows, first 8 columns
df.loc[df["MYC"] > 10, ["sample_id", "condition", "MYC"]]       # filter rows
df[(df["condition"] == "Tumour") & (df["age"] > 70)]            # & (and), | (or), ~ (not)
df.query("condition == 'Tumour' and age > 70")                  # the same, more readable
df[df["batch"].isin(["A", "B"])]
df.sort_values("MKI67", ascending=False).head(3)                # S018 has the highest MKI67 (12.498)
```

Pandas 3.0 uses **copy-on-write**: always change data with `df.loc[rows, col] = value` or by assigning a whole column, never with chained indexing such as `df[df.age > 70]["MYC"] = 0`, which does nothing.

### 3.3 Data cleaning

A cleaning checklist: duplicates, inconsistent labels, missing values, wrong types, impossible values (negative ages, scores over 100) and outliers.

### 3.4 Removing duplicates

```python
df.duplicated().sum()                         # 3 fully identical rows
df.duplicated(subset="sample_id").sum()       # 3 repeated sample IDs
df = df.drop_duplicates().reset_index(drop=True)
df.shape                                      # (120, 25)
```

Use `subset=` to define “duplicate” by key columns only, and `keep="last"` to keep the newest copy.

**Standardising inconsistent labels**

```python
df["sex"].unique()            # ['M', 'F', 'female', 'male', 'Female']
df["sex"] = df["sex"].str.strip().str.upper().str[0]
df["sex"].value_counts()      # F 70, M 50
```

### 3.5 Handling missing values

```python
df.isna().sum()               # age 2, TP53 2, EGFR 1, ESR1 1, BCL2 1, VIM 1
df.isna().mean() * 100        # percentage missing per column
```

| Strategy | Code | When |
| --- | --- | --- |
| Drop rows | `df.dropna()` or `df.dropna(subset=["MYC"])` | few rows affected, missing at random |
| Drop columns | `df.dropna(axis=1, thresh=100)` | a column is mostly empty |
| Fill with a constant | `df["sex"].fillna("Unknown")` | categories |
| Fill with mean or median | `df["age"].fillna(df["age"].median())` | numbers; median resists outliers |
| Fill within groups | `groupby(...).transform(...)` | groups differ (tumour vs normal) |
| Interpolate | `df["value"].interpolate()` | time series |
| Model-based | `sklearn.impute.KNNImputer` | many gaps, related columns |

```python
gene_cols = df.columns[5:]                 # the 20 gene columns
df["age"] = df["age"].fillna(df["age"].median())
# fill each gene's gaps with the median of the same condition
df[gene_cols] = df.groupby("condition")[gene_cols].transform(lambda c: c.fillna(c.median()))
df.isna().sum().sum()                      # 0
```

Record what you filled and how: imputed values are estimates, not measurements.

### 3.6 Data transformation

```python
# New columns from existing ones
df["MYC_linear"] = 2 ** df["MYC"]                             # undo the log2
df["proliferation"] = df[["MKI67", "MYC", "CCND1"]].mean(axis=1)   # a simple gene signature score
df["label"] = df["condition"].map({"Tumour": 1, "Normal": 0})     # text to numbers

# Numbers into bins
df["age_group"] = pd.cut(df["age"], bins=[0, 40, 60, 100],
                         labels=["<40", "40-59", "60+"], right=False)   # 31, 45, 44 samples

# Standardise genes to z-scores (mean 0, sd 1) so they are comparable
z = (df[gene_cols] - df[gene_cols].mean()) / df[gene_cols].std()

# Set the right types
df["condition"] = df["condition"].astype("category")
```

Other tools: `.apply(function)` runs your own function on each value or row; `.str` methods clean text; `pd.to_datetime()` parses dates; `np.log2(x + 1)` log-transforms raw counts (the +1 avoids log of zero).

**Reshaping: wide and long.** Wide format has one column per gene (good for modelling); long format has one row per sample-gene pair (good for plotting and databases).

```python
long = df.melt(id_vars=["sample_id", "condition"], value_vars=["MYC", "PTEN"],
               var_name="gene", value_name="log2_expr")      # 240 rows x 4 columns
wide = long.pivot(index="sample_id", columns="gene", values="log2_expr")   # back to wide
```

**Combining tables: merge (like a SQL join)**

```python
annot = pd.DataFrame({"gene": ["MYC", "PTEN", "TP53"],
                      "chromosome": ["8", "10", "17"],
                      "role": ["oncogene", "tumour suppressor", "tumour suppressor"]})
merged = long.merge(annot, on="gene", how="left")     # how: inner, left, right, outer
```

`pd.concat([df1, df2])` stacks tables with the same columns on top of each other.

### 3.7 Data aggregation

Aggregation reduces many values to a summary: `sum`, `mean`, `median`, `min`, `max`, `std`, `count`, `nunique`.

```python
df[gene_cols].mean()                                   # mean of every gene
df[gene_cols].var().sort_values(ascending=False).head(3)   # most variable: MKI67, VEGFA, MYC
df[gene_cols].corr()["MYC"].sort_values(ascending=False)  # genes most correlated with MYC: MKI67 0.473
```

### 3.8 GroupBy operations

**Split** the rows into groups, **apply** a function to each group, **combine** the results.

```python
df.groupby("condition", observed=True)["MYC"].mean()
# Normal 8.027, Tumour 8.943

df.groupby("condition", observed=True)[["MYC", "PTEN", "MKI67"]].agg(["mean", "std"]).round(2)
```

| condition | MYC mean | MYC std | PTEN mean | PTEN std | MKI67 mean | MKI67 std |
| --- | --- | --- | --- | --- | --- | --- |
| Normal | 8.03 | 1.15 | 7.94 | 1.17 | 7.87 | 0.96 |
| Tumour | 8.94 | 0.95 | 7.22 | 0.89 | 10.07 | 1.03 |

```python
# Named aggregations: clear column names
df.groupby("condition", observed=True).agg(
    n=("sample_id", "count"), mean_age=("age", "mean"), mean_myc=("MYC", "mean"))
# Normal: 60 samples, mean age 52.13; Tumour: 60 samples, mean age 52.78

df.groupby(["condition", "sex"], observed=True).size()          # counts per combination

# Pivot table: rows x columns summary
df.pivot_table(index="batch", columns="condition", values="MKI67", aggfunc="mean", observed=True)
#        Normal  Tumour
# A        7.51   10.37
# B        8.13   10.02
# C        7.91    9.73
```

On the protein data:

```python
p = pd.read_csv("proteins.csv")
p.groupby("organism")["melting_temp_c"].agg(["count", "mean", "median"]).sort_values("mean")
```

| organism | count | mean | median |
| --- | --- | --- | --- |
| E. coli | 72 | 46.57 | 46.78 |
| Human | 130 | 46.61 | 46.66 |
| Mouse | 65 | 47.75 | 47.51 |
| T. thermophilus | 33 | 61.73 | 61.88 |

Proteins from the heat-loving bacterium *Thermus thermophilus* melt about 15 °C higher. Grouping by location shows membrane proteins are the most hydrophobic (mean GRAVY 0.296 against -0.33 for cytoplasmic ones).

`groupby` also supports `.transform()` (returns a value per row, as used for filling gaps above) and `.filter()` (keeps whole groups that pass a test).

### 3.9 Exploratory data analysis (EDA)

EDA is looking at data from every angle before modelling it. A standard routine:

1. **Size and structure**: `df.shape`, `df.info()`, `df.head()`.
2. **Quality**: missing values, duplicates, odd labels, impossible values.
3. **Univariate**: each variable alone: `describe()`, `value_counts()`, histograms and box plots.
4. **Bivariate**: pairs: group means (`groupby`), correlations (`corr()`), scatter plots, cross-tabs.
5. **Multivariate**: heatmaps, PCA (section 6), colouring plots by a third variable.
6. **Write down findings and questions**: “MKI67 and MYC are higher in tumours”; “MKI67 tracks MYC”; “batches look balanced”.

```python
def quick_eda(df):
    print("Shape:", df.shape)
    print("\nMissing values:\n", df.isna().sum()[df.isna().sum() > 0])
    print("\nDuplicates:", df.duplicated().sum())
    print("\nNumeric summary:\n", df.describe().T.round(2))
    for col in df.select_dtypes(exclude="number").columns:
        print(f"\n{col}:\n", df[col].value_counts().head())

quick_eda(pd.read_csv("proteins.csv"))
```

The plots for steps 3 to 5 are in section 4.

## 4. Data visualisation

A good chart shows a pattern faster than any table. Matplotlib is the base plotting library; Seaborn sits on top of it and makes statistical charts from DataFrames in one line. The two figures at the end of this section were drawn with exactly the code shown.

### 4.1 Setup

```python
import numpy as np, pandas as pd
import matplotlib.pyplot as plt
import seaborn as sns
from scipy import stats

df = pd.read_csv("expression.csv").drop_duplicates().reset_index(drop=True)
gene_cols = df.columns[5:]
df[gene_cols] = df.groupby("condition")[gene_cols].transform(lambda c: c.fillna(c.median()))
p = pd.read_csv("proteins.csv")

sns.set_theme(style="whitegrid")
pal = {"Tumour": "#d1495b", "Normal": "#00798c"}    # the same colour for the same group, every time
```

In Jupyter, charts appear under the cell. In a script, end with `plt.show()` to open a window, or `plt.savefig("chart.png", dpi=150)` to save a file.

### 4.2 Matplotlib basics

Every chart is a **Figure** (the whole image) holding one or more **Axes** (individual plots).

```python
fig, ax = plt.subplots(figsize=(6, 4))               # one plot, 6 x 4 inches
ax.plot([1, 2, 3, 4], [8.1, 8.6, 9.4, 10.2], marker="o", label="MYC")
ax.set(title="MYC over 4 time points", xlabel="Day", ylabel="log2 expression")
ax.legend()
plt.tight_layout()
plt.savefig("myc_time.png", dpi=150)

fig, axes = plt.subplots(2, 3, figsize=(12, 7))      # a grid: axes[row, col]
```

Main Matplotlib functions: `ax.plot` (lines), `ax.scatter`, `ax.bar`, `ax.hist`, `ax.boxplot`, `ax.axhline` (a reference line), `ax.text` (labels), `ax.set_xlim`/`ax.set_ylim`.

### 4.3 Seaborn

Seaborn functions take `data=` (a DataFrame) and column names for `x`, `y` and `hue` (colour by group), and draw onto an Axes with `ax=`.

| Chart | Seaborn | Shows |
| --- | --- | --- |
| Histogram | `histplot` | distribution of one number |
| Density | `kdeplot` | smoothed distribution |
| Bar chart | `barplot`, `countplot` | a value or count per category |
| Scatter plot | `scatterplot`, `regplot` | relationship between two numbers |
| Box plot | `boxplot` | median, quartiles, outliers per group |
| Violin plot | `violinplot` | box plot plus distribution shape |
| Heatmap | `heatmap` | a matrix of values in colour |
| Pair plot | `pairplot` | every pair of variables at once |
| Clustered heatmap | `clustermap` | heatmap with similar rows and columns grouped |

### 4.4 Histograms

A histogram splits a number into bins and counts how many values fall in each, showing shape, centre, spread and skew.

```python
sns.histplot(data=df, x="MKI67", hue="condition", bins=20, kde=True, palette=pal)
```

The tumour and normal distributions of MKI67 barely overlap: a strong marker. Try different `bins` values; too few hide detail, too many show noise.

### 4.5 Bar charts

Bars compare a value across categories. Always start the value axis at zero.

```python
counts = p["location"].value_counts()          # Cytoplasm 110, Nucleus 81, Membrane 66, Secreted 43
ax = sns.barplot(x=counts.index, y=counts.values, color="#4c72b0")
for i, v in enumerate(counts.values):
    ax.text(i, v + 2, str(v), ha="center")       # value labels on the bars
# shortcut for counts: sns.countplot(data=p, x="location")
```

### 4.6 Scatter plots

Each point is one sample, placed by two numbers. Add a fitted line to show the trend.

```python
sns.scatterplot(data=df, x="MYC", y="MKI67", hue="condition", palette=pal)
sns.regplot(data=df, x="MYC", y="MKI67", scatter=False, color="black")   # line + 95% band
```

The cloud slopes upward (r = 0.47), and tumour points sit higher on both axes.

### 4.7 Box plots

The box spans the middle 50% of values (the IQR) with a line at the median; whiskers reach the most extreme values within 1.5 x IQR; points beyond are drawn as possible outliers. Overlaying the raw points is good practice.

```python
order = ["E. coli", "Human", "Mouse", "T. thermophilus"]
sns.boxplot(data=p, x="organism", y="melting_temp_c", order=order, color="#dddddd")
sns.stripplot(data=p, x="organism", y="melting_temp_c", order=order, size=3, alpha=0.5, color="#333333")
```

### 4.8 Heatmaps

A heatmap colours each cell of a matrix. Two common uses: correlation matrices, and expression matrices (genes x samples).

```python
sel = ["MYC", "MKI67", "CCND1", "ERBB2", "VEGFA", "PTEN", "CDKN2A", "TP53", "GAPDH"]
sns.heatmap(df[sel].corr(), annot=True, fmt=".2f", cmap="RdBu_r", vmin=-1, vmax=1)

# Expression heatmap with clustering: z-score each gene, group similar samples and genes
sns.clustermap(df.set_index("sample_id")[sel].T, z_score=0, cmap="vlag",
               col_colors=df["condition"].map(pal).values)
```

Use a **diverging** colour map (red-white-blue) centred on zero for values that can be negative, such as correlations; use a **sequential** map (light to dark) for values that only go up, such as counts.

### 4.9 The volcano plot: a genomics favourite

A volcano plot shows every gene’s effect size (log2 fold change, x) against its significance (-log10 adjusted p, y). Important genes sit top left and top right.

```python
rows = []
for g in gene_cols:
    a = df.loc[df.condition == "Tumour", g]; b = df.loc[df.condition == "Normal", g]
    rows.append((g, a.mean() - b.mean(), stats.ttest_ind(a, b, equal_var=False).pvalue))
res = pd.DataFrame(rows, columns=["gene", "log2FC", "p"])
res["p_adj"] = stats.false_discovery_control(res["p"])
res["sig"] = np.where(res.p_adj < 0.05,
                      np.where(res.log2FC > 0, "Up in tumour", "Down in tumour"), "Not significant")

ax = sns.scatterplot(data=res, x="log2FC", y=-np.log10(res["p_adj"]), hue="sig", s=60,
                     palette={"Up in tumour": "#d1495b", "Down in tumour": "#00798c", "Not significant": "grey"})
ax.axhline(-np.log10(0.05), ls="--", c="grey")          # the significance threshold
for _, row in res[res.p_adj < 0.05].iterrows():
    ax.text(row.log2FC + 0.03, -np.log10(row.p_adj) + 0.1, row.gene, fontsize=9)
ax.set(xlabel="log2 fold change (tumour vs normal)", ylabel="-log10 adjusted p-value")
```

### 4.10 Distribution analysis

Checking a variable’s distribution tells you which statistics and tests suit it.

- **Shape**: symmetric, skewed right (long tail of high values, typical of raw read counts), skewed left, or bimodal (two peaks, often two hidden groups).
- **Skewness**: 0 for symmetric; `stats.skew(df.MKI67)` gives 0.108 (nearly symmetric).
- **Q-Q plot**: points on the diagonal line mean the data is close to normal.
- **KDE and violin plots** compare whole distributions between groups.

```python
fig, axes = plt.subplots(1, 3, figsize=(14, 4))
sns.kdeplot(data=df, x="PTEN", hue="condition", fill=True, palette=pal, ax=axes[0])
stats.probplot(df.loc[df.condition == "Normal", "MYC"], dist="norm", plot=axes[1])
sns.violinplot(data=p, x="location", y="gravy", color="#a6cee3", ax=axes[2])
```

`sns.pairplot(df[["MYC", "MKI67", "PTEN", "condition"]], hue="condition")` draws histograms and scatter plots for every pair of variables at once: a fast first look at a new dataset.

### 4.11 Rules for clear charts

- Give every chart a title that states the finding (“MKI67 is higher in tumours”), labelled axes and units.
- Pick the chart for the question: distribution (histogram, box), comparison (bar), relationship (scatter), composition (stacked bar), change over time (line).
- Keep colours consistent and meaningful; avoid red-green pairs, which colour-blind readers cannot separate.
- Show the raw points when there are not too many.
- Avoid 3D effects and pie charts with many slices.

### 4.12 The figures

Six chart types on the practice data (sections 4.4 to 4.9):

![Six charts of the practice data](figures/figure_gallery.png)

Three ways to inspect a distribution (section 4.10): a density plot comparing groups, a Q-Q plot checking normality, and violin plots across categories.

![Density plot, Q-Q plot and violin plots](figures/figure_distributions.png)

## 5. SQL and database management

Most real data lives in databases, and SQL is how you pull out exactly the rows you need before analysing them in pandas. This section uses `variants.db`, a SQLite database of genetic variants, from Python. The companion **SQL notes** cover installation, database design and every command in more depth.

### 5.1 The database

| Table | Columns | Rows |
| --- | --- | --- |
| `samples` | sample\_id, patient, tissue (Tumour/Normal), county | 40 (20 patients, a tumour and a normal sample each) |
| `genes` | gene\_id, symbol, chromosome | 8 cancer genes |
| `variants` | variant\_id, sample\_id, gene\_id, position, ref, alt, consequence, quality, allele\_freq | 400 |

- **Variant**: a place where a sample’s DNA differs from the reference genome (`ref` base replaced by `alt`).
- **Consequence**: the effect on the protein. *Synonymous* changes nothing; *missense* swaps one amino acid; *nonsense* (early stop), *frameshift* and *splice* variants usually destroy the protein.
- **quality**: confidence in the variant call (higher is better; 30 is a common minimum).
- **allele\_freq**: the share of sequencing reads that carry the variant.

### 5.2 Running SQL from Python

SQLite comes with Python (`import sqlite3`); no server is needed. `pd.read_sql_query` returns the result as a DataFrame.

```python
import sqlite3, pandas as pd
con = sqlite3.connect("variants.db")

def q(sql, params=None):
    return pd.read_sql_query(sql, con, params=params)

q("SELECT name FROM sqlite_master WHERE type = 'table'")    # genes, samples, variants
```

For PostgreSQL or MySQL, install SQLAlchemy and a driver (`pip install sqlalchemy "psycopg[binary]"`), then `engine = sqlalchemy.create_engine("postgresql+psycopg://user:password@localhost/dbname")` and `pd.read_sql_query(sql, engine)`. In Jupyter, the `jupysql` extension (`pip install jupysql`) lets you write `%%sql` cells.

### 5.3 SQL fundamentals

SQL is **declarative**: you describe the result you want and the database works out how to get it. The parts of a query, in the order you write them:

```sql
SELECT   columns or calculations
FROM     table(s) and JOINs
WHERE    row filter
GROUP BY groups
HAVING   group filter
ORDER BY sorting
LIMIT    number of rows
```

The database runs them in a different order: FROM, WHERE, GROUP BY, HAVING, SELECT, ORDER BY, LIMIT.

### 5.4 SELECT, WHERE and ORDER BY

```python
q("SELECT * FROM variants LIMIT 3")                    # look at a few rows
q("SELECT COUNT(*) AS n FROM variants")                # 400

# High-confidence nonsense variants, best first
q("""
SELECT variant_id, sample_id, consequence, quality
FROM variants
WHERE consequence = 'nonsense' AND quality >= 80
ORDER BY quality DESC
""")                                                   # 6 rows; the top two score 99.0 and 97.7
```

Useful WHERE tools: `IN ('nonsense', 'frameshift')`, `BETWEEN 30 AND 60`, `LIKE 'BRCA%'`, `IS NULL`, combined with `AND`, `OR`, `NOT`.

**Passing values safely.** Never paste user input into SQL text; use placeholders (`?` in SQLite):

```python
gene = "TP53"
q("""SELECT v.* FROM variants v JOIN genes g ON v.gene_id = g.gene_id
     WHERE g.symbol = ?""", params=(gene,))
```

### 5.5 Aggregate functions

`COUNT`, `SUM`, `AVG`, `MIN`, `MAX` summarise many rows into one value.

```python
q("""
SELECT COUNT(*) AS total,
       SUM(CASE WHEN quality >= 30 THEN 1 ELSE 0 END) AS pass_qc,
       MIN(quality) AS lowest, MAX(quality) AS highest,
       ROUND(AVG(allele_freq), 3) AS mean_af
FROM variants
""")      # 400 total, 363 pass QC, lowest 5.0, highest 99.0, mean allele frequency 0.269
```

### 5.6 GROUP BY and HAVING

```python
# How common is each consequence?
q("""
SELECT consequence, COUNT(*) AS n, ROUND(AVG(quality), 1) AS mean_quality
FROM variants
GROUP BY consequence
ORDER BY n DESC
""")
```

| consequence | n | mean\_quality |
| --- | --- | --- |
| missense | 166 | 58.7 |
| synonymous | 141 | 60.0 |
| frameshift | 37 | 54.6 |
| nonsense | 32 | 66.9 |
| splice | 24 | 59.2 |

`HAVING` filters groups after counting (WHERE cannot, because it runs before grouping):

```python
# Genes with at least 50 variants
q("""
SELECT g.symbol, COUNT(*) AS n
FROM variants v JOIN genes g ON v.gene_id = g.gene_id
GROUP BY g.symbol
HAVING COUNT(*) >= 50
ORDER BY n DESC
""")       # TP53 87, KRAS 63, PIK3CA 55, EGFR 51
```

### 5.7 Joins

A join links rows from two tables through a shared key.

| Join | Keeps |
| --- | --- |
| INNER JOIN (or JOIN) | only rows that match in both tables |
| LEFT JOIN | every row of the left table, with NULLs where the right has no match |
| RIGHT JOIN / FULL OUTER JOIN | every row of the right table / of both |

```python
# Variant burden in tumour vs normal tissue
q("""
SELECT s.tissue,
       COUNT(*) AS n_variants,
       COUNT(DISTINCT v.sample_id) AS samples,
       ROUND(COUNT(*) * 1.0 / COUNT(DISTINCT v.sample_id), 2) AS per_sample
FROM variants v
JOIN samples s ON v.sample_id = s.sample_id
GROUP BY s.tissue
""")       # Normal: 132 variants, 6.6 per sample; Tumour: 268 variants, 13.4 per sample

# Samples with no variants at all (LEFT JOIN + IS NULL finds missing matches)
q("""
SELECT s.sample_id
FROM samples s LEFT JOIN variants v ON s.sample_id = v.sample_id
WHERE v.variant_id IS NULL
""")       # none: every sample has at least one
```

Tumours carry about twice as many variants: they accumulate mutations as they grow. (`* 1.0` forces decimal division in SQLite.)

### 5.8 Subqueries

A query inside another query.

```python
# Variants with above-average allele frequency
q("""SELECT COUNT(*) AS n FROM variants
     WHERE allele_freq > (SELECT AVG(allele_freq) FROM variants)""")     # 175

# Samples with the most variants in chromosome 17 genes (TP53, BRCA1)
q("""
SELECT sample_id, COUNT(*) AS n
FROM variants
WHERE gene_id IN (SELECT gene_id FROM genes WHERE chromosome = '17')
GROUP BY sample_id ORDER BY n DESC LIMIT 3
""")       # S037 10, S015 7, S009 6
```

### 5.9 CTEs (common table expressions)

A CTE names a subquery with `WITH`, so a long query reads top to bottom.

```python
# Mean variant burden (quality >= 30) per county
q("""
WITH burden AS (
    SELECT sample_id, COUNT(*) AS n
    FROM variants
    WHERE quality >= 30
    GROUP BY sample_id
)
SELECT s.county, ROUND(AVG(b.n), 2) AS mean_burden, COUNT(*) AS samples
FROM burden b JOIN samples s ON b.sample_id = s.sample_id
GROUP BY s.county
ORDER BY mean_burden DESC
""")       # Mombasa 11.4 (5 samples) ... Nairobi 7.88 (8 samples)
```

With only 5 to 9 samples per county, these differences are probably chance; test before claiming any regional effect (section 2.7).

### 5.10 Window functions

A window function calculates across related rows **without collapsing them**, unlike GROUP BY. Pattern: `function() OVER (PARTITION BY ... ORDER BY ...)`.

```python
# The three most mutated samples within each tissue
q("""
WITH burden AS (
    SELECT s.sample_id, s.tissue, COUNT(v.variant_id) AS n
    FROM samples s LEFT JOIN variants v ON v.sample_id = s.sample_id
    GROUP BY s.sample_id, s.tissue
)
SELECT * FROM (
    SELECT sample_id, tissue, n,
           RANK() OVER (PARTITION BY tissue ORDER BY n DESC) AS rk
    FROM burden
) WHERE rk <= 3
ORDER BY tissue, rk
""")
```

| sample\_id | tissue | n | rk |
| --- | --- | --- | --- |
| S038 | Normal | 16 | 1 |
| S016 | Normal | 13 | 2 |
| S028 | Normal | 11 | 3 |
| S009 | Tumour | 20 | 1 |
| S039 | Tumour | 19 | 2 |
| S037 | Tumour | 17 | 3 |

```python
# Each gene's share of all variants: an aggregate used as a window over the whole result
q("""
SELECT g.symbol, COUNT(*) AS n,
       ROUND(100.0 * COUNT(*) / SUM(COUNT(*)) OVER (), 1) AS pct
FROM variants v JOIN genes g ON v.gene_id = g.gene_id
GROUP BY g.symbol ORDER BY n DESC
""")       # TP53 87 (21.8%), KRAS 63 (15.8%), PIK3CA 55 (13.8%) ...

# Rank one sample's variants by quality, next to the sample's average
q("""
SELECT variant_id, quality,
       ROUND(AVG(quality) OVER (PARTITION BY sample_id), 1) AS sample_mean,
       ROW_NUMBER() OVER (PARTITION BY sample_id ORDER BY quality DESC) AS rn
FROM variants WHERE sample_id = 'S001'
""")       # 11 variants; best 75.2; sample mean 56.9
```

| Window function | Does |
| --- | --- |
| ROW\_NUMBER() | 1, 2, 3 ... with no ties |
| RANK() / DENSE\_RANK() | ranks with ties (RANK skips numbers after a tie) |
| LAG(col) / LEAD(col) | value from the previous / next row |
| SUM(col) OVER (ORDER BY ...) | running total |
| NTILE(4) | quartile groups |

TP53 is the most frequently mutated gene here, as in real human cancers.

### 5.11 SQL then pandas

A common workflow: let SQL filter and join, then analyse in pandas.

```python
variants = q("""
SELECT v.*, g.symbol, s.tissue, s.patient
FROM variants v
JOIN genes g   ON v.gene_id = g.gene_id
JOIN samples s ON v.sample_id = s.sample_id
WHERE v.quality >= 30
""")
pd.crosstab(variants["symbol"], variants["tissue"])      # variant counts per gene and tissue
con.close()
```

The pandas equivalents of SQL: `WHERE` is boolean filtering, `GROUP BY` is `groupby`, `JOIN` is `merge`, `ORDER BY` is `sort_values`, `LIMIT` is `head`, and window functions are `groupby(...).rank()`, `.shift()` and `.cumsum()`.

## 6. Machine learning fundamentals

Machine learning (ML) lets a computer learn patterns from examples instead of following rules a person wrote. On the practice data, five classic models tell tumour from normal samples with 73% to 90% test accuracy, a linear model predicts protein melting temperature with R² = 0.65, and K-means recovers three immune cell types perfectly.

### 6.1 What is machine learning?

- **Traditional programming**: rules + data give answers (“if MKI67 > 9, call it tumour”).
- **Machine learning**: data + answers give the rules; the model finds them.

Key words:

| Term | Meaning | Example |
| --- | --- | --- |
| Feature (X) | an input variable | expression of each gene |
| Target / label (y) | what we predict | Tumour or Normal |
| Sample / observation | one row | one patient sample |
| Model | the learned pattern | a logistic regression |
| Training | fitting the model to data | `model.fit(X_train, y_train)` |
| Prediction / inference | using it on new data | `model.predict(X_new)` |
| Hyperparameter | a setting you choose before training | tree depth, number of neighbours |

### 6.2 Types of machine learning

| Type | Has labels? | Tasks | Bioinformatics examples |
| --- | --- | --- | --- |
| Supervised | yes | regression (a number), classification (a category) | predict drug response; diagnose tumour vs normal; predict protein stability |
| Unsupervised | no | clustering, dimensionality reduction | find cell types in single-cell data; group patients by expression |
| Reinforcement | rewards | learn actions by trial and error | designing molecules step by step |

### 6.3 The scikit-learn workflow

Every scikit-learn model uses the same steps:

```python
from sklearn.model_selection import train_test_split
from sklearn.linear_model import LogisticRegression

model = LogisticRegression()          # 1. choose a model
model.fit(X_train, y_train)           # 2. learn from training data
predictions = model.predict(X_test)   # 3. predict on unseen data
model.score(X_test, y_test)           # 4. evaluate
```

### 6.4 Model training and testing

Never judge a model on the data it learned from: it can simply memorise. Split the data first.

- **Training set** (70-80%): the model learns from it.
- **Test set** (20-30%): locked away and used once at the end, to estimate performance on new samples.
- **Validation set or cross-validation**: used while choosing models and settings.

```python
import pandas as pd
from sklearn.model_selection import train_test_split

df = pd.read_csv("expression.csv").drop_duplicates().reset_index(drop=True)
gene_cols = list(df.columns[5:])
X = df[gene_cols]                                  # 20 gene features
y = (df["condition"] == "Tumour").astype(int)      # 1 = Tumour, 0 = Normal

X_train, X_test, y_train, y_test = train_test_split(
    X, y, test_size=0.25, stratify=y, random_state=42)
X_train.shape, X_test.shape                        # (90, 20), (30, 20)
```

`stratify=y` keeps the same tumour/normal mix in both sets; `random_state` makes the split repeatable.

**Cross-validation** (k-fold) splits the data into k parts, trains on k - 1 and tests on the remaining one, k times. The average score is more reliable than one split, especially with small datasets.

```python
from sklearn.model_selection import cross_val_score, StratifiedKFold
scores = cross_val_score(model, X, y, cv=StratifiedKFold(5, shuffle=True, random_state=42))
scores.mean(), scores.std()
```

**Pipelines** chain preprocessing and the model, so steps such as filling gaps and scaling learn only from training data. Doing them on the whole dataset first leaks test information into training (**data leakage**), giving falsely good scores.

```python
from sklearn.pipeline import make_pipeline
from sklearn.impute import SimpleImputer
from sklearn.preprocessing import StandardScaler

model = make_pipeline(SimpleImputer(strategy="median"), StandardScaler(), LogisticRegression(max_iter=1000))
```

### 6.5 Regression

Regression predicts a **number**. Task: predict a protein’s melting temperature (°C) from its properties.

**Linear regression** fits y = b0 + b1x1 + b2x2 + ...; each coefficient says how much y changes when that feature rises by one unit, with the others held fixed.

```python
from sklearn.compose import ColumnTransformer
from sklearn.preprocessing import OneHotEncoder, StandardScaler
from sklearn.pipeline import Pipeline
from sklearn.linear_model import LinearRegression
from sklearn.ensemble import RandomForestRegressor
from sklearn.metrics import mean_absolute_error, mean_squared_error, r2_score

p = pd.read_csv("proteins.csv")
num = ["length_aa", "mol_weight_kda", "isoelectric_point", "gravy"]
cat = ["organism", "location"]
X_tr, X_te, y_tr, y_te = train_test_split(p[num + cat], p["melting_temp_c"],
                                          test_size=0.25, random_state=42)

# numbers are scaled; categories become 0/1 columns (one-hot encoding)
prep = ColumnTransformer([("num", StandardScaler(), num),
                          ("cat", OneHotEncoder(drop="first"), cat)])
reg = Pipeline([("prep", prep), ("model", LinearRegression())]).fit(X_tr, y_tr)
pred = reg.predict(X_te)

mean_absolute_error(y_te, pred)          # 2.186 °C
mean_squared_error(y_te, pred) ** 0.5    # 2.631 °C (RMSE)
r2_score(y_te, pred)                     # 0.647
```

| Metric | Meaning | Good when |
| --- | --- | --- |
| MAE (mean absolute error) | average size of the error, in the target’s units | small |
| RMSE (root mean squared error) | like MAE but punishes big errors more | small |
| R² | share of the variation explained (1 = perfect, 0 = no better than the mean) | close to 1 |

Compare with a **baseline** that always predicts the training mean: its MAE is 3.694 °C, so the model roughly halves the error. The coefficients make sense: being from *T. thermophilus* adds 15.4 °C, and higher hydrophobicity (GRAVY) raises stability. Without the organism feature, R² falls to 0.168: the right features matter more than the choice of algorithm. A random forest regressor scored lower here (R² 0.566) because the true relationship is linear.

### 6.6 Classification

Classification predicts a **category**. Task: Tumour or Normal from 20 gene expression values. Five models, each in a pipeline with the same imputer, tested on the same 30 held-out samples:

```python
from sklearn.tree import DecisionTreeClassifier
from sklearn.ensemble import RandomForestClassifier
from sklearn.neighbors import KNeighborsClassifier
from sklearn.svm import SVC
from sklearn.metrics import accuracy_score, precision_score, recall_score, f1_score, roc_auc_score

imp = lambda: SimpleImputer(strategy="median")
models = {
    "Logistic regression": make_pipeline(imp(), StandardScaler(), LogisticRegression(max_iter=1000)),
    "Decision tree":       make_pipeline(imp(), DecisionTreeClassifier(max_depth=3, random_state=42)),
    "Random forest":       make_pipeline(imp(), RandomForestClassifier(n_estimators=300, random_state=42)),
    "KNN (k=7)":           make_pipeline(imp(), StandardScaler(), KNeighborsClassifier(n_neighbors=7)),
    "SVM (RBF)":           make_pipeline(imp(), StandardScaler(), SVC(probability=True, random_state=42)),
}
cv = StratifiedKFold(5, shuffle=True, random_state=42)
for name, m in models.items():
    m.fit(X_train, y_train)
    pred, prob = m.predict(X_test), m.predict_proba(X_test)[:, 1]
    print(name, accuracy_score(y_test, pred), f1_score(y_test, pred),
          roc_auc_score(y_test, prob), cross_val_score(m, X, y, cv=cv).mean())
```

| Model | Test accuracy | Precision | Recall | F1 | ROC AUC | 5-fold CV accuracy |
| --- | --- | --- | --- | --- | --- | --- |
| Logistic regression | 0.833 | 0.857 | 0.800 | 0.828 | 0.902 | 0.850 |
| Decision tree (depth 3) | 0.667 | 0.667 | 0.667 | 0.667 | 0.656 | 0.800 |
| Random forest | 0.867 | 0.867 | 0.867 | 0.867 | 0.913 | 0.850 |
| KNN (k = 7) | 0.733 | 0.733 | 0.733 | 0.733 | 0.822 | 0.733 |
| SVM (RBF kernel) | 0.900 | 0.929 | 0.867 | 0.897 | 0.871 | 0.858 |

With only 30 test samples, one sample changes accuracy by 3.3 points, so the cross-validation column is the fairer comparison: logistic regression, random forest and SVM are close (85-86%).

**Logistic regression** despite its name is a classifier: it passes a weighted sum of the features through the sigmoid curve to get a probability between 0 and 1. Its coefficients (on standardised features) show which genes push towards “tumour”: MKI67 +2.06, ERBB2 +1.04, MYC +0.71; and towards “normal”: CDKN2A -0.87.

### 6.7 Decision trees

A decision tree asks yes/no questions about features, choosing at each step the question that best separates the classes (measured by **Gini impurity** or **entropy**). It is easy to read and explain:

```python
from sklearn.tree import export_text
tree = models["Decision tree"][-1]           # the tree inside the pipeline
print(export_text(tree, feature_names=gene_cols))
```

```text
|--- MKI67 <= 8.68
|   |--- ERBB2 <= 9.96
|   |   |--- MYC <= 9.62  -> Normal
|   |   |--- MYC >  9.62  -> Tumour
|   |--- ERBB2 >  9.96    -> Tumour
|--- MKI67 >  8.68
|   |--- PTEN <= 8.87
|   |   |--- ERBB2 <= 7.61 -> Normal
|   |   |--- ERBB2 >  7.61 -> Tumour
|   |--- PTEN >  8.87
|   |   |--- CDH1 <= 6.46  -> Tumour
|   |   |--- CDH1 >  6.46  -> Normal
```

The first and most important split is on MKI67, a proliferation marker. Single trees are unstable and overfit easily (6.11).

### 6.8 Random forest

A random forest builds hundreds of decision trees, each on a random sample of rows and a random subset of features, and lets them vote. Averaging many varied trees cancels out their individual mistakes, so forests are accurate and robust with little tuning. They also rank features by importance:

```python
rf = models["Random forest"][-1]
pd.Series(rf.feature_importances_, index=gene_cols).sort_values(ascending=False).head(6)
# MKI67 0.293, MYC 0.091, PTEN 0.083, ERBB2 0.067, VEGFA 0.051, CDKN2A 0.045
```

The top six are six of the seven genes built into the data as different: the model rediscovered the biology. **Gradient boosting** (`GradientBoostingClassifier`, or XGBoost and LightGBM) builds trees one after another, each correcting the last; it often wins on tabular data.

### 6.9 K-nearest neighbours (KNN)

To classify a new sample, KNN finds the k most similar training samples (by distance) and takes a majority vote. There is no real training step. KNN needs **scaled** features, because distance is dominated by large-valued features, and it struggles when there are many irrelevant features: here 13 of the 20 genes are noise, which explains its weaker score. Choose k by cross-validation (6.13); odd values avoid ties.

### 6.10 Support vector machines (SVM)

An SVM finds the boundary that separates the classes with the **widest margin**. The **kernel trick** (the RBF kernel is the default) lets it draw curved boundaries. Key settings: `C` (low = smoother boundary, more tolerant of errors; high = fits training data tightly) and `gamma` for the RBF kernel. SVMs work well with many features and few samples, which is common in genomics. Scale the features first.

### 6.11 Overfitting and underfitting

- **Underfitting**: the model is too simple to capture the pattern; poor on training **and** test data (high **bias**).
- **Overfitting**: the model memorises training data, including noise; excellent on training data, poor on new data (high **variance**).
- The goal is the balance in between (the **bias-variance trade-off**).

```python
for depth in [1, 2, 3, 5, 10, None]:
    t = make_pipeline(imp(), DecisionTreeClassifier(max_depth=depth, random_state=42)).fit(X_train, y_train)
    print(depth, t.score(X_train, y_train), t.score(X_test, y_test))
```

| Tree depth | Training accuracy | Test accuracy |
| --- | --- | --- |
| 1 | 0.889 | 0.833 |
| 2 | 0.933 | 0.800 |
| 3 | 0.956 | 0.667 |
| 5 | 1.000 | 0.700 |
| 10 | 1.000 | 0.700 |
| unlimited | 1.000 | 0.700 |

Perfect training accuracy with much lower test accuracy is the signature of overfitting. Remedies: more data, simpler models (limit depth), **regularisation** (the `C` parameter in logistic regression and SVM; `alpha` in Ridge and Lasso regression), fewer features, ensembles (random forests) and early stopping in neural networks. The curse of genomics is many features (20,000 genes) and few samples (often under 100), which makes overfitting very easy.

### 6.12 Feature engineering

Feature engineering creates and selects the inputs that help a model most; it often matters more than the algorithm.

| Technique | Example | Code |
| --- | --- | --- |
| Scaling | put genes on the same scale | `StandardScaler()`, `MinMaxScaler()` |
| Encoding categories | organism to 0/1 columns | `OneHotEncoder()`, `pd.get_dummies()` |
| Transformations | log of skewed counts | `np.log2(counts + 1)` |
| Ratios and combinations | mass per residue | `p.mol_weight_kda * 1000 / p.length_aa` (about 110 Da, as expected) |
| Binning | acidic / neutral / basic proteins | `pd.cut(p.isoelectric_point, [0, 6, 8, 14], labels=[...])` |
| Indicator flags | is the organism a thermophile? | `(p.organism == "T. thermophilus").astype(int)` |
| Domain scores | proliferation signature | mean of MKI67, MYC, CCND1 |
| Sequence features | GC content, k-mer counts, amino acid composition | functions from section 1 |
| Feature selection | keep the most informative features | `SelectKBest`, model importances, Lasso |
| Dimensionality reduction | compress many genes to a few components | `PCA(n_components=10)` |

For sequences, **k-mer counting** turns DNA of any length into a fixed-length vector: the count of each possible 3-letter word (64 numbers).

### 6.13 Model evaluation

**Confusion matrix** for logistic regression on the 30 test samples:

|  | Predicted Normal | Predicted Tumour |
| --- | --- | --- |
| Actually Normal | 13 (true negatives) | 2 (false positives) |
| Actually Tumour | 3 (false negatives) | 12 (true positives) |

| Metric | Formula | Here | Question it answers |
| --- | --- | --- | --- |
| Accuracy | (TP + TN) / all | 25/30 = 0.833 | how often is it right? |
| Precision | TP / (TP + FP) | 12/14 = 0.857 | when it says tumour, how often is it right? |
| Recall (sensitivity) | TP / (TP + FN) | 12/15 = 0.800 | how many tumours does it find? |
| Specificity | TN / (TN + FP) | 13/15 = 0.867 | how many normals does it clear correctly? |
| F1 | 2 x P x R / (P + R) | 0.828 | balance of precision and recall |
| ROC AUC | area under the ROC curve | 0.902 | how well it ranks tumours above normals, over all thresholds (0.5 = guessing, 1 = perfect) |

```python
from sklearn.metrics import confusion_matrix, classification_report
confusion_matrix(y_test, pred)
print(classification_report(y_test, pred, target_names=["Normal", "Tumour"]))
```

Choose the metric by the cost of mistakes. In cancer screening, a missed tumour (false negative) is worse than a false alarm, so prioritise **recall**. With imbalanced classes (1 fraud in 1,000), accuracy is misleading: predicting “no fraud” every time scores 99.9%; use precision, recall, F1 or PR AUC instead.

**Hyperparameter tuning** with a grid search and cross-validation, on the training set only:

```python
from sklearn.model_selection import GridSearchCV
grid = GridSearchCV(make_pipeline(imp(), StandardScaler(), KNeighborsClassifier()),
                    {"kneighborsclassifier__n_neighbors": [1, 3, 5, 7, 9, 15, 25]}, cv=5)
grid.fit(X_train, y_train)
grid.best_params_, grid.best_score_      # k = 9, CV accuracy 0.844
grid.score(X_test, y_test)               # 0.867 on the untouched test set
```

### 6.14 Clustering (unsupervised learning)

Clustering groups similar samples without labels. Task: find cell types among 300 immune cells using 8 marker genes; the true types are hidden in `true_type` only to check the answer.

**K-means** places k centres, assigns each point to the nearest centre, moves each centre to the mean of its points, and repeats until stable. You must choose k.

```python
from sklearn.cluster import KMeans
from sklearn.metrics import silhouette_score, adjusted_rand_score

c = pd.read_csv("cells.csv")
markers = ["CD3E", "CD8A", "CD19", "MS4A1", "CD14", "LYZ", "NKG7", "ACTB"]
Xc = StandardScaler().fit_transform(c[markers])

for k in range(2, 7):                         # choosing k
    km = KMeans(n_clusters=k, n_init=10, random_state=42).fit(Xc)
    print(k, km.inertia_, silhouette_score(Xc, km.labels_))
```

| k | Inertia (within-cluster spread) | Silhouette score |
| --- | --- | --- |
| 2 | 1500.4 | 0.374 |
| 3 | 751.7 | **0.523** |
| 4 | 673.7 | 0.399 |
| 5 | 616.5 | 0.309 |
| 6 | 558.5 | 0.214 |

The **elbow method** looks for where inertia stops dropping sharply (k = 3); the **silhouette score** (from -1 to 1, higher means tighter, better-separated clusters) peaks at k = 3. Both point to three cell types.

```python
km = KMeans(n_clusters=3, n_init=10, random_state=42).fit(Xc)
c["cluster"] = km.labels_
pd.crosstab(c["cluster"], c["true_type"])     # each cluster holds exactly one cell type
adjusted_rand_score(c["true_type"], c["cluster"])    # 1.0 = perfect agreement
c.groupby("cluster")[markers].mean()          # name clusters by their markers
```

Cluster means name each group: high CD3E and CD8A are T cells; high CD19 and MS4A1 are B cells; high CD14 and LYZ are monocytes. This is how cell types are identified in real single-cell RNA sequencing, though real data is far noisier than this simulation.

Other clustering methods: **hierarchical clustering** (`AgglomerativeClustering`; builds a tree of merges, shown as a dendrogram; also perfect here) and **DBSCAN** (finds clusters of any shape and marks outliers).

### 6.15 Dimensionality reduction: PCA

**Principal component analysis** finds new axes (principal components) along which the data varies most, so many features can be viewed in 2 dimensions.

```python
from sklearn.decomposition import PCA
pca = PCA(n_components=2)
pcs = pca.fit_transform(Xc)
pca.explained_variance_ratio_      # [0.404, 0.328]: two components keep 73% of the variation
```

On the cells, PC1 and PC2 separate the three types clearly. On the expression data, the first three components explain only 9.4%, 8.3% and 7.9%, because most of its 20 genes are random noise: PCA reveals strong structure only when it exists. t-SNE and UMAP (`pip install umap-learn`) are non-linear alternatives widely used for single-cell data.

### 6.16 Figures

Confusion matrix, ROC curve, the overfitting curve and the cell clusters, drawn from the models above:

![Confusion matrix, ROC curve, overfitting curve and cell clusters](figures/figure_ml.png)

## 7. Deep learning fundamentals

Deep learning uses neural networks with many layers. It needs more data and computing power than classical machine learning but excels where features are hard to design by hand: images, text, and raw DNA or protein sequences. AlphaFold, which predicts protein structures, is a deep learning system.

The network in 7.4 is built with NumPy alone and was run; the PyTorch examples that follow were not run here (PyTorch is not installed in this environment), so test them in Google Colab, where PyTorch and a free GPU are ready.

### 7.1 Artificial neural networks (ANN)

A neural network is layers of simple units (**neurons**). Each neuron multiplies its inputs by **weights**, adds a **bias**, and passes the result through an **activation function**.

```latex
z = w_1x_1 + w_2x_2 + \dots + w_nx_n + b \qquad a = f(z)
```

```python
import numpy as np
sigmoid = lambda x: 1 / (1 + np.exp(-x))

x = np.array([9.5, 7.0])       # MKI67 and PTEN of one sample
w = np.array([0.8, -0.5])      # learned weights
b = -3.0
z = x @ w + b                  # 1.1
sigmoid(z)                     # 0.75: a 75% chance this is a tumour
```

- **Input layer**: one unit per feature (20 genes).
- **Hidden layers**: learn combinations of features; “deep” means more than one.
- **Output layer**: 1 unit with sigmoid for yes/no; n units with softmax for n classes; 1 plain unit for a number.

More layers and units can learn more complex patterns but overfit more easily.

### 7.2 Activation functions

Without them, stacked layers would collapse into one linear equation; activations give a network its power to model curves and interactions.

| Function | Formula | Output range | Use |
| --- | --- | --- | --- |
| Sigmoid | 1 / (1 + e^-z) | 0 to 1 | output layer for binary classification |
| Tanh | (e^z - e^-z)/(e^z + e^-z) | -1 to 1 | hidden layers in older networks, RNNs |
| ReLU | max(0, z) | 0 upwards | the default for hidden layers: fast, avoids vanishing gradients |
| Leaky ReLU | max(0.01z, z) | all | fixes “dead” ReLU units stuck at 0 |
| Softmax | e^z / sum(e^z) | sums to 1 | output layer for multi-class problems |

```python
z = np.array([-2.0, -0.5, 0.0, 0.5, 2.0])
sigmoid(z)        # [0.119 0.378 0.5   0.622 0.881]
np.tanh(z)        # [-0.964 -0.462  0.     0.462  0.964]
np.maximum(0, z)  # [0.  0.  0.  0.5 2. ]

def softmax(x):
    e = np.exp(x - x.max())
    return e / e.sum()
softmax(np.array([2.0, 1.0, 0.1]))     # [0.659 0.242 0.099]: probabilities that sum to 1
```

### 7.3 Forward propagation and backpropagation

**Forward propagation** passes data through the layers to a prediction. **Loss** measures how wrong that prediction is: binary cross-entropy for yes/no, categorical cross-entropy for several classes, mean squared error for numbers. **Backpropagation** uses the chain rule from calculus (section 2.10) to work out how much each weight contributed to the loss, and the **optimiser** (gradient descent, or better, Adam) nudges every weight downhill. One pass over all the training data is an **epoch**; data is usually processed in small **batches**.

### 7.4 A network built from scratch (NumPy)

Tumour versus normal from 20 genes, with one hidden layer of 8 ReLU units:

**Step 1: prepare the data.** Scaling matters more for networks than for most models. Both the imputer and the scaler are fitted on the training data only, so nothing leaks from the test set.

```python
import pandas as pd
from sklearn.model_selection import train_test_split
from sklearn.preprocessing import StandardScaler
from sklearn.impute import SimpleImputer

df = pd.read_csv("expression.csv").drop_duplicates().reset_index(drop=True)
genes = list(df.columns[5:])
X = df[genes].values
y = (df.condition == "Tumour").astype(int).values.reshape(-1, 1)
Xtr, Xte, ytr, yte = train_test_split(X, y, test_size=0.25, stratify=y, random_state=42)

imp = SimpleImputer(strategy="median").fit(Xtr)
sc = StandardScaler().fit(imp.transform(Xtr))
Xtr, Xte = sc.transform(imp.transform(Xtr)), sc.transform(imp.transform(Xte))
```

**Step 2: create the weights.** `W1` connects the 20 inputs to 8 hidden units and `W2` connects those to the single output: 177 numbers in all.

They start small and random. The scale `sqrt(2/n_inputs)` is **He initialisation**, chosen so the signal neither fades nor explodes as it crosses layers. Starting every weight at zero would leave all eight hidden units identical forever.

```python
rng = np.random.default_rng(0)
n_in, n_hidden = Xtr.shape[1], 8

W1 = rng.normal(0, np.sqrt(2 / n_in), (n_in, n_hidden)); b1 = np.zeros(n_hidden)
W2 = rng.normal(0, np.sqrt(1 / n_hidden), (n_hidden, 1)); b2 = np.zeros(1)

lr, lam = 0.05, 0.01        # learning rate, and L2 regularisation strength
```

**Step 3: the forward pass.** The data flows through the layers to a probability. Follow the shapes: 90 samples x 20 genes, into 90 x 8 hidden values, into 90 x 1 predictions.

```python
Z1 = Xtr @ W1 + b1          # weighted sums into the hidden layer
A1 = np.maximum(0, Z1)      # ReLU activation
Z2 = A1 @ W2 + b2           # into the output unit
A2 = sigmoid(Z2)            # a probability per sample

loss = -np.mean(ytr * np.log(A2 + 1e-9) + (1 - ytr) * np.log(1 - A2 + 1e-9))
```

That loss is **binary cross-entropy**: it punishes confident wrong answers heavily. The tiny `1e-9` keeps the logarithm away from zero.

**Step 4: the backward pass.** This is the chain rule, worked one layer at a time. `dZ2` is the error at the output; `dW2` spreads it over the hidden activations; `dZ1` carries it back, and the `(Z1 > 0)` term is the derivative of ReLU, which blocks the gradient wherever a unit was switched off.

```python
m = len(Xtr)
dZ2 = (A2 - ytr) / m
dW2 = A1.T @ dZ2 + lam * W2;  db2 = dZ2.sum(0)
dZ1 = (dZ2 @ W2.T) * (Z1 > 0)
dW1 = Xtr.T @ dZ1 + lam * W1; db1 = dZ1.sum(0)
```

**Step 5: the update, repeated.** Each weight moves a little against its gradient, and the whole cycle runs a thousand times.

```python
for epoch in range(1, 1001):
    # forward
    Z1 = Xtr @ W1 + b1
    A1 = np.maximum(0, Z1)
    A2 = sigmoid(A1 @ W2 + b2)
    loss = -np.mean(ytr * np.log(A2 + 1e-9) + (1 - ytr) * np.log(1 - A2 + 1e-9))

    # backward
    m = len(Xtr)
    dZ2 = (A2 - ytr) / m
    dW2 = A1.T @ dZ2 + lam * W2;  db2 = dZ2.sum(0)
    dZ1 = (dZ2 @ W2.T) * (Z1 > 0)
    dW1 = Xtr.T @ dZ1 + lam * W1; db1 = dZ1.sum(0)

    # update
    W1 -= lr * dW1; b1 -= lr * db1
    W2 -= lr * dW2; b2 -= lr * db2
```

| Epoch | Loss | Training accuracy |
| --- | --- | --- |
| 1 | 1.0195 | 0.311 |
| 100 | 0.4717 | 0.867 |
| 250 | 0.2163 | 0.922 |
| 500 | 0.0909 | 0.989 |
| 1000 | 0.0499 | 1.000 |

```python
pred = sigmoid(np.maximum(0, Xte @ W1 + b1) @ W2 + b2) > 0.5
(pred == yte).mean()        # 0.833 on the test set
```

The network reaches 100% on training data but 83.3% on the test set: with 90 training samples it has started memorising, and it does no better than plain logistic regression (section 6). **Deep learning needs a lot of data**; for small tabular datasets, classical models are usually the better choice.

### 7.5 The same network in PyTorch

```python
# pip install torch     (or in Colab, already installed)
import torch, torch.nn as nn

model = nn.Sequential(
    nn.Linear(20, 16), nn.ReLU(), nn.Dropout(0.3),
    nn.Linear(16, 8),  nn.ReLU(),
    nn.Linear(8, 1))
loss_fn = nn.BCEWithLogitsLoss()
opt = torch.optim.Adam(model.parameters(), lr=0.01, weight_decay=1e-3)

Xt = torch.tensor(Xtr, dtype=torch.float32); yt = torch.tensor(ytr, dtype=torch.float32)
for epoch in range(200):
    opt.zero_grad()
    loss = loss_fn(model(Xt), yt)
    loss.backward()        # backpropagation
    opt.step()             # update the weights

model.eval()
with torch.no_grad():
    acc = ((torch.sigmoid(model(torch.tensor(Xte, dtype=torch.float32))) > 0.5).numpy() == yte).mean()
```

In Keras the same model is `keras.Sequential([layers.Dense(16, activation="relu"), layers.Dropout(0.3), layers.Dense(8, activation="relu"), layers.Dense(1, activation="sigmoid")])`, then `model.compile(...)` and `model.fit(Xtr, ytr, epochs=200, validation_split=0.2)`.

**Fighting overfitting in networks**: dropout (randomly switch off units during training), weight decay (L2), early stopping (watch validation loss), batch normalisation, and more or augmented data.

### 7.6 Convolutional neural networks (CNN)

A CNN slides small **filters** over the input to detect local patterns, no matter where they appear. In images the filters find edges and textures; in DNA they find **motifs** such as a transcription factor binding site.

- **Convolution layer**: filters scan the input and produce feature maps.
- **Pooling layer**: shrinks the maps, keeping the strongest signals.
- **Dense layers**: combine everything into the final prediction.

For DNA, one-hot encode the sequence (section 3.1) to a 4 x L matrix and use 1D convolutions. A CNN to detect the TATA box in `sequences.fasta`:

```python
import torch.nn as nn

class MotifCNN(nn.Module):
    def __init__(self, seq_len=120):
        super().__init__()
        self.net = nn.Sequential(
            nn.Conv1d(4, 16, kernel_size=8), nn.ReLU(),   # 16 filters, each 8 bases wide
            nn.MaxPool1d(2),
            nn.Conv1d(16, 32, kernel_size=4), nn.ReLU(),
            nn.AdaptiveMaxPool1d(1),                      # strongest signal per filter
            nn.Flatten(), nn.Linear(32, 1))
    def forward(self, x):          # x: (batch, 4, sequence length)
        return self.net(x)
```

After training, each learned filter can be turned into a position weight matrix and compared with known motif databases (JASPAR) to see what the network discovered. Real tools built this way include DeepBind, Basset and DeepSEA. Twelve sequences are far too few to train this; generate a few thousand with the same script to experiment.

### 7.7 Recurrent neural networks (RNN)

An RNN reads a sequence one step at a time, carrying a **hidden state** that remembers earlier steps: suited to text, time series and biological sequences. Plain RNNs forget long-range information (the **vanishing gradient** problem), so **LSTM** and **GRU** variants add gates that decide what to keep and what to forget. A **bidirectional** RNN reads the sequence both ways, which matters for DNA because signals can lie either side of a site.

```python
class SeqRNN(nn.Module):
    def __init__(self):
        super().__init__()
        self.rnn = nn.LSTM(input_size=4, hidden_size=32, batch_first=True, bidirectional=True)
        self.fc = nn.Linear(64, 1)        # 32 units x 2 directions
    def forward(self, x):                 # x: (batch, length, 4)
        out, _ = self.rnn(x)
        return self.fc(out[:, -1, :])     # use the final time step
```

### 7.8 Transformers (introduction)

Transformers replaced RNNs for most sequence tasks. Instead of reading step by step, **self-attention** lets every position look at every other position at once, so the whole sequence is processed in parallel and long-range relationships are captured directly.

For each position the model makes a **query (Q)**, a **key (K)** and a **value (V)**. Attention compares each query with every key, turns the scores into weights with softmax, and mixes the values accordingly:

```latex
\text{Attention}(Q,K,V) = \text{softmax}\!\left(\frac{QK^{\top}}{\sqrt{d_k}}\right)V
```

```python
rng = np.random.default_rng(1)
d = 4
E = rng.normal(size=(3, d))                       # 3 tokens (codons), each a vector of 4 numbers
Wq, Wk, Wv = (rng.normal(size=(d, d)) for _ in range(3))
Q, K, V = E @ Wq, E @ Wk, E @ Wv
scores = Q @ K.T / np.sqrt(d)                     # how much each token attends to each other
weights = np.apply_along_axis(softmax, 1, scores) # each row sums to 1
output = weights @ V                              # (3, 4): each token now carries context

weights.round(2)
# [[0.99 0.01 0.  ]     token 1 attends almost entirely to itself
#  [0.02 0.12 0.86]     token 2 attends mostly to token 3
#  [0.04 0.2  0.76]]
```

A full transformer adds: **multi-head attention** (several attention patterns in parallel), **positional encodings** (attention alone has no sense of order), feed-forward layers, residual connections and layer normalisation.

**Transformers in biology**

| Model | Trained on | Used for |
| --- | --- | --- |
| ESM-2 (Meta) | 65 million protein sequences | protein embeddings, structure and function prediction |
| AlphaFold 2 and 3 | known structures | 3D protein structure from sequence |
| DNABERT, Nucleotide Transformer | genomes | regulatory elements, variant effects |
| scGPT, Geneformer | single-cell atlases | cell type prediction, perturbation effects |

These are **pretrained** on huge unlabelled datasets, then **fine-tuned** on your small labelled dataset: this **transfer learning** is what makes deep learning practical for biology, where labels are scarce. Most are available through the Hugging Face library (`pip install transformers`).

### 7.9 When to use deep learning

| Use classical machine learning | Use deep learning |
| --- | --- |
| Tabular data, fewer than a few thousand rows | images, raw sequences, text, audio |
| Features already meaningful (gene expression) | features must be learned from raw input |
| You must explain the model | accuracy matters more than interpretability |
| Little computing power | GPU available, or a pretrained model to fine-tune |

For the datasets in these notes, classical models win. Deep learning starts to pay off with thousands of sequences, images, or when you fine-tune a pretrained model.

## 8. Essential data science tools

These are the programs you will use every day. Learn Jupyter and Git first; the rest can wait until you need them.

### 8.1 Jupyter Notebook and JupyterLab

A notebook mixes code, results, charts and explanation in one document. It suits exploration, teaching and reporting, which is why it is the standard tool in data science.

```bash
pip install jupyterlab        # or it comes with Anaconda
jupyter lab                   # opens in your browser at localhost:8888
```

- A **cell** holds code or text (Markdown). **Shift+Enter** runs a cell and moves on; **Ctrl+Enter** runs it and stays.
- Press **Esc** then: `a` insert a cell above, `b` below, `dd` delete, `m` make it Markdown, `y` make it code.
- The **kernel** keeps your variables in memory. If results stop making sense, use *Kernel > Restart and Run All*: cells run out of order are the commonest source of confusion.
- Magic commands: `%timeit expression` (how fast?), `%matplotlib inline`, `%load_ext autoreload`, `!pip install package` (run a shell command).
- Save a notebook as `.ipynb`; share it on GitHub, which renders it, or export to HTML or PDF with *File > Save and Export*.

Habits that keep notebooks usable: one topic per notebook, clear headings in Markdown, no hidden state (it should run top to bottom), and move reusable functions into a `.py` file that the notebook imports.

### 8.2 Google Colab

Colab runs notebooks on Google’s computers, free, with nothing to install: open colab.research.google.com.

- Most libraries are preinstalled; add others with `!pip install biopython`.
- Free **GPU** for deep learning: *Runtime > Change runtime type > T4 GPU*. Check with `import torch; torch.cuda.is_available()`.
- Read your own files: `from google.colab import files; files.upload()`, or mount Google Drive:

```python
from google.colab import drive
drive.mount("/content/drive")
df = pd.read_csv("/content/drive/MyDrive/data/expression.csv")
```

- Sessions disconnect after a few hours of inactivity and files in `/content` are then lost, so save results to Drive.
- Colab is ideal where internet is available but a powerful computer is not.

### 8.3 VS Code

For scripts, packages and larger projects, a code editor beats a notebook.

1. Install from code.visualstudio.com.
2. Extensions to add: **Python**, **Jupyter** (notebooks inside VS Code), **Pylance**, **Rainbow CSV**, **GitLens**.
3. Ctrl+Shift+P then *Python: Select Interpreter*: choose your virtual environment or conda environment.
4. Useful: F5 debugging with breakpoints, the integrated terminal (Ctrl+\`), and Ctrl+Shift+P for everything else.

### 8.4 Git and GitHub

**Git** records the history of your project on your computer; **GitHub** stores a copy online for backup and collaboration.

```bash
git config --global user.name "Your Name"
git config --global user.email "you@example.com"

git init                         # start tracking this folder
git status                       # what has changed?
git add analysis.py              # stage a file (git add . for everything)
git commit -m "Add differential expression analysis"
git log --oneline                # see the history

git remote add origin https://github.com/<you>/<repo>.git
git branch -M main
git push -u origin main          # upload (asks for a personal access token, not your password)

git pull                         # get others' changes
git checkout -b new-feature      # work on a branch
git clone https://github.com/<someone>/<repo>.git
```

Always add a `.gitignore` file so that data, secrets and clutter stay out of the repository:

```gitignore
venv/
__pycache__/
*.pyc
.ipynb_checkpoints/
.env
data/raw/
*.csv
*.db
```

For a data science repository, include a `README.md` (what the project does, how to run it), `requirements.txt` (`pip freeze > requirements.txt`), the notebooks, the scripts, and small sample data only. Never commit patient data, passwords or API keys. Large files belong in Git LFS or cloud storage, not in Git.

### 8.5 Scikit-learn

The classical machine learning library used throughout section 6. What to remember:

- Everything follows `fit`, `predict`, `transform` and `score`.
- Always wrap preprocessing and the model in a `Pipeline`, so nothing leaks from the test set.
- `train_test_split`, `cross_val_score` and `GridSearchCV` handle evaluation and tuning.
- The user guide at scikit-learn.org is excellent, and its “choosing the right estimator” flowchart is worth printing.

Related libraries: **statsmodels** for statistical tests and regression tables with p-values, **XGBoost** and **LightGBM** for gradient boosting, **imbalanced-learn** for rare classes, **SHAP** for explaining model predictions, and **Biopython**, **scanpy** (single-cell) and **Biotite** for bioinformatics.

### 8.6 Power BI and Tableau

These build interactive dashboards for people who do not code: filters, drill-downs and charts that update themselves.

|  | Power BI | Tableau |
| --- | --- | --- |
| Cost | Desktop free on Windows; sharing needs a paid plan | Tableau Public free (your work becomes public); Desktop is paid |
| Strengths | Excel and Microsoft integration, DAX formulas | very strong visual design, fast exploration |
| Data sources | Excel, CSV, SQL databases, web APIs, Python scripts | the same |
| Learning | drag and drop, then DAX | drag and drop, then calculated fields |

A typical workflow: clean the data in pandas, save it as CSV or write it to a database, connect the dashboard tool to that, and publish for others. Free alternatives you can code: **Streamlit** (`pip install streamlit`, then `streamlit run app.py`) turns a Python script into a web app in minutes; **Plotly Dash** and **Shiny for Python** do the same with more control; **Plotly** alone adds interactive charts to notebooks.

```python
# app.py: a small Streamlit dashboard for the expression data
import streamlit as st, pandas as pd, seaborn as sns, matplotlib.pyplot as plt

df = pd.read_csv("expression.csv").drop_duplicates()
st.title("Gene expression explorer")
gene = st.selectbox("Gene", df.columns[5:])
fig, ax = plt.subplots()
sns.boxplot(data=df, x="condition", y=gene, ax=ax)
st.pyplot(fig)
st.write(df.groupby("condition")[gene].describe())
```

### 8.7 Other tools worth knowing

| Tool | Purpose |
| --- | --- |
| conda / venv / uv | keep each project’s packages separate |
| Docker | package a whole analysis environment so it runs identically anywhere |
| Snakemake or Nextflow | run multi-step bioinformatics pipelines reproducibly |
| DVC | version control for large data files |
| MLflow | track experiments: parameters, metrics and models |
| Kaggle | free datasets, notebooks and competitions for practice |
| Quarto | publish notebooks as reports, websites or papers |

## 9. Practical projects

Projects are where the concepts stick. Each one below lists the question, the data, the steps and what a finished result looks like. Work in a notebook, write up the findings, and push the repository to GitHub (section 8.4): a portfolio of three or four finished projects is worth more than a dozen certificates.

### A project template

```text
project-name/
    README.md              # question, data, method, findings, how to run
    requirements.txt
    data/raw/              # never edited (and usually not committed)
    data/processed/
    notebooks/01_eda.ipynb, 02_model.ipynb
    src/                   # reusable functions
    reports/figures/
```

Every project follows the same arc: **question, data, clean, explore, model, evaluate, communicate**, with an honest list of limitations at the end.

### 9.1 Exploratory data analysis on a real dataset

**Question**: what distinguishes tumour from normal samples, and which genes travel together?

**Data**: `expression.csv`, then repeat on a real dataset from NCBI GEO, the TCGA cancer atlas, or any Kaggle dataset.

**Steps**

1. Load, check shape and types, remove the 3 duplicates, standardise the `sex` labels, fill missing values within each condition (section 3).
2. Summarise: `describe()`, counts per condition, batch and sex.
3. Plot every gene’s distribution; box plots by condition; a correlation heatmap; PCA coloured by condition and by batch (a batch effect would show as clustering by batch).
4. Test each gene with a Welch t-test and correct with the Benjamini-Hochberg FDR (section 2.7).
5. Draw a volcano plot and a clustered heatmap of the significant genes.

**Expected result**: six genes significant after correction (MKI67, MYC, PTEN, ERBB2, CDKN2A, VEGFA), MKI67 the strongest at a 2.2 log2 fold change; MYC and MKI67 correlated at r = 0.47; batches balanced.

**Write-up**: a one-page summary with the volcano plot, the table of significant genes, and the caveat that 120 samples cannot settle small effects such as CCND1.

### 9.2 Sales prediction (regression): protein melting temperature

The same technique as sales forecasting, applied to a protein property. **Question**: can we predict how stable a protein is from its sequence properties?

**Data**: `proteins.csv`.

**Steps**

1. EDA: distributions, melting temperature by organism and location, correlation of each numeric feature with the target.
2. Engineer features: mass per residue, a thermophile flag, charge class (section 6.12).
3. Split, then build a pipeline (scale numbers, one-hot encode categories).
4. Compare linear regression, Ridge, random forest and gradient boosting with cross-validation.
5. Report MAE, RMSE and R² against a baseline that always predicts the mean.
6. Plot predicted against actual values, and the residuals; inspect the largest errors.

**Expected result**: linear regression reaches MAE 2.19 °C and R² 0.65, against a baseline MAE of 3.69 °C. Organism dominates: without it, R² collapses to 0.17.

**Extension**: for real work, compute features from actual sequences with Biopython (`ProteinAnalysis` gives molecular weight, isoelectric point, GRAVY and amino acid composition) using proteins downloaded from UniProt.

### 9.3 Customer churn prediction: patients lost to follow-up

Churn means a customer leaving; in a clinic it means a patient who stops attending. The modelling is identical.

**Data**: generate `followup.csv` (800 patients, 13.6% drop out):

```python
import numpy as np, pandas as pd
rng = np.random.default_rng(7)
n = 800
age = rng.integers(18, 85, n)
dist = rng.exponential(25, n).clip(1, 200)          # km to the clinic
visits = rng.poisson(4, n)                          # previous visits
sms = rng.choice([0, 1], n, p=[0.4, 0.6])           # reminder messages
sev = rng.choice(["Mild", "Moderate", "Severe"], n, p=[0.4, 0.4, 0.2])

lin = -1.0 + 0.25*(age-50)/10 + 0.020*dist - 0.45*visits - 1.1*sms + 0.9*(sev == "Mild")
churn = rng.binomial(1, 1 / (1 + np.exp(-lin)))

care = pd.DataFrame(dict(age=age, distance_km=dist.round(1), prior_visits=visits,
                         sms_reminders=sms, severity=sev, dropped_out=churn))
care.to_csv("followup.csv", index=False)
```

**Steps**: EDA by outcome; pipeline with scaling and one-hot encoding; logistic regression and random forest; evaluate with ROC AUC, precision, recall and average precision (the classes are imbalanced, so accuracy is misleading); read the coefficients; rank patients by predicted risk.

**Expected result**: ROC AUC 0.82, average precision 0.50. Coefficients (standardised) show SMS reminders -1.06 and prior visits -0.98 protect against dropout, while distance +0.58 and age +0.72 raise it.

**The point of the project**: turn the model into an action. “Phone the top 50 highest-risk patients before their appointment” is worth more than any AUC. Note too that a correlation here does not prove that sending more reminders would help.

### 9.4 House price prediction

The classic beginner regression project; do it on real data to practise messy inputs.

**Data**: the Ames Housing dataset (`from sklearn.datasets import fetch_openml; fetch_openml(name="house_prices", as_frame=True)`), or Kaggle’s House Prices competition.

**Steps**: handle many missing values and dozens of categorical columns; log-transform the skewed price; engineer age and total area; compare Ridge, Lasso, random forest and gradient boosting; tune with `GridSearchCV`; interpret with SHAP values; submit to Kaggle to see your score ranked.

**Skills gained**: preprocessing pipelines for mixed data types, regularisation, and judging error in the units people care about.

### 9.5 Customer segmentation: single-cell clustering

Segmenting shoppers and identifying cell types are the same unsupervised problem.

**Data**: `cells.csv` (300 cells, 8 markers), then a real dataset through `scanpy` (`pip install scanpy`), which has tutorials using public PBMC data.

**Steps**: scale the markers; choose k with the elbow and silhouette methods; run K-means and hierarchical clustering; visualise with PCA, and with UMAP for real data; name each cluster from its marker means; check the agreement with the known labels using the adjusted Rand index.

**Expected result**: k = 3 (silhouette 0.52), three clusters matching T cells, B cells and monocytes exactly (ARI = 1.0). Real single-cell data is noisier, so expect ARI around 0.6 to 0.9 and some clusters that need manual interpretation.

### 9.6 Fraud detection: rare variant or rare event detection

**The challenge**: the positive class is very rare, so a model that always says “no” is 99% accurate and useless.

**Data**: the Kaggle credit card fraud dataset (0.17% fraud), or simulate rare pathogenic variants among the 400 in `variants.db` (nonsense, frameshift and splice variants with high allele frequency make a reasonable “positive” label).

**Techniques to practise**

| Technique | Code |
| --- | --- |
| Right metrics | precision, recall, F1, PR AUC (`average_precision_score`), never accuracy |
| Class weights | `LogisticRegression(class_weight="balanced")`, `RandomForestClassifier(class_weight="balanced")` |
| Resampling | `pip install imbalanced-learn`, then SMOTE **inside** the pipeline, fitted on training folds only |
| Threshold tuning | pick the probability cut-off from the precision-recall curve, not the default 0.5 |
| Anomaly detection | `IsolationForest`, `LocalOutlierFactor` when positives are too few to learn from |
| Stratified CV | keeps the rare class present in every fold |

**Expected lesson**: moving the decision threshold trades precision against recall; the right point depends on the cost of each error, which is a decision for the organisation, not the model.

### 9.7 Recommendation system

**Question**: given a gene (or a film, or a product), which others behave most similarly?

**Data**: `expression.csv` for gene-gene similarity; MovieLens for the classic version.

**Content-based approach** (similar items by their features):

```python
from sklearn.preprocessing import StandardScaler
from sklearn.neighbors import NearestNeighbors

df = pd.read_csv("expression.csv").drop_duplicates()
genes = list(df.columns[5:])
profiles = StandardScaler().fit_transform(df[genes].fillna(df[genes].median()).T)   # one row per gene
nn = NearestNeighbors(n_neighbors=4, metric="cosine").fit(profiles)
dist, idx = nn.kneighbors(profiles[[genes.index("MYC")]])
[genes[i] for i in idx[0]]        # MYC and its three most similar genes
```

**Collaborative filtering** (people who liked this also liked that) uses a user-item matrix and matrix factorisation (`scikit-surprise`, or `TruncatedSVD` in scikit-learn). In biology the same mathematics powers “guilt by association”: genes with correlated expression across many samples often share a function, which is how new genes get provisional annotations.

**Evaluation**: hide some known pairs and check whether the system recovers them (precision at k, recall at k).

### 9.8 How to keep learning

- **Finish and publish.** A small finished project beats a large abandoned one. Write the README as though a stranger will run it.
- **Use real, messy data**: NCBI GEO and SRA, UniProt, Ensembl, the UCSC Genome Browser, TCGA, Kaggle, the Kenya Open Data portal, WHO and World Bank data.
- **Read other people’s code**: Kaggle notebooks, the scanpy and scikit-learn tutorials.
- **Learn the domain, not only the tools.** In bioinformatics, the biology decides which analyses are meaningful; batch effects, library size and multiple testing matter more than the choice of algorithm.
- **Be honest about uncertainty.** Report confidence intervals, say what the data cannot answer, and never present a correlation as a cause.
- **Protect the data you hold.** Patient and genomic data is personal data under Kenya’s Data Protection Act, 2019: collect the minimum, keep it secure, de-identify before sharing, and get ethical approval for research on human samples.

### Suggested order of study

1. Python (section 1), 3 to 4 weeks.
2. NumPy and pandas (section 3), 3 weeks, with project 9.1.
3. Statistics (section 2) and visualisation (section 4), 4 weeks.
4. SQL (section 5), 2 weeks.
5. Machine learning (section 6), 6 weeks, with projects 9.2, 9.3 and 9.5.
6. Deep learning (section 7), 4 weeks or more, only after the rest is comfortable.
7. Tools (section 8) throughout, not as a separate stage.
