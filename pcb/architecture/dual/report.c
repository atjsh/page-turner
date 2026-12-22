// Exercise the trial sensor worker and ZMK's actual BAS update with host doubles.
#include "pair.h"
#include <assert.h>
#include <string.h>
#include <stdio.h>
#include <setjmp.h>
#define BIT(n) (1u<<(n))
#define IS_ENABLED(x) (x)
#define CONFIG_ZMK_BATTERY_REPORTING_FETCH_MODE_STATE_OF_CHARGE 1
#define CONFIG_BT_BAS 1
#define LOG_DBG(...)
#define LOG_ERR(...)
#define LOG_WRN(...)
#define SENSOR_CHAN_GAUGE_STATE_OF_CHARGE 0
#define atomic_inc(p) (*(p))++
#define atomic_get(p) (*(p))
typedef int atomic_t;
static int atomic_set(int *p,int v) { int old = *p; *p=v; return old; }
struct device { int unused; };
struct adc_sequence { int channels; void *buffer; int buffer_size, resolution; bool calibrate; };
static int16_t codes[3];
static int adc, can_pair, generation, changes, waits;
#include "queue_test.h"
static bool wired, available=true, calibrate=true, fail;
static struct required_pair cell;
static jmp_buf stop;
static bool usb_power(void) { return wired; }
static void power_warning(void) { assert(!wired); longjmp(stop,1); }
static void k_msleep(int ms) { assert(ms==15); waits++; }
static int adc_read(int d, struct adc_sequence *s) {
    reads++;
    assert(s->channels==7 && s->buffer_size==sizeof(codes) && s->resolution==12);
    memcpy(s->buffer,codes,sizeof(codes));
    return fail ? -1 : 0;
}
void page_radio_changed(void) { changes++; }
#include "sample.inc"

struct zmk_battery_state_changed { int state_of_charge; };
struct sensor_value { int val1; };
static int last_state_of_charge, published=100;
static int raise_zmk_battery_state_changed(struct zmk_battery_state_changed change) { return 0; }
static int sensor_sample_fetch_chan(const struct device *d, int chan) { sample(); return 0; }
static int sensor_channel_get(const struct device *d,int chan,struct sensor_value *v) {
    v->val1=cell.level; return 0;
}
static int bt_bas_set_battery_level(int value) { published=value; return 0; }
static int bt_bas_get_battery_level(void) { return published; }
#include "bas.inc"

static void read_pair(int a, int b, int expected) {
    codes[0]=a; codes[1]=3072; codes[2]=b;
    assert(!zmk_battery_update(NULL));
    assert(published == expected);
}
#include "key_test.inc"
int main(void) {
    wired=true;
    page_start_watch();
    assert(!slot_watch.pending);
    read_pair(0,0,0);
    assert(!page_radio_ok() && !can_pair);
    read_pair(1481,1431,50);
    assert(waits==1 && !can_pair && page_radio_ok());
    read_pair(1431,1481,50);
    read_pair(1481,1481,100);
    read_pair(-10,1481,0);
    assert(cell.slot[0]==UNKNOWN && !page_radio_ok());
    fail=true;
    read_pair(1481,1481,0);
    assert(cell.slot[1]==UNKNOWN && !page_radio_ok());
    fail=false;
    read_pair(1481,1481,100);
    wired=false;
    assert(!page_radio_ok());
    read_pair(1481,1481,100);
    assert(page_radio_ok() && can_pair);
    preflight_cases();
    if (!setjmp(stop)) {
        read_pair(1481,0,0);
        assert(0);
    }
    assert(cell.stopped && published==100 && changes>=3);
    puts("BAS 0/50/100, limiting slot swap, invalid ADC, USB removal, stop without final notification OK");
}
