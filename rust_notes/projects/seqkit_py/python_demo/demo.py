import seqkit

print(seqkit.gc_content("ATGCGC"))
print(sorted(seqkit.kmer_counts("ATATGC", 2).items()))
print(seqkit.gc_many(["GGCC", "ATAT", "ACGT"]))

f = seqkit.ReadFilter(5)
for read in ["ACGTACGT", "ACG", "ACGTNACGT", "GGGGGG"]:
    print(read, f.accept(read))
print(f)

try:
    seqkit.gc_content("")
except ValueError as e:
    print("ValueError:", e)
