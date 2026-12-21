#include "keys.h"
#include "nrf_gpio.h"
#include "nrf_delay.h"

static bool page_usb(void) {
    return (NRF_POWER->USBREGSTATUS & POWER_USBREGSTATUS_VBUSDETECT_Msk) != 0;
}

static bool page_update(void) {
    nrf_gpio_cfg_input(LEFT_PIN, NRF_GPIO_PIN_PULLUP);
    nrf_delay_ms(15);
    bool usb = page_usb();
    enum startup action = gesture(NRF_POWER->RESETREAS == 0, usb, !nrf_gpio_pin_read(LEFT_PIN),
                                  button_pressed(BUTTON_DFU));
    struct confirmation c = {0};
    NRF_POWER->GPREGRET2 = 0xA0 | NORMAL;
    for (int i = 0; action != NORMAL && i < 300; ++i) {
        nrf_delay_ms(10);
        if (page_usb() != usb) break;
        if (!confirm(&c, action, usb, !nrf_gpio_pin_read(LEFT_PIN), button_pressed(BUTTON_DFU)))
            continue;
        NRF_POWER->GPREGRET2 = 0xA0 | action;
        break;
    }
    nrf_gpio_cfg_default(LEFT_PIN);
    return NRF_POWER->GPREGRET2 == (0xA0 | UPDATE);
}
