// 32-bit 的每一個數字，照「偶數除以 2，奇數乘 3 加 1」走，是不是都會到 1。
// 只要走到比自己小的數字就可以停：比它小的前面都驗證過了。偶數第一步就變小，所以只跑奇數。
// gcc -O3 全部跑一次.c -o all && ./all 從第幾份 總共幾份
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
int main(int argc, char **argv) {
    uint64_t part = atoi(argv[1]), parts = atoi(argv[2]), top = 1, at = 1, count = 0;
    for (uint64_t n = 3 + 2 * part; n < (1ULL << 32); n += 2 * parts) {
        uint64_t x = n;
        while (x >= n) {
            if (x & 1) {
                if (x > (UINT64_MAX - 1) / 3) { printf("%llu 超過 64-bit\n", (unsigned long long)n); return 1; }
                x = 3 * x + 1;
                if (x > top) { top = x; at = n; }
            } else x >>= 1;
        }
        count++;
    }
    printf("第 %llu 份：%llu 個奇數都會停。最高到 %llu（從 %llu 開始）\n", (unsigned long long)part, (unsigned long long)count, (unsigned long long)top, (unsigned long long)at);
}
