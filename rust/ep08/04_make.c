#include <stdio.h>

char *make(void) {
    char s[] = "foo";
    return s;
}

int main(void) {
    printf("%s\n", make());
}
