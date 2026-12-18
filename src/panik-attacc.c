#include <setjmp.h>

void panik_attacc(const char *str) {
    // I warned you
    longjmp(*(jmp_buf *)str, 0);
}