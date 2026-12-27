#include <stdio.h>
#include <stdlib.h>

void show(int *v) {
    printf("%d\n", v[0]);
}

void send(int *v) {
    printf("送出 %d\n", v[0]);
    free(v);
}

int main(void) {
    int *a = malloc(3 * sizeof(int));
    a[0] = 99;
    show(a);
    send(a);
    show(a);
}
