#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/shm.h>

#define MAP_SIZE (1u << 16)

static uint8_t dummy_map[MAP_SIZE];

static uint8_t *current_map = dummy_map;

static uint32_t next_guard = 1;

void __sanitizer_cov_trace_pc_guard_init(uint32_t *start, uint32_t *stop) {
    if (start == stop || *start) return;
    for (uint32_t *g = start; g < stop; g++) {
        *g = next_guard++;
        if (next_guard >= MAP_SIZE)
            next_guard = 1;
    }
}

void __sanitizer_cov_trace_pc_guard(uint32_t *guard) {
    current_map[*guard]++;
}

__attribute__((constructor))
static void minifuzz_attach(void) {
    const char *id = getenv("MINIFUZZ_SHM_ID");
    if (!id) return;
    void *p = shmat(atoi(id), NULL, 0);
    if (p == (void *)-1) {
        perror("minifuzz: shmat");
        exit(1);
    }
    current_map = p;
}
