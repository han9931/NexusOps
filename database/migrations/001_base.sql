-- Stage 1 tables (devices base)
CREATE TABLE IF NOT EXISTS devices (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    host TEXT NOT NULL,
    device_type TEXT NOT NULL DEFAULT 'switch',
    vendor TEXT NOT NULL DEFAULT '',
    model TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'unknown',
    location TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Stage 2 tables

-- Interfaces
CREATE TABLE IF NOT EXISTS interfaces (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    if_type TEXT NOT NULL DEFAULT 'ethernet',
    mac_address TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'down',
    speed_mbps INTEGER NOT NULL DEFAULT 0,
    ip_address TEXT NOT NULL DEFAULT '',
    subnet_mask TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (device_id) REFERENCES devices(id)
);

-- Subnets
CREATE TABLE IF NOT EXISTS subnets (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    network TEXT NOT NULL,
    mask TEXT NOT NULL,
    gateway TEXT NOT NULL DEFAULT '',
    vlan_id INTEGER,
    site TEXT NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- IP Addresses
CREATE TABLE IF NOT EXISTS ip_addresses (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    subnet_id INTEGER NOT NULL,
    ip TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'available',
    mac_address TEXT NOT NULL DEFAULT '',
    hostname TEXT NOT NULL DEFAULT '',
    assigned_to TEXT NOT NULL DEFAULT '',
    description TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (subnet_id) REFERENCES subnets(id)
);

-- DHCP Pools
CREATE TABLE IF NOT EXISTS dhcp_pools (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    subnet_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    start_ip TEXT NOT NULL,
    end_ip TEXT NOT NULL,
    gateway TEXT NOT NULL DEFAULT '',
    dns_servers TEXT NOT NULL DEFAULT '',
    lease_time INTEGER NOT NULL DEFAULT 86400,
    enabled INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (subnet_id) REFERENCES subnets(id)
);

-- Topology Nodes
CREATE TABLE IF NOT EXISTS topology_nodes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id INTEGER,
    label TEXT NOT NULL,
    node_type TEXT NOT NULL DEFAULT 'device',
    x REAL NOT NULL DEFAULT 0,
    y REAL NOT NULL DEFAULT 0,
    properties TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Topology Edges
CREATE TABLE IF NOT EXISTS topology_edges (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_node_id INTEGER NOT NULL,
    target_node_id INTEGER NOT NULL,
    source_port TEXT NOT NULL DEFAULT '',
    target_port TEXT NOT NULL DEFAULT '',
    edge_type TEXT NOT NULL DEFAULT 'link',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (source_node_id) REFERENCES topology_nodes(id),
    FOREIGN KEY (target_node_id) REFERENCES topology_nodes(id)
);

-- Config Backups
CREATE TABLE IF NOT EXISTS config_backups (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id INTEGER NOT NULL,
    config_type TEXT NOT NULL DEFAULT 'running',
    content TEXT NOT NULL DEFAULT '',
    hash TEXT NOT NULL DEFAULT '',
    version INTEGER NOT NULL DEFAULT 1,
    backup_date TEXT NOT NULL DEFAULT (datetime('now')),
    status TEXT NOT NULL DEFAULT 'success',
    diff_from_prev TEXT,
    FOREIGN KEY (device_id) REFERENCES devices(id)
);

-- Alert Rules
CREATE TABLE IF NOT EXISTS alert_rules (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    metric_type TEXT NOT NULL,
    condition TEXT NOT NULL,
    severity TEXT NOT NULL DEFAULT 'warning',
    enabled INTEGER NOT NULL DEFAULT 1,
    cooldown_seconds INTEGER NOT NULL DEFAULT 300,
    notify_channels TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Alerts
CREATE TABLE IF NOT EXISTS alerts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    rule_id INTEGER,
    device_id INTEGER,
    severity TEXT NOT NULL DEFAULT 'warning',
    message TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'firing',
    triggered_at TEXT NOT NULL DEFAULT (datetime('now')),
    resolved_at TEXT,
    acknowledged_by TEXT,
    acknowledged_at TEXT
);

-- Syslog Entries
CREATE TABLE IF NOT EXISTS syslog_entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_ip TEXT NOT NULL DEFAULT '',
    facility TEXT NOT NULL DEFAULT 'local7',
    severity TEXT NOT NULL DEFAULT 'info',
    timestamp TEXT NOT NULL DEFAULT (datetime('now')),
    message TEXT NOT NULL DEFAULT '',
    parsed_data TEXT NOT NULL DEFAULT '{}'
);

-- Batch Tasks
CREATE TABLE IF NOT EXISTS batch_tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    task_type TEXT NOT NULL,
    target_devices TEXT NOT NULL DEFAULT '[]',
    params TEXT NOT NULL DEFAULT '{}',
    status TEXT NOT NULL DEFAULT 'pending',
    total INTEGER NOT NULL DEFAULT 0,
    completed INTEGER NOT NULL DEFAULT 0,
    failed INTEGER NOT NULL DEFAULT 0,
    result TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    started_at TEXT,
    completed_at TEXT
);

-- Resource Snapshots
CREATE TABLE IF NOT EXISTS resource_snapshots (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id INTEGER NOT NULL,
    cpu_percent REAL NOT NULL DEFAULT 0,
    memory_percent REAL NOT NULL DEFAULT 0,
    disk_percent REAL NOT NULL DEFAULT 0,
    uptime_seconds INTEGER NOT NULL DEFAULT 0,
    interfaces_data TEXT NOT NULL DEFAULT '[]',
    collected_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (device_id) REFERENCES devices(id)
);

-- Compliance Rules
CREATE TABLE IF NOT EXISTS compliance_rules (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    category TEXT NOT NULL DEFAULT 'general',
    rule_type TEXT NOT NULL DEFAULT 'config',
    config_path TEXT NOT NULL DEFAULT '',
    expected_value TEXT NOT NULL DEFAULT '',
    severity TEXT NOT NULL DEFAULT 'warning',
    enabled INTEGER NOT NULL DEFAULT 1,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Compliance Results
CREATE TABLE IF NOT EXISTS compliance_results (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    rule_id INTEGER NOT NULL,
    device_id INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    actual_value TEXT NOT NULL DEFAULT '',
    message TEXT NOT NULL DEFAULT '',
    checked_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY (rule_id) REFERENCES compliance_rules(id),
    FOREIGN KEY (device_id) REFERENCES devices(id)
);

-- Seed data for devices
INSERT OR IGNORE INTO devices (id, name, host, device_type, vendor, model, status, location) VALUES
(1, 'core-switch-01', '192.168.1.1', 'switch', 'Cisco', 'Catalyst 9300', 'online', 'DC-R01-C01'),
(2, 'core-switch-02', '192.168.1.2', 'switch', 'Cisco', 'Catalyst 9300', 'online', 'DC-R01-C02'),
(3, 'dist-switch-01', '192.168.2.1', 'switch', 'Huawei', 'S5735', 'online', 'DC-R02-C01'),
(4, 'dist-switch-02', '192.168.2.2', 'switch', 'Huawei', 'S5735', 'online', 'DC-R02-C02'),
(5, 'access-switch-01', '192.168.3.1', 'switch', 'Juniper', 'EX3400', 'online', 'DC-R03-C01'),
(6, 'access-switch-02', '192.168.3.2', 'switch', 'Cisco', 'Catalyst 2960X', 'warning', 'DC-R03-C02'),
(7, 'core-router-01', '192.168.10.1', 'router', 'Cisco', 'ISR 4451', 'online', 'DC-R01-C03'),
(8, 'core-router-02', '192.168.10.2', 'router', 'Huawei', 'AR6300', 'online', 'DC-R01-C04'),
(9, 'firewall-01', '192.168.100.1', 'firewall', 'PaloAlto', 'PA-5220', 'online', 'DC-R01-C05'),
(10, 'firewall-02', '192.168.100.2', 'firewall', 'Fortinet', 'FortiGate 600E', 'offline', 'DC-R01-C06');

-- Seed interfaces
INSERT OR IGNORE INTO interfaces (id, device_id, name, if_type, mac_address, status, speed_mbps) VALUES
(1, 1, 'GigabitEthernet1/0/1', 'ethernet', '00:1A:2B:3C:4D:01', 'up', 1000),
(2, 1, 'GigabitEthernet1/0/2', 'ethernet', '00:1A:2B:3C:4D:02', 'up', 1000),
(3, 1, 'GigabitEthernet1/0/3', 'ethernet', '00:1A:2B:3C:4D:03', 'down', 1000),
(4, 2, 'GigabitEthernet1/0/1', 'ethernet', '00:1A:2B:3C:4D:11', 'up', 1000),
(5, 2, 'GigabitEthernet1/0/2', 'ethernet', '00:1A:2B:3C:4D:12', 'up', 1000),
(6, 3, 'GigabitEthernet0/0/1', 'ethernet', '00:1A:2B:3C:4D:21', 'up', 1000),
(7, 3, 'GigabitEthernet0/0/2', 'ethernet', '00:1A:2B:3C:4D:22', 'up', 1000);

-- Seed subnets
INSERT OR IGNORE INTO subnets (id, name, network, mask, gateway, vlan_id, site) VALUES
(1, 'Management VLAN', '192.168.1.0', '255.255.255.0', '192.168.1.254', 1, 'DC-R01'),
(2, 'Server VLAN', '10.0.1.0', '255.255.255.0', '10.0.1.1', 100, 'DC-R01'),
(3, 'User VLAN', '10.0.2.0', '255.255.255.0', '10.0.2.1', 200, 'DC-R02');

-- Seed IP addresses
INSERT OR IGNORE INTO ip_addresses (id, subnet_id, ip, status, hostname, assigned_to) VALUES
(1, 1, '192.168.1.1', 'assigned', 'core-switch-01', 'Core Switch 01'),
(2, 1, '192.168.1.2', 'assigned', 'core-switch-02', 'Core Switch 02'),
(3, 1, '192.168.1.10', 'available', '', ''),
(4, 1, '192.168.1.11', 'reserved', '', 'Future Use'),
(5, 2, '10.0.1.10', 'assigned', 'web-server-01', 'Web Server'),
(6, 2, '10.0.1.11', 'assigned', 'db-server-01', 'Database Server');

-- Seed topology nodes
INSERT OR IGNORE INTO topology_nodes (id, device_id, label, node_type, x, y) VALUES
(1, 1, 'Core SW-01', 'device', 300, 100),
(2, 2, 'Core SW-02', 'device', 300, 300),
(3, 3, 'Dist SW-01', 'device', 500, 100),
(4, 4, 'Dist SW-02', 'device', 500, 300),
(5, 5, 'Access SW-01', 'device', 700, 100),
(6, 6, 'Access SW-02', 'device', 700, 300);

-- Seed topology edges
INSERT OR IGNORE INTO topology_edges (id, source_node_id, target_node_id, source_port, target_port) VALUES
(1, 1, 3, 'Gi1/0/1', 'Gi0/0/1'),
(2, 2, 4, 'Gi1/0/1', 'Gi0/0/1'),
(3, 3, 5, 'Gi0/0/2', 'Gi1/0/1'),
(4, 4, 6, 'Gi0/0/2', 'Gi1/0/1'),
(5, 1, 2, 'Gi1/0/10', 'Gi1/0/10');

-- Seed alert rules
INSERT OR IGNORE INTO alert_rules (id, name, metric_type, condition, severity, enabled, cooldown_seconds) VALUES
(1, 'High CPU Usage', 'cpu_usage', 'value > 90', 'critical', 1, 300),
(2, 'High Memory Usage', 'memory_usage', 'value > 85', 'critical', 300),
(3, 'Interface Down', 'interface_status', 'value == 0', 'critical', 120),
(4, 'Device Offline', 'device_status', 'value == "offline"', 'critical', 60),
(5, 'Disk Space Low', 'disk_usage', 'value > 90', 'warning', 600);

-- Seed compliance rules
INSERT OR IGNORE INTO compliance_rules (id, name, description, category, rule_type, config_path, expected_value, severity) VALUES
(1, 'SSH Version 2', 'SSH must be version 2', 'security', 'config_check', 'ssh.version', '2', 'critical'),
(2, 'Telnet Disabled', 'Telnet service must be disabled', 'security', 'config_check', 'telnet.enabled', 'false', 'critical'),
(3, 'SNMPv3 Required', 'SNMP must use version 3', 'security', 'config_check', 'snmp.version', '3', 'high'),
(4, 'Password Policy', 'Minimum password length 12', 'security', 'config_check', 'password.min_length', '12', 'warning'),
(5, 'NTP Configured', 'NTP server must be configured', 'best_practice', 'config_check', 'ntp.configured', 'true', 'warning'),
(6, 'Logging Enabled', 'Logging must be enabled', 'best_practice', 'config_check', 'logging.enabled', 'true', 'info');
