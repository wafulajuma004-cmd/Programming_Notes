#include <stdio.h>
#include "seqffi.h"

int main(void) {
    const char *seqs[] = {"ATGCGC", "ATATAT", "GGGG", ""};
    for (int i = 0; i < 4; i++) {
        printf("C says: GC(\"%s\") = %.3f\n", seqs[i], seq_gc_content(seqs[i]));
    }
    printf("C says: GC(NULL) = %.3f\n", seq_gc_content(NULL));
    return 0;
}
