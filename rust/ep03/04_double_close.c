#include <stdio.h>
#include <fcntl.h>
#include <unistd.h>

struct File { int fd; };

void send(struct File f) {
    printf("送出，關掉 %d\n", f.fd);
    close(f.fd);
}

int main(void) {
    struct File a = { open("a.txt", O_CREAT | O_RDWR, 0600) };
    send(a);

    struct File b = { open("b.txt", O_CREAT | O_RDWR, 0600) };
    printf("b 拿到 %d\n", b.fd);

    send(a);
    if (write(b.fd, "hi", 2) < 0) perror("寫 b 失敗");
}
