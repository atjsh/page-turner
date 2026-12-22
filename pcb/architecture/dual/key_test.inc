#include "preflight.inc"
_Static_assert(sizeof(struct trial_press)==12, "queue fixture");
static void tap_ble(unsigned position) {
    assert(!immediate_press(position,true,page_ticket()));
    assert(!immediate_press(position,true,page_ticket())); // duplicate down
    assert(!immediate_press(position,false,page_ticket()));
    assert(!held);
}
static void preflight_cases(void) {
    int prior=reads;
    transport=0;
    assert(immediate_press(0,true,page_ticket()));
    assert(!immediate_press(0,false,page_ticket()));
    assert(reads==prior && !held && !scan_work.pending);
    transport=1;
    tap_ble(1);
    wired=true; // power changed between capture and the low-priority worker
    drain(&scan_work);
    assert(reads==prior && !checked_work.pending);
    wired=false;
    now=UINT32_MAX-2;
    tap_ble(0);
    assert(unsampled.n==1 && !emitted);
    now+=4;
    drain(&scan_work);
    assert(checked_work.pending && !emitted && reads==prior+1);
    drop_after_down=true;
    drain(&checked_work);
    assert(emitted==2 && !held); // release still raised after ticket invalidation
    drop_after_down=false;
    tap_ble(0);
    ++generation;
    drain(&scan_work);
    assert(!checked_work.pending && reads==prior+1);
    tap_ble(1);
    drain(&scan_work);
    ++generation;
    drain(&checked_work);
    assert(emitted==2);
    tap_ble(0);
    drain(&scan_work);
    transport=0;
    drain(&checked_work);
    assert(emitted==2); // never redirect an old BLE action to USB
    transport=1;
    tap_ble(1);
    now+=51;
    drain(&scan_work);
    assert(!checked_work.pending);
    tap_ble(1);
    drain(&scan_work);
    now+=11;
    drain(&checked_work);
    assert(emitted==2);
    for (int i=0;i<5;i++) tap_ble(i%2);
    assert(unsampled.n==4 && !held);
    for(int i=0;i<4;i++) drain(&scan_work);
    drain(&checked_work);
    assert(emitted==10 && !held && !unsampled.n && !checked_presses.n);
    // The ticket stores the low 31 generation bits. Exercise the wrapped
    // high bit and back pressure on the checked queue independently.
    generation=INT32_MIN+2;
    for(int i=0;i<5;i++) {
        tap_ble(i%2);
        drain(&scan_work);
    }
    assert(checked_presses.n==4 && !held);
    drain(&checked_work);
    assert(emitted==18 && !checked_presses.n);
    assert(delay==250 && slot_watch.pending);
    wired=true;
    prior=reads;
    drain(&slot_watch);
    assert(!slot_watch.pending && reads==prior); // USB skips the battery-only monitor
    wired=false;
    // Losing either slot immediately before a tap suppresses both edges.
    for (int i=0;i<3;i++) {
        cell=(struct required_pair){0};
        fail=false;
        read_pair(1481,1481,100);
        tap_ble(1);
        if (i<2) codes[2*i]=0; else fail=true;
        if (!setjmp(stop)) { drain(&scan_work); assert(0); }
        assert(cell.stopped && !checked_work.pending && emitted==18 && !held);
    }
    cell=(struct required_pair){0};
    fail=false;
    read_pair(1481,1481,100);
    assert(slot_watch.pending && delay==250);
    codes[2]=0;
    if (!setjmp(stop)) { drain(&slot_watch); assert(0); }
    assert(cell.stopped);
    cell=(struct required_pair){0};
    read_pair(1481,1481,100);
    puts("BLE preflight, USB bypass, stale and overflow suppression, release, loss of A/B, failed scan, 250 ms recheck OK");
}
