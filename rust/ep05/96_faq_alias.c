#include <stdio.h>

void add_twice(int *dst, const int *src) {
    *dst += *src;
    *dst += *src;
}

int main(void) {
    int a = 1, b = 1;
    add_twice(&a, &b);
    printf("%d\n", a);

    a = 1;
    add_twice(&a, &a);
    printf("%d\n", a);
}
