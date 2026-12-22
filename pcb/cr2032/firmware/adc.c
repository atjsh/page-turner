// Compile the ARM sample routine itself and inject a nested work callback at adc_read.
#include "harness.inc"
#include "supply.h"

static atomic_t can_pair, published_level;
static struct battery cell;
static bool available = true, calibrate = true;
static unsigned measurements, notifications, mode;
static int adc;
struct k_work { void (*handler)(struct k_work *); };
struct adc_sequence { unsigned channels; int16_t *buffer; unsigned buffer_size, resolution; bool calibrate; };
#define K_WORK_DELAYABLE_DEFINE(name, fn) static struct k_work name = {fn}
#define K_MSEC(x) (x)
#define MAX(a,b) ((a)>(b)?(a):(b))
#define BIT(a) (1u<<(a))
#define atomic_clear(p) atomic_set((p),0)
static void atomic_inc(atomic_t *p) { ++*p; }
static bool atomic_cas(atomic_t *v,int from,int to) {
    if (*v!=from) return false;
    *v=to; return true;
}
static void k_work_reschedule(struct k_work *work, uint32_t delay) { ++notifications; }
static void k_msleep(unsigned delay) { now+=delay; }
void page_link_changed(void) {}
void page_purge_reports(void) {}
#include "transition.inc"

static int adc_read(int dev, struct adc_sequence *s) {
    assert(page_sample_busy && s->channels==3 && s->resolution==12 && s->buffer_size==4);
    measurements++;
    s->buffer[0] = 1480;  // 2.999 V
    s->buffer[1] = 3015;  // 2.650 V
    if (mode==1) {
        mode=0;
        check_source.handler(&check_source);
        assert(page_sample_busy);
    } else if (mode==2) {
        regs.USBREGSTATUS=1;
        page_source_changed();
    }
    return 0;
}
#include "sample.inc"

int main(void) {
    regressions();
    reset(1234);
    mode=1;
    sample();
    assert(measurements==1 && !page_sample_busy && published_level==99 && ticket_allowed());
    mode=2;
    sample();
    assert(!page_sample_busy && !ticket_allowed() && pending && notifications>=1);
    now+=49;
    mode=0;
    sample();
    assert(measurements==2 && !ticket_allowed() && !page_sample_busy);
    now++;
    mode=1;
    check_source.handler(&check_source);
    assert(measurements==3 && approved==WIRED && !page_sample_busy && !pending);
    assert(ticket_allowed() && !can_pair);
    regs.USBREGSTATUS=0;
    assert(!ticket_allowed());
    sample();
    assert(pending && !ticket_allowed() && measurements==3);
    now+=50;
    sample();
    assert(approved==WIRELESS && ticket_allowed() && measurements==4 && can_pair);
    puts("Single ADC owner, source edge during conversion, missed callback and 50 ms settle OK");
}
