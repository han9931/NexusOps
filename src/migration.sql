-- Config Templates
CREATE TABLE IF NOT EXISTS config_templates (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    template_content TEXT NOT NULL,
    variables TEXT NOT NULL DEFAULT '{}',
    category TEXT NOT NULL DEFAULT 'general',
    version TEXT NOT NULL DEFAULT '1.0.0',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Scheduled Tasks
CREATE TABLE IF NOT EXISTS scheduled_tasks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    cron_expr TEXT NOT NULL,
    task_type TEXT NOT NULL,
    task_config TEXT NOT NULL DEFAULT '{}',
    enabled INTEGER NOT NULL DEFAULT 1,
    last_run TEXT,
    next_run TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- BGP Peers
CREATE TABLE IF NOT EXISTS bgp_peers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id INTEGER,
    local_as INTEGER NOT NULL,
    remote_as INTEGER NOT NULL,
    peer_ip TEXT NOT NULL,
    state TEXT NOT NULL DEFAULT 'idle',
    uptime TEXT,
    prefixes_received INTEGER NOT NULL DEFAULT 0,
    last_update TEXT,
    vendor TEXT NOT NULL DEFAULT 'cisco',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- BGP Routes
CREATE TABLE IF NOT EXISTS bgp_routes (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    peer_id INTEGER NOT NULL,
    prefix TEXT NOT NULL,
    next_hop TEXT NOT NULL,
    as_path TEXT NOT NULL DEFAULT '',
    local_pref INTEGER NOT NULL DEFAULT 100,
    med INTEGER NOT NULL DEFAULT 0,
    community TEXT NOT NULL DEFAULT '',
    origin TEXT NOT NULL DEFAULT 'i',
    timestamp TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Wireless APs
CREATE TABLE IF NOT EXISTS wireless_aps (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    model TEXT NOT NULL DEFAULT '',
    ip_address TEXT NOT NULL,
    location TEXT NOT NULL DEFAULT '',
    status TEXT NOT NULL DEFAULT 'offline',
    client_count INTEGER NOT NULL DEFAULT 0,
    channel TEXT NOT NULL DEFAULT 'auto',
    tx_power INTEGER NOT NULL DEFAULT 20,
    uptime TEXT,
    last_seen TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Wireless Clients
CREATE TABLE IF NOT EXISTS wireless_clients (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    ap_id INTEGER NOT NULL,
    mac_address TEXT NOT NULL,
    ip_address TEXT NOT NULL,
    ssid TEXT NOT NULL,
    signal_strength INTEGER NOT NULL DEFAULT -50,
    connected_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Workflow Definitions
CREATE TABLE IF NOT EXISTS workflow_definitions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    nodes TEXT NOT NULL DEFAULT '[]',
    version TEXT NOT NULL DEFAULT '1.0.0',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Workflow Runs
CREATE TABLE IF NOT EXISTS workflow_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    definition_id INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    started_at TEXT,
    completed_at TEXT,
    triggered_by TEXT NOT NULL DEFAULT 'system',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Workflow Node Runs
CREATE TABLE IF NOT EXISTS workflow_node_runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    run_id INTEGER NOT NULL,
    node_id TEXT NOT NULL,
    node_name TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    started_at TEXT,
    completed_at TEXT,
    output TEXT,
    error_message TEXT,
    retry_count INTEGER NOT NULL DEFAULT 0
);

-- Report Templates
CREATE TABLE IF NOT EXISTS report_templates (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    template_html TEXT NOT NULL DEFAULT '',
    data_sources TEXT NOT NULL DEFAULT '[]',
    schedule_cron TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Diag Tools Log
CREATE TABLE IF NOT EXISTS diag_tools_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    tool_type TEXT NOT NULL,
    target TEXT NOT NULL,
    result TEXT NOT NULL DEFAULT '{}',
    executed_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Datacenter Rooms
CREATE TABLE IF NOT EXISTS datacenter_rooms (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    width REAL NOT NULL DEFAULT 10.0,
    depth REAL NOT NULL DEFAULT 10.0,
    height REAL NOT NULL DEFAULT 3.0,
    description TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Datacenter Racks
CREATE TABLE IF NOT EXISTS datacenter_racks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    room_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    position_x REAL NOT NULL DEFAULT 0.0,
    position_y REAL NOT NULL DEFAULT 0.0,
    position_z REAL NOT NULL DEFAULT 0.0,
    height REAL NOT NULL DEFAULT 2.0,
    device_count INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

-- Seed data
INSERT OR IGNORE INTO config_templates (id, name, description, template_content, variables, category, version)
VALUES (1, 'Cisco Router Base', 'Base configuration for Cisco routers',
'hostname {{ hostname }}
{% if domain_name %}ip domain-name {{ domain_name }}{% endif %}
{% for intf in interfaces %}
interface {{ intf.name }}
 ip address {{ intf.ip }} {{ intf.mask }}
 no shutdown
{% endfor %}',
'{"hostname": "string", "domain_name": "string", "interfaces": "array"}',
'network', '1.0.0');

INSERT OR IGNORE INTO config_templates (id, name, description, template_content, variables, category, version)
VALUES (2, 'Huawei Switch ACL', 'ACL configuration for Huawei switches',
'#
acl number {{ acl_number }}
{% for rule in rules %}
 rule {{ rule.id }} {{ rule.action }} source {{ rule.source }} {{ rule.wildcard }}
{% endfor %}
#',
'{"acl_number": "number", "rules": "array"}',
'security', '1.0.0');

INSERT OR IGNORE INTO scheduled_tasks (id, name, description, cron_expr, task_type, task_config, enabled)
VALUES (1, 'Daily Config Backup', 'Backup device configurations daily at 2 AM', '0 2 * * *', 'backup',
'{"target": "all", "protocol": "scp"}', 1);

INSERT OR IGNORE INTO scheduled_tasks (id, name, description, cron_expr, task_type, task_config, enabled)
VALUES (2, 'BGP Peer Health Check', 'Check BGP peer status every 5 minutes', '*/5 * * * *', 'bgp_check',
'{"alert_threshold": 3}', 1);

INSERT OR IGNORE INTO bgp_peers (id, device_id, local_as, remote_as, peer_ip, state, uptime, prefixes_received, vendor)
VALUES (1, 1, 65001, 65002, '10.0.0.1', 'established', '15d 3h 22m', 1542, 'cisco');

INSERT OR IGNORE INTO bgp_peers (id, device_id, local_as, remote_as, peer_ip, state, uptime, prefixes_received, vendor)
VALUES (2, 2, 65001, 65003, '10.0.1.1', 'established', '30d 12h 5m', 2031, 'huawei');

INSERT OR IGNORE INTO bgp_routes (id, peer_id, prefix, next_hop, as_path, local_pref, med, origin)
VALUES (1, 1, '10.10.0.0/16', '10.0.0.1', '65002 65010', 100, 0, 'i');

INSERT OR IGNORE INTO bgp_routes (id, peer_id, prefix, next_hop, as_path, local_pref, med, origin)
VALUES (2, 1, '10.20.0.0/16', '10.0.0.1', '65002 65011', 100, 0, 'i');

INSERT OR IGNORE INTO bgp_routes (id, peer_id, prefix, next_hop, as_path, local_pref, med, origin)
VALUES (3, 2, '192.168.0.0/24', '10.0.1.1', '65003', 100, 0, 'i');

INSERT OR IGNORE INTO wireless_aps (id, name, model, ip_address, location, status, client_count, channel, tx_power, uptime)
VALUES (1, 'AP-Office-01', 'AP-Model-X1', '192.168.100.10', 'Office Floor 1', 'online', 23, '6', 20, '45d 2h 10m');

INSERT OR IGNORE INTO wireless_aps (id, name, model, ip_address, location, status, client_count, channel, tx_power, uptime)
VALUES (2, 'AP-Lobby-01', 'AP-Model-X1', '192.168.100.11', 'Main Lobby', 'online', 8, '11', 18, '60d 1h 5m');

INSERT OR IGNORE INTO wireless_clients (id, ap_id, mac_address, ip_address, ssid, signal_strength)
VALUES (1, 1, 'aa:bb:cc:dd:ee:01', '192.168.100.101', 'Corp-WiFi', -45);

INSERT OR IGNORE INTO wireless_clients (id, ap_id, mac_address, ip_address, ssid, signal_strength)
VALUES (2, 1, 'aa:bb:cc:dd:ee:02', '192.168.100.102', 'Corp-WiFi', -55);

INSERT OR IGNORE INTO workflow_definitions (id, name, description, nodes, version)
VALUES (1, 'Device Onboarding', 'Automated device onboarding workflow',
'[{"id":"n1","name":"Validate Device","node_type":"script","config":{"script":"validate_device"},"depends_on":[]},{"id":"n2","name":"Generate Config","node_type":"script","config":{"script":"gen_config"},"depends_on":["n1"]},{"id":"n3","name":"Push Config","node_type":"http_request","config":{"url":"/api/config/push"},"depends_on":["n2"]},{"id":"n4","name":"Verify Connectivity","node_type":"script","config":{"script":"verify_ping"},"depends_on":["n3"]},{"id":"n5","name":"Notify Team","node_type":"notification","config":{"channel":"slack"},"depends_on":["n4"]}]',
'1.0.0');

INSERT OR IGNORE INTO report_templates (id, name, description, template_html, data_sources)
VALUES (1, 'Weekly Network Health', 'Weekly network health summary report',
'<h1>Weekly Network Health Report</h1><div>{{content}}</div>',
'[{"type":"sql","query":"SELECT * FROM bgp_peers"}]');

INSERT OR IGNORE INTO datacenter_rooms (id, name, width, depth, height, description)
VALUES (1, 'DC-Room-A', 20.0, 15.0, 3.5, 'Primary datacenter room');

INSERT OR IGNORE INTO datacenter_rooms (id, name, width, depth, height, description)
VALUES (2, 'DC-Room-B', 12.0, 10.0, 3.0, 'Secondary datacenter room');

INSERT OR IGNORE INTO datacenter_racks (id, room_id, name, position_x, position_y, position_z, height, device_count)
VALUES (1, 1, 'Rack-A1', 0.0, 0.0, 0.0, 2.0, 12);

INSERT OR IGNORE INTO datacenter_racks (id, room_id, name, position_x, position_y, position_z, height, device_count)
VALUES (2, 1, 'Rack-A2', 0.6, 0.0, 0.0, 2.0, 8);

INSERT OR IGNORE INTO datacenter_racks (id, room_id, name, position_x, position_y, position_z, height, device_count)
VALUES (3, 1, 'Rack-A3', 1.2, 0.0, 0.0, 2.0, 15);
