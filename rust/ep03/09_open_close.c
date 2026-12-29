#include <stdio.h>
#include <fcntl.h>
#include <unistd.h>

// 影片裡只放 open、write、close 三行，這裡多了 printf，讓你看到每一步的結果
int main(void) {
    int fd = open("a.txt", O_CREAT | O_RDWR, 0600);
    printf("open 拿到 %d\n", fd);
    printf("write 寫了 %zd\n", write(fd, "hi", 2));
    printf("close 回傳 %d\n", close(fd));
    printf("關掉後再 write 回傳 %zd\n", write(fd, "hi", 2));
}
