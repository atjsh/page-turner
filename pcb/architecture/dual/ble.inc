extern bool page_radio_ok(void);
extern void page_purge_reports(void);
static atomic_t profiles_ready;

static void release_peer(struct bt_conn *conn, void *unused) {
    if (!page_radio_ok()) bt_conn_disconnect(conn, BT_HCI_ERR_REMOTE_USER_TERM_CONN);
}

static void pair_changed(struct k_work *work) {
    if (!page_radio_ok()) {
        page_purge_reports();
        bt_conn_foreach(BT_CONN_TYPE_LE, release_peer, NULL);
    }
    update_advertising();
}
K_WORK_DEFINE(pair_work, pair_changed);

void page_radio_changed(void) {
    if (atomic_get(&profiles_ready)) k_work_submit(&pair_work);
}
