#include <stdint.h>
#include <stdlib.h>
#include <string.h>

static volatile int depth;

static char *volatile keep;

int LLVMFuzzerTestOneInput(const uint8_t *data, size_t size) {
    depth = 0;
    if (size >= 5 && data[0] == 'F') {
        depth = 1;
        if (data[1] == 'U') {
            depth = 2;
            if (data[2] == 'Z') {
                depth = 3;
                if (data[3] == 'Z') {
                    depth = 4;
                    if (data[4] == '!') {
                        char *buf = malloc(4);
                        keep = buf;
                        memcpy(keep, data, size);
                        free(buf);
                    }
                }
            }
        }
    }
    return 0;
}
