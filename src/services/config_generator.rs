use crate::database::Database;
use crate::models::{ConfigGenRequest, ConfigGenResult, ConfigTemplate, TemplateParameter};
use uuid::Uuid;
use std::time::Instant;
use rand::Rng;

#[derive(Clone)]
pub struct ConfigGenerator {
    db: Database,
}

impl ConfigGenerator {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn generate(&self, req: ConfigGenRequest) -> ConfigGenResult {
        let config_id = Uuid::new_v4().to_string();
        let start = Instant::now();

        let mut validation_errors: Vec<String> = Vec::new();
        let mut warnings: Vec<String> = Vec::new();

        // Validate parameters
        if let Some(hostname) = req.parameters.get("hostname").and_then(|v| v.as_str()) {
            if hostname.is_empty() {
                validation_errors.push("hostname cannot be empty".into());
            }
        }

        if req.parameters.get("mgmt_ip").is_none() {
            warnings.push("No management IP specified; using placeholder".into());
        }

        let config = self.build_config(&req.device_type, &req.vendor, &req.parameters);

        ConfigGenResult {
            config_id,
            device_type: req.device_type,
            vendor: req.vendor,
            generated_config: config,
            validation_errors,
            warnings,
        }
    }

    pub async fn get_templates(&self) -> Vec<ConfigTemplate> {
        let conn = self.db.lock();
        let mut stmt = conn
            .prepare("SELECT name, vendor, device_type, description, parameters FROM config_templates ORDER BY vendor, name")
            .unwrap();
        let templates: Vec<ConfigTemplate> = stmt
            .query_map([], |row| {
                let params_str: String = row.get(4)?;
                let parameters: Vec<TemplateParameter> = serde_json::from_str(&params_str).unwrap_or_default();
                Ok(ConfigTemplate {
                    name: row.get(0)?,
                    vendor: row.get(1)?,
                    device_type: row.get(2)?,
                    description: row.get(3)?,
                    parameters,
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();
        templates
    }

    pub async fn store_template(&self, template: &ConfigTemplate) -> Result<(), String> {
        let conn = self.db.lock();
        let params_json = serde_json::to_string(&template.parameters).unwrap_or_default();
        conn.execute(
            "INSERT OR REPLACE INTO config_templates (name, vendor, device_type, description, parameters) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![template.name, template.vendor, template.device_type, template.description, params_json],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    fn build_config(&self, device_type: &str, vendor: &str, params: &serde_json::Value) -> String {
        let hostname = params
            .get("hostname")
            .and_then(|v| v.as_str())
            .unwrap_or("nexus-device");
        let mgmt_ip = params
            .get("mgmt_ip")
            .and_then(|v| v.as_str())
            .unwrap_or("192.168.1.100");
        let domain = params
            .get("domain")
            .and_then(|v| v.as_str())
            .unwrap_or("nexusops.local");
        let snmp_community = params
            .get("snmp_community")
            .and_then(|v| v.as_str())
            .unwrap_or("public");

        let mut rng = rand::thread_rng();
        let as_number: u32 = rng.gen_range(65000..65535);
        let vlan_id: u32 = rng.gen_range(10..200);
        let bgp_priority: u32 = rng.gen_range(100..200);

        match vendor.to_lowercase().as_str() {
            "cisco" => self.build_cisco_config(hostname, mgmt_ip, domain, snmp_community, vlan_id, as_number, bgp_priority, device_type),
            "juniper" => self.build_juniper_config(hostname, mgmt_ip, domain, snmp_community, vlan_id, as_number, bgp_priority, device_type),
            _ => self.build_generic_config(hostname, mgmt_ip, domain, snmp_community, vlan_id, device_type),
        }
    }

    fn build_cisco_config(&self, host: &str, ip: &str, domain: &str, snmp: &str, vlan: u32, asn: u32, prio: u32, dtype: &str) -> String {
        format!(
            "! NexusOps Generated Configuration\n\
             ! Device: {} | Vendor: Cisco | Type: {}\n\
             ! Generated: {}\n\n\
             version 17.3\n\
             hostname {}\n\
             ip domain-name {}\n\n\
             ! -- Management Interface --\n\
             interface GigabitEthernet0/0\n\
              description Management Interface\n\
              ip address {} 255.255.255.0\n\
              no shutdown\n\n\
             ! -- VLAN Configuration --\n\
             vlan {}\n\
              name NEXUSOPS_DATA\n\n\
             ! -- SNMP Configuration --\n\
             snmp-server community {} RO\n\
             snmp-server location NexusOps DC\n\
             snmp-server contact noc@nexusops.local\n\n\
             ! -- Routing Configuration --\n\
             router bgp {}\n\
              bgp router-id {}\n\
              neighbor 10.0.0.1 remote-as {}\n\
              neighbor 10.0.0.1 priority {}\n\n\
             ! -- Security --\n\
             aaa new-model\n\
             aaa authentication login default local\n\
             line vty 0 4\n\
              login authentication default\n\
              transport input ssh\n\n\
             ! -- Monitoring --\n\
             logging host 192.168.1.200\n\
             logging trap informational\n\
             ntp server 192.168.1.1\n\n\
             end",
            host, dtype,
            chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"),
            host, domain, ip, vlan, snmp, asn, ip, asn, prio
        )
    }

    fn build_juniper_config(&self, host: &str, ip: &str, domain: &str, snmp: &str, vlan: u32, asn: u32, prio: u32, dtype: &str) -> String {
        format!(
            "## NexusOps Generated Configuration\n\
             ## Device: {} | Vendor: Juniper | Type: {}\n\
             ## Generated: {}\n\n\
             system {{\n\
                 host-name {};\n\
                 domain-name {};\n\
                 time-zone UTC;\n\
                 ntp {{\n\
                     server 192.168.1.1;\n\
                 }}\n\
                 syslog {{\n\
                     host 192.168.1.200 {{\n\
                         any info;\n\
                     }}\n\
                 }}\n\
             }}\n\n\
             interfaces {{\n\
                 ge-0/0/0 {{\n\
                     description \"Management Interface\";\n\
                     unit 0 {{\n\
                         family inet {{\n\
                             address {}/24;\n\
                         }}\n\
                     }}\n\
                 }}\n\
             }}\n\n\
             vlans {{\n\
                 NEXUSOPS_DATA {{\n\
                     vlan-id {};\n\
                 }}\n\
             }}\n\n\
             snmp {{\n\
                 community {} {{\n\
                     authorization read-only;\n\
                 }}\n\
             }}\n\n\
             routing-options {{\n\
                 router-id {};\n\
                 autonomous-system {};\n\
             }}\n\n\
             protocols {{\n\
                 bgp {{\n\
                     group EXTERNAL {{\n\
                         peer-as {};\n\
                         local-preference {};\n\
                         neighbor 10.0.0.1;\n\
                     }}\n\
                 }}\n\
             }}",
            host, dtype,
            chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"),
            host, domain, ip, vlan, snmp, ip, asn, asn, prio
        )
    }

    fn build_generic_config(&self, host: &str, ip: &str, domain: &str, snmp: &str, vlan: u32, dtype: &str) -> String {
        format!(
            "# NexusOps Generated Configuration\n\
             # Device: {} | Type: {}\n\
             # Generated: {}\n\n\
             system {{\n\
                 hostname: {}\n\
                 domain: {}\n\
                 mgmt_interface: eth0\n\
                 mgmt_address: {}/24\n\
             }}\n\n\
             network {{\n\
                 vlan {} {{\n\
                     name: NEXUSOPS_DATA\n\
                 }}\n\
             }}\n\n\
             monitoring {{\n\
                 snmp {{\n\
                     community: {} (read-only)\n\
                 }}\n\
                 syslog {{\n\
                     server: 192.168.1.200\n\
                     level: informational\n\
                 }}\n\
             }}\n",
            host, dtype,
            chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"),
            host, domain, ip, vlan, snmp
        )
    }
}
