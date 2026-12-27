int main(void) {
    int n = 1, m = 2;
    const int *p2 = &n;        *p2 = 5;
    int * const p3 = &n;       p3 = &m;
    const int * const p4 = &n; *p4 = 5; p4 = &m;
}
