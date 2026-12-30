#include <stdio.h>

void upper(char *s) { s[0] = 'F'; }

int main(void) {
    const char *b = "foo";
    upper(b);
    printf("%s\n", b);
}
