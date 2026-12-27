#include <stdio.h>

int main(void) {
    int n = 3;
    const int *p = &n;
    *(int *)p = 4;
    printf("%d\n", n);
}
