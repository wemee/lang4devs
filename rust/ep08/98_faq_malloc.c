#include <stdio.h>
#include <stdlib.h>
#include <string.h>

void done(char *s) { free(s); }

char *make(void) {
    char *s = malloc(4);
    strcpy(s, "foo");
    done(s);
    return s;
}

int main(void) {
    printf("%s\n", make());
}
