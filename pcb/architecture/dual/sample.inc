// Only the sensor worker owns the pair. The power interrupt never waits for it.
static atomic_t link_supply;
extern void page_radio_changed(void);

bool page_radio_ok(void) {
    return atomic_get(&link_supply) == (usb_power() ? 2 : 1);
}

#include "watch.inc"

static void sample(void) {
    int16_t raw[3];
    struct adc_sequence sequence = {
        .channels = BIT(0) | BIT(1) | BIT(2), .buffer = raw, .buffer_size = sizeof(raw),
        .resolution = 12, .calibrate = calibrate,
    };
    bool on_usb = usb_power();
    bool valid = available && adc_read(adc, &sequence) == 0;
    if (valid && ((cell.slot[0] == ABSENT && slot_raw(raw[0]) >= CELL_ABSENT_MV) ||
                  (cell.slot[1] == ABSENT && slot_raw(raw[2]) >= CELL_ABSENT_MV))) {
        k_msleep(15);
        valid = adc_read(adc, &sequence) == 0;
    }
    if (valid) calibrate = false;
    // Do not start battery service with a sample taken on the USB rail.
    bool usb = usb_power();
    if (on_usb != usb) {
        valid = available && adc_read(adc, &sequence) == 0 && usb == usb_power();
        usb = usb_power();
    }
    int a = valid ? slot_raw(raw[0]) : -1;
    int b = valid ? slot_raw(raw[2]) : -1;
    int vdd = valid ? supply_raw(raw[1]) : -1;
    if (pair_sample(&cell, a, b, vdd, usb, false)) {
        power_warning();
        // Only a late VBUS assertion can return from power_warning().
        cell = (struct required_pair){0};
        pair_sample(&cell, a, b, vdd, true, false);
    }
    atomic_set(&can_pair, cell.can_pair);
    int source = cell.radio ? (cell.usb ? 2 : 1) : 0;
    if (atomic_set(&link_supply, source) != source) {
        atomic_inc(&generation);
        page_radio_changed();
    }
    schedule_check();
}
