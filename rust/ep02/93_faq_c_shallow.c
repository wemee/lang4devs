#include <stdio.h>
#include <stdlib.h>
struct Vec { int *data; int len; };
int main(void) {
    int *mem = malloc(3 * sizeof(int));
    mem[0] = 1;
    const struct Vec a = { mem, 3 };
    a.data[0] = 99;
    printf("%d\n", a.data[0]);
    free(a.data);
}
