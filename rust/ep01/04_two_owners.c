#include <stdio.h>
#include <stdlib.h>

void finish(int *p) {
    printf("%d\n", p[0]);
    fflush(stdout);
    free(p);
}

int main(void) {
    int *a = malloc(3 * sizeof(int));
    int *b = a;
    b[0] = 99;
    finish(a);
    finish(b);
}
