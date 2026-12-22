// Zephyr native simulation with real settings/NVS and synthetic records.
#include <zephyr/kernel.h>
#include <zephyr/settings/settings.h>
#include <zephyr/storage/flash_map.h>
#include <string.h>
#include "soc.h"
#include "posix_board_if.h"
#include "pair.h"

BUILD_ASSERT(FIXED_PARTITION_OFFSET(storage_partition) == 0xf8000);
BUILD_ASSERT(FIXED_PARTITION_SIZE(storage_partition) == 0x8000);
#define CHECK(x) do { if (!(x)) { printk("FAIL %d\n", __LINE__); posix_exit(1); } } while(0)

static uint32_t records[2];
static int read_record(const char *name, size_t n, settings_read_cb read_cb, void *arg, void *user) {
    int i = !strcmp(name, "bond") ? 0 : !strcmp(name, "keys") ? 1 : -1;
    CHECK(i >= 0 && n == sizeof(records[i]));
    CHECK(read_cb(arg, &records[i], n) == n);
    return 0;
}

int main(void) {
    const uint32_t sentinels[] = {0xa71b2345, 0x5051};
    CHECK(!settings_subsys_init());
    CHECK(!settings_load_subtree_direct("trial", read_record, NULL));
    if (records[0] == 0 && records[1] == 0) {
        CHECK(!settings_save_one("trial/bond", &sentinels[0], sizeof(uint32_t)));
        CHECK(!settings_save_one("trial/keys", &sentinels[1], sizeof(uint32_t)));
        printk("NVS seed OK\n");
    } else {
        CHECK(!memcmp(records, sentinels, sizeof(records)));
        struct required_pair pair = {0};
        CHECK(!pair_sample(&pair, 3000, 2900, 2700, false, false) && pair.level == 50);
        CHECK(pair_sample(&pair, 3000, 0, 2600, false, false));
        CHECK(pair_sample(&pair, 3000, 3000, 2700, false, false));
        printk("NVS reopen and stop OK\n");
    }
    posix_exit(0);
    return 0;
}
