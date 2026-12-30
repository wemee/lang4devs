#include <stdio.h>

void upper(char *s) { s[0] = 'F'; }

int main(void) {
    char a[] = "foo";
    char *b = "foo";
    upper(a);
    printf("%s\n", a);
    fflush(stdout);
    upper(b);
    printf("%s\n", b);
}
