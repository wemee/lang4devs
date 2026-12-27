#include <stdio.h>
int main(void) {
    int n = 3;
    const int * const p = &n;
    n = 4;
    printf("%d\n", *p);
}
