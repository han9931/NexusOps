CREATE TABLE IF NOT EXISTS devices (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    name        TEXT NOT NULL,
    ip_address  TEXT NOT NULL,
    vendor      TEXT NOT NULL,
    model       TEXT NOT NULL,
    status      TEXT NOT NULL DEFAULT 'unknown',
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_devices_status ON devices(status);
CREATE INDEX IF NOT EXISTS idx_devices_vendor ON devices(vendor);
CREATE INDEX IF NOT EXISTS idx_devices_name  ON devices(name);

INSERT OR IGNORE INTO devices (id, name, ip_address, vendor, model, status) VALUES
    (1, 'Core-SW-01',   '10.0.1.1',   'Cisco',   'Catalyst 9300',  'online'),
    (2, 'Edge-RT-01',   '10.0.0.1',   'Juniper', 'MX204',          'online'),
    (3, 'Dist-SW-02',   '10.0.2.1',   'Huawei',  'S5732-H48UM2CC', 'offline'),
    (4, 'Agg-SW-01',    '10.0.3.1',   'Cisco',   'Nexus 93180YC',  'online'),
    (5, 'FW-Cluster-01','10.0.0.254', 'Fortinet','FortiGate 600E',  'warning');
