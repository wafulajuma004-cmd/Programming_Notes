#include <stddef.h>

/* Writes the reverse complement of `in` (length n) into `out`.
   `out` must have room for n bytes. Returns the number of bases that were
   not A, C, G or T (they become N). */
size_t revcomp(const char *in, char *out, size_t n) {
    size_t unknown = 0;
    for (size_t i = 0; i < n; i++) {
        char b = in[n - 1 - i];
        char c;
        switch (b) {
            case 'A': c = 'T'; break;
            case 'T': c = 'A'; break;
            case 'G': c = 'C'; break;
            case 'C': c = 'G'; break;
            default:  c = 'N'; unknown++; break;
        }
        out[i] = c;
    }
    return unknown;
}
