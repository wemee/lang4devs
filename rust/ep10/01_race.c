#include <pthread.h>
#include <stdio.h>

int n = 0;
void *add(void *arg) {
    for (int i = 0; i < 1000000; i++) n++;
    return arg;
}

int main(void) {
    pthread_t a, b;
    pthread_create(&a, NULL, add, NULL);
    pthread_create(&b, NULL, add, NULL);
    pthread_join(a, NULL);
    pthread_join(b, NULL);
    printf("%d\n", n);
}
