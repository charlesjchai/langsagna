#include <setjmp.h>

void panik_attacc(const char *str) {
    // GOODBYE
    longjmp(*(jmp_buf *)str, 0);
}