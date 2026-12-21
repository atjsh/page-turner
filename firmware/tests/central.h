// Included only in the upstream BabbleSim central.
static struct bt_gatt_discover_params bas_discovery;
static struct bt_gatt_read_params bas_read;
static struct bt_gatt_subscribe_params bas_sub;

static uint8_t on_read(struct bt_conn *conn, uint8_t err, struct bt_gatt_read_params *params,
                       const void *data, uint16_t length) {
    if (data && !err && length == 1) LOG_DBG("PAGE_TEST read %u", *(const uint8_t *)data);
    return BT_GATT_ITER_STOP;
}

static uint8_t on_level(struct bt_conn *conn, struct bt_gatt_subscribe_params *params,
                        const void *data, uint16_t length) {
    if (data && length == 1) LOG_DBG("PAGE_TEST notify %u", *(const uint8_t *)data);
    return BT_GATT_ITER_CONTINUE;
}

static uint8_t on_discovery(struct bt_conn *conn, const struct bt_gatt_attr *attr,
                            struct bt_gatt_discover_params *params) {
    if (!attr) return BT_GATT_ITER_STOP;
    uint16_t handle = bt_gatt_attr_value_handle(attr);
    bas_read.func = on_read;
    bas_read.handle_count = 1;
    bas_read.single.handle = handle;
    bas_sub.notify = on_level;
    bas_sub.value = BT_GATT_CCC_NOTIFY;
    bas_sub.value_handle = handle;
    bas_sub.ccc_handle = handle + 1; // Zephyr 4.1 BAS, no BLS extensions
    if (bt_gatt_read(conn, &bas_read) || bt_gatt_subscribe(conn, &bas_sub))
        LOG_DBG("PAGE_TEST GATT error");
    return BT_GATT_ITER_STOP;
}

static void check_battery(struct bt_conn *conn) {
    static const struct bt_uuid_16 level = BT_UUID_INIT_16(BT_UUID_BAS_BATTERY_LEVEL_VAL);
    bas_discovery = (struct bt_gatt_discover_params){
        .uuid = &level.uuid, .func = on_discovery, .start_handle = BT_ATT_FIRST_ATTRIBUTE_HANDLE,
        .end_handle = BT_ATT_LAST_ATTRIBUTE_HANDLE, .type = BT_GATT_DISCOVER_CHARACTERISTIC,
    };
    if (bt_gatt_discover(conn, &bas_discovery)) LOG_DBG("PAGE_TEST discovery error");
}
