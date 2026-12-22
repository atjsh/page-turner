// Exercise the code included in the ARM sleep build with deterministic peripheral inputs.
#include <assert.h>
#include <setjmp.h>
#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include "keys.h"
#include "coin.h"

enum { MAX_SLEEP_MS = 900000, ZMK_ACTIVITY_IDLE, ZMK_ACTIVITY_SLEEP,
       POWER_USBREGSTATUS_VBUSDETECT_Msk = 1, NRF_GPIO_PIN_SENSE_LOW = 3,
       NRF_GPIO_PIN_PULLUP, BUTTON_DFU };
static struct { uint32_t USBREGSTATUS, EVENTS_POFWARN, GPREGRET2, RESETREAS; } regs;
#define NRF_POWER (&regs)
static struct { uint32_t EVENTS_PORT; } gpio;
#define NRF_GPIOTE (&gpio)
typedef int32_t atomic_t;
atomic_t page_sample_busy;
static int32_t atomic_get(atomic_t *v) {return *v;}
static void atomic_set(atomic_t *v, int32_t x) {*v=x;}
static int state, locked, post_suspend, suspend_error, resumed, slept, suspended;
static uint32_t now, pressed, armed;
static bool usb_detected;
static jmp_buf off;
#define activity_state state
static void set_state(int s) {state=s;}
static unsigned irq_lock(void) {assert(!locked); locked=1; return 0;}
static void irq_unlock(unsigned key) {assert(locked && !key); locked=0;}
static bool is_usb_power_present(void) {return usb_detected;}
static bool nrf_gpio_pin_read(unsigned pin) {return !(pressed & (1u << pin));}
static int nrf_gpio_pin_sense_get(unsigned pin) {
    return (armed & (1u << pin)) ? NRF_GPIO_PIN_SENSE_LOW : 0;
}
static void nrf_gpio_cfg_default(unsigned pin) {armed &= ~(1u << pin);}
static void nrf_gpio_cfg_input(unsigned pin, int mode) {
    assert(pin==LEFT_PIN && mode==NRF_GPIO_PIN_PULLUP);
}
static void nrf_delay_ms(unsigned ms) {assert(ms==15 || ms==10);}
static bool button_pressed(unsigned index) {
    assert(index==BUTTON_DFU);
    return !nrf_gpio_pin_read(RIGHT_PIN);
}
static uint32_t k_uptime_get_32(void) {return now;}
static void sys_poweroff(void) { assert(locked); slept=1; longjmp(off, 1); }
static int zmk_pm_suspend_devices(void);
static void zmk_pm_resume_devices(void) {assert(!locked); resumed++;}
#include "sleep.inc"
#include "warning.inc"
#include "loader.inc"
static uint8_t held;
#include "enable.inc"

static void event(int bits) {
    pressed = ((bits & 1) ? 1u<<LEFT_PIN : 0) | ((bits & 2) ? 1u<<RIGHT_PIN : 0);
    armed = ((bits & 4) ? 0 : 1u<<LEFT_PIN) | ((bits & 8) ? 0 : 1u<<RIGHT_PIN);
    usb_detected = (bits & 16) != 0;
    regs.USBREGSTATUS = (bits & 32) ? 1 : 0;
    page_sample_busy = (bits & 64) != 0;
    regs.EVENTS_POFWARN = (bits & 128) != 0;
    if (bits & 256) page_press();
    gpio.EVENTS_PORT = (bits & 512) != 0;
}
static int zmk_pm_suspend_devices(void) {
    assert(!locked && state==ZMK_ACTIVITY_SLEEP);
    suspended++;
    if (post_suspend >= 0) event(post_suspend);
    return suspend_error;
}
static void reset(uint32_t start) {
    state=ZMK_ACTIVITY_IDLE;
    suspended = resumed = slept = locked = suspend_error = 0;
    post_suspend = -1;
    regs.GPREGRET2=0xA1;
    event(0);
    now=start;
    page_press();
}
static bool run(void) {
    if (!setjmp(off)) try_sleep();
    if (slept) {
        assert(suspended==1 && !resumed && ready_to_sleep());
        assert(!regs.GPREGRET2 && state==ZMK_ACTIVITY_SLEEP);
    } else {
        assert(!locked && suspended==resumed && state==ZMK_ACTIVITY_IDLE);
    }
    return slept != 0;
}

static unsigned timeout_checks(void) {
    unsigned count=0;
    const uint32_t start[]={0,INT32_MAX-51u,UINT32_MAX-77u};
    const uint32_t ages[]={0,840000,899999,900000,900001,960000};
    for (unsigned i=0; i<3; ++i) {
        for (unsigned j=0;j<6;++j) {
            for (int b=0;b<1024;++b) {
                reset(start[i]);
                now += ages[j];
                event(b);
                bool expected = j>=3 && b==0;
                assert(run()==expected);
                assert(suspended==expected);
                ++count;
            }
        }
        for (int b=0;b<1024;++b) {
            for (int err=0;err<2;++err) {
                reset(start[i]);
                now += MAX_SLEEP_MS;
                post_suspend=b;
                suspend_error=-err;
                assert(run()==(!err && !b));
                assert(suspended==1);
                ++count;
            }
        }
    }
    // Keep the PIN low across timeout, then test the first quiet check after release.
    reset(0);
    now = 840000;
    held = 0;
    assert(deliver(&held,0,true,1,1));
    assert(!deliver(&held,0,true,1,1));
    assert(!deliver(&held,0,false,1,1));
    page_press();
    now += 60000;
    assert(!run()); // first deadline expired, the press at 14 minutes reset it
    now += 840000;
    event(3);
    assert(!run());
    event(12); // scanning, IRQ sense not yet restored
    assert(!run());
    event(512); // edge latched before the interrupt is serviced
    assert(!run());
    event(0);
    assert(run());
    return count;
}

static void shutdown(void) {
    reset(0);
    event(3);
    if (!setjmp(off)) power_warning();
    assert(slept && !armed && !regs.GPREGRET2 && !suspended);
    reset(0);
    event(32);
    if (!setjmp(off)) power_warning();
    assert(!slept && !locked && armed);
    struct battery b={0};
    assert(!observe(&b,3000,2600,false,false));
    assert(observe(&b,2500,2390,false,false));
    assert(b.stopped && !b.can_pair);
    for (int i=0;i<200;i++) assert(!observe(&b,3000,2600,false,false) && b.stopped);
}

// Run the loader command selector, then model the application receiving key edges.
// A wake press may already be up when input becomes enabled. Neither case should tap.
static void wake(void) {
    for (int usb=0;usb<2;++usb) for (unsigned buttons=0;buttons<4;++buttons) {
        reset(0);
        event(buttons | (usb?32:0));
        regs.RESETREAS=usb?1u<<22:1u<<16;
        assert(!page_update() && regs.GPREGRET2==(0xA0|NORMAL));
        enabled=0;
        page_enable();
        assert(enabled && held==buttons);
        for(unsigned i=0;i<2;++i) {
            if (buttons & (1u<<i)) assert(!deliver(&held,i,true,1,1));
            assert(!deliver(&held,i,false,0,1));
            assert(!deliver(&held,i,true,0,1)); // not ready at capture
            assert(!deliver(&held,i,true,1,1)); // held until reconnect
            assert(!deliver(&held,i,false,1,1));
            assert(!deliver(&held,i,true,1,2)); // superseded endpoint
            assert(!deliver(&held,i,false,2,2));
            assert(deliver(&held,i,true,2,2));
            assert(!deliver(&held,i,false,2,2));
        }
    }
}

int main(void) {
    unsigned n=timeout_checks();
    shutdown();
    wake();
    printf("%u timeout and suspend checks, held keys, warning stop, loader and reconnect OK\n", n);
}
