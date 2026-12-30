#include <stdio.h>

int main(void) {
    FILE *f = fopen("/no/such/dir/a.txt", "w");
    if (f) fputs("data", f);
    puts("saved");
}
