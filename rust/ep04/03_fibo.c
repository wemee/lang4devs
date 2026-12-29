#include <stdint.h>
#include <stdio.h>

int8_t fibo(int8_t n) {
    if (n < 2) return n;
    return fibo(n - 1) + fibo(n - 2);
}

int main(void) {
    printf("%d\n", fibo(13));
}
