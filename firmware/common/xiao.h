#pragma once
// What the Seeed XIAO nRF52840 needs from its firmware when a coin cell feeds its 3V3 pin.
#include <stdbool.h>
#include <zephyr/kernel.h>
#include <hal/nrf_gpio.h>
#include <hal/nrf_power.h>

enum { FEED_PIN = 31, DIVIDER_PIN = 14 };
enum { FLASH_IO0 = 20, FLASH_SCK = 21, FLASH_WP = 22, FLASH_HOLD = 23, FLASH_CS = 25 };

static inline bool usb_power(void) {
    return (NRF_POWER->USBREGSTATUS & POWER_USBREGSTATUS_VBUSDETECT_Msk) != 0;
}

// P0.31 reaches the input of the module's regulator through 1 Mohm. On the cell it is held high, so the
// regulator stays enabled and does not switch on its output discharge, which would empty the cell.
// On USB the charger puts up to 4.2 V on that node: P0.14 low divides it and P0.31 only listens.
static inline void feed_regulator(bool usb) {
    if (usb) {
        nrf_gpio_pin_clear(DIVIDER_PIN);
        nrf_gpio_cfg_output(DIVIDER_PIN);
        nrf_gpio_cfg_default(FEED_PIN);
    } else {
        nrf_gpio_pin_set(FEED_PIN);
        nrf_gpio_cfg_output(FEED_PIN);
        nrf_gpio_cfg_default(DIVIDER_PIN);
    }
}

// Before switching off: the bootloader then starts this program at once at the next key. The one of the plain XIAO
// otherwise waits 0.5 s for a second press of the reset button. It clears the value, and so does the reset button
// itself, so two presses still open its USB drive.
static inline void skip_bootloader_wait(void) { NRF_POWER->GPREGRET = 0x6D; }

// The module's flash is not used. It powers up in standby: send Deep Power-Down (B9h) once per start.
// The pins stay driven, so its inputs do not float. P0.24 is its output.
static inline void sleep_flash(void) {
    const uint8_t high[] = {FLASH_CS, FLASH_WP, FLASH_HOLD}, low[] = {FLASH_SCK, FLASH_IO0};
    for (unsigned i = 0; i < sizeof(high); ++i) {
        nrf_gpio_pin_set(high[i]);
        nrf_gpio_cfg_output(high[i]);
    }
    for (unsigned i = 0; i < sizeof(low); ++i) {
        nrf_gpio_pin_clear(low[i]);
        nrf_gpio_cfg_output(low[i]);
    }
    k_busy_wait(100);
    nrf_gpio_pin_clear(FLASH_CS);
    for (uint8_t bit = 0x80; bit; bit >>= 1) {
        nrf_gpio_pin_write(FLASH_IO0, (0xB9 & bit) != 0);
        k_busy_wait(1);
        nrf_gpio_pin_set(FLASH_SCK);
        k_busy_wait(1);
        nrf_gpio_pin_clear(FLASH_SCK);
    }
    nrf_gpio_pin_set(FLASH_CS);
    nrf_gpio_pin_clear(FLASH_IO0);
}
