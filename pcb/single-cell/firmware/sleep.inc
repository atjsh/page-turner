// Included from ZMK activity.c only for this nRF52840 experiment.
// Capture every debounced DOWN, even when a tap is suppressed during reconnect.
static atomic_t last_press_ms;
extern atomic_t page_sample_busy;

void page_press(void) { atomic_set(&last_press_ms, k_uptime_get_32()); }

static bool released_and_armed(uint32_t pin) {
    return nrf_gpio_pin_read(pin) && nrf_gpio_pin_sense_get(pin) == NRF_GPIO_PIN_SENSE_LOW;
}

static bool ready_to_sleep(void) {
    uint32_t elapsed = k_uptime_get_32() - (uint32_t)atomic_get(&last_press_ms);
    return elapsed >= MAX_SLEEP_MS && released_and_armed(LEFT_PIN) &&
           released_and_armed(RIGHT_PIN) && !NRF_GPIOTE->EVENTS_PORT &&
           !is_usb_power_present() &&
           !(NRF_POWER->USBREGSTATUS & POWER_USBREGSTATUS_VBUSDETECT_Msk) &&
           !atomic_get(&page_sample_busy) && !NRF_POWER->EVENTS_POFWARN;
}

static void try_sleep(void) {
    if (!ready_to_sleep()) return;

    int previous = activity_state;
    set_state(ZMK_ACTIVITY_SLEEP);
    if (zmk_pm_suspend_devices() == 0) {
        // The scan, VBUS and pending power warning can change during suspend.
        // Leave key sense enabled only on this normal, healthy sleep path.
        unsigned int key = irq_lock();
        if (ready_to_sleep()) {
            NRF_POWER->GPREGRET2 = 0;
            sys_poweroff();
        }
        irq_unlock(key);
    }
    zmk_pm_resume_devices();
    set_state(previous);
}
