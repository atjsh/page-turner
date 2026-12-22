#include "harness.inc"
#include "supply.h"

static int generation, purge_count, sample_count;
static uint32_t due;
static struct battery cell;
static int adc_cell, adc_vdd;
struct k_work { void (*handler)(struct k_work *); };
#define K_WORK_DELAYABLE_DEFINE(name, fn) static struct k_work name = {fn}
#define K_MSEC(x) (x)
#define atomic_clear(p) atomic_set((p), 0)
static void atomic_inc(atomic_t *p) { (*p)++; }
static void k_work_reschedule(struct k_work *work, uint32_t delay) { due = now + delay; }
void page_link_changed(void) { generation++; }
void page_purge_reports(void) { purge_count++; }
#include "transition.inc"

// Stub only the ADC transaction, exercise the ARM decision functions directly.
static void sample(void) {
    if (!source_settled()) return;
    sample_count++;
    if (supply_stop(&cell, adc_cell, adc_vdd, usb_power(), false)) power_warning();
    approved = supply_for(&cell, usb_power());
    pending = 0;
}

static unsigned boundaries(void) {
    unsigned checks=0;
    for (int usb=0;usb<2;usb++) for (int mv=0;mv<=3500;mv+=25)
        for (int rail=2200;rail<=2500;rail++) {
            struct battery b={0};
            bool blocked=rail < 2400 || (!usb && mv < 2650);
            assert(supply_stop(&b,mv,rail,usb,false)==blocked);
            assert(supply_for(&b,usb)==(blocked ? BLOCKED : usb ? WIRED : WIRELESS));
            assert(supply_for(&b,!usb)==BLOCKED);
            if (blocked) {
                assert(!b.can_pair && supply_stop(&b,3100,3000,true,false));
            } else {
                if (!mv) assert(usb && b.state==ABSENT && !b.level);
                assert(supply_stop(&b,mv,rail,usb,true));
            }
            checks++;
        }
    for (int usb=0;usb<2;usb++) for (int v=2200;v<=2500;v++) {
        struct battery b={0};
        assert(!supply_stop(&b,2900,2650,usb,false) && b.level==50);
        assert(supply_stop(&b,2900,v,usb,false)==(v<=2300));
        checks++;
    }
    struct battery old={0};
    assert(!supply_stop(&old,0,3000,true,false));
    for (int i=1;i<=3;i++) {
        assert(supply_stop(&old,-1,-1,true,false)==(i==3));
        assert(supply_for(&old,true)==BLOCKED);
    }
    return checks;
}

static void handover(uint32_t start, unsigned bounce, unsigned buttons, int mv) {
    reset(start);
    event(32|buttons);
    generation=1; purge_count=sample_count=0;
    pending=0; last_source=1; source_epoch=0;
    cell=(struct battery){0};
    adc_vdd=3050; adc_cell=mv;
    sample();
    page_enable();
    assert(ticket_allowed() && held==buttons && approved==WIRED);
    int old=generation;
    now+=3600000; // was wired for an hour
    for (unsigned i=0;i<=2*bounce;i++) {
        now+=3;
        event(buttons | (i%2 ? 32:0));
        page_source_changed();
        assert(!ticket_allowed());
        sample();
        assert(sample_count==1 && !ticket_allowed());
    }
    assert(purge_count==(int)(1+2*bounce));
    assert(atomic_get(&source_epoch)==purge_count && generation!=old);
    assert(due==now+SETTLE_MS && !ready_to_sleep());
    now=due-1;
    sample();
    assert(!ticket_allowed());
    now++;
    adc_vdd=2600;
    if (!setjmp(off)) check_source.handler(&check_source);
    if (mv < 2650) {
        assert(slept && !armed && !regs.GPREGRET2 && !ticket_allowed());
        return;
    }
    assert(sample_count==2 && !slept && ticket_allowed() && approved==WIRELESS);
    for (unsigned pos=0;pos<2;pos++) {
        assert(!deliver(&held,pos,true,old,generation));
        assert(!deliver(&held,pos,true,generation,generation));
        assert(!deliver(&held,pos,false,0,generation));
        assert(deliver(&held,pos,true,generation,generation));
        assert(!deliver(&held,pos,false,generation,generation));
    }
    event(0);
    now=(uint32_t)last_press_ms+MAX_SLEEP_MS-1;
    assert(!ready_to_sleep());
    now++;
    assert(ready_to_sleep());
}

int main(void) {
    regressions();
    unsigned boots=0, transfers=0;
    for (int cut=0;cut<=302;cut++) for (int buttons=0;buttons<4;buttons++) {
        reset(0);
        tick=0; unplug=cut;
        regs.RESETREAS=0;
        event(32|buttons);
        assert(!page_update() && regs.GPREGRET2==(0xA0|NORMAL));
        boots++;
    }
    const int volts[]={0,2450,2649,2650,2900,3100};
    for (unsigned i=0;i<6;i++) for (unsigned k=0;k<4;k++)
        for (unsigned b=0;b<5;b++) for (int wrap=0;wrap<=1;wrap++) {
            handover(wrap ? UINT32_MAX-3600030u : 0,b,k,volts[i]);
            transfers++;
        }
    printf("%u voltage checks, %u cold starts, %u cable transitions OK\n",
           boundaries(),boots,transfers);
}
