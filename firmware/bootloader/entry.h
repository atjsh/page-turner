#include "keys.h"
#include "nrf_gpio.h"
#include "nrf_delay.h"

static bool page_update(void) {
    nrf_gpio_cfg_input(LEFT_PIN, NRF_GPIO_PIN_PULLUP);
    nrf_delay_ms(15);
    bool left = !nrf_gpio_pin_read(LEFT_PIN);
    bool right = button_pressed(BUTTON_DFU);
    bool usb = (NRF_POWER->USBREGSTATUS & POWER_USBREGSTATUS_VBUSDETECT_Msk) != 0;
    enum startup action = gesture(NRF_POWER->RESETREAS == 0, usb, left, right);
    NRF_POWER->GPREGRET2 = 0xA0 | action;
    nrf_gpio_cfg_default(LEFT_PIN);
    return action == UPDATE;
}
