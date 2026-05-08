use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Semaphore;

/// SSH connection pool that limits concurrent connections.
/// Executes commands using system `sshpass` (must be installed).
#[derive(Clone)]
pub struct SshPool {
    semaphore: Arc<Semaphore>,
    max_connections: usize,
    /// Store known credentials: host -> (username, password)
    credentials: HashMap<String, (String, String)>,
}

impl SshPool {
    pub fn new(max_connections: usize) -> Self {
        Self {
            semaphore: Arc::new(Semaphore::new(max_connections)),
            max_connections,
            credentials: HashMap::new(),
        }
    }

    /// Register credentials for a host
    pub fn set_credentials(&mut self, host: &str, username: &str, password: &str) {
        self.credentials
            .insert(host.to_string(), (username.to_string(), password.to_string()));
    }

    /// Execute a command on a remote host via sshpass + ssh.
    /// Acquires a permit from the semaphore to limit concurrency.
    /// Returns (stdout, stderr).
    pub async fn execute(
        &self,
        host: &str,
        username: &str,
        password: &str,
        command: &str,
    ) -> Result<(String, String), String> {
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|e| format!("Semaphore error: {}", e))?;

        let output = tokio::process::Command::new("sshpass")
            .arg("-p")
            .arg(password)
            .arg("ssh")
            .arg("-o")
            .arg("StrictHostKeyChecking=no")
            .arg("-o")
            .arg("ConnectTimeout=10")
            .arg(format!("{}@{}", username, host))
            .arg(command)
            .output()
            .await
            .map_err(|e| format!("SSH execution error: {}", e))?;

        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();

        if !output.status.success() {
            return Err(format!(
                "SSH command failed (exit {}): {}",
                output.status.code().unwrap_or(-1),
                stderr
            ));
        }

        Ok((stdout, stderr))
    }

    /// Simulated execute for demo/testing when sshpass is not available.
    /// Returns simulated output based on vendor and command.
    pub async fn execute_simulated(
        &self,
        host: &str,
        _username: &str,
        _password: &str,
        command: &str,
        vendor: &str,
    ) -> Result<(String, String), String> {
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|e| format!("Semaphore error: {}", e))?;

        // Simulate network latency
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;

        let output = match vendor.to_lowercase().as_str() {
            "cisco" => simulate_cisco_output(command),
            "huawei" => simulate_huawei_output(command),
            "juniper" => simulate_juniper_output(command),
            "paloalto" => simulate_paloalto_output(host, command),
            "fortinet" => simulate_fortinet_output(host, command),
            _ => simulate_generic_output(host, command),
        };

        Ok((output, String::new()))
    }

    pub fn max_connections(&self) -> usize {
        self.max_connections
    }
}

fn simulate_cisco_output(command: &str) -> String {
    if command.contains("show run") || command.contains("show running-config") {
        r#"! Cisco IOS Running Configuration
!
version 17.3
hostname cisco-switch
!
enable secret 5 $1$mERr$hx5rVt7rPNoS4wqbXKX7m0
!
username admin privilege 15 secret 5 $1$f2Dg$L3kf9S7x1Wj2Mk8Pq4Rt6V
!
ip ssh version 2
no telnet
!
snmp-server community public RO
snmp-server location DataCenter
!
interface GigabitEthernet1/0/1
 switchport mode trunk
 switchport trunk allowed vlan 1,100,200
!
interface GigabitEthernet1/0/2
 switchport mode access
 switchport access vlan 100
 spanning-tree portfast
!
interface Vlan1
 ip address 192.168.1.1 255.255.255.0
!
line vty 0 4
 login local
 transport input ssh
!
ntp server 192.168.1.100
!
logging host 192.168.1.50
logging trap informational
!
end"#
            .to_string()
    } else if command.contains("show version") {
        "Cisco IOS Software, Version 17.3.4, RELEASE SOFTWARE\nSystem uptime is 45 days, 12 hours, 33 minutes".to_string()
    } else {
        format!("(simulated cisco output for: {})", command)
    }
}

fn simulate_huawei_output(command: &str) -> String {
    if command.contains("display current-configuration") || command.contains("show run") {
        r#"# Huawei VRP Configuration
#
 sysname huawei-switch
#
 aaa
  local-user admin password irreversible-cipher $1a$W9mK2x$Pq4Rt6V
  local-user admin privilege level 15
  local-user admin service-type ssh
#
 stelnet server enable
 undo telnet server enable
#
 ssh user admin authentication-type password
 ssh user admin service-type stelnet
#
 snmp-agent community read cipher public
 snmp-agent sys-info location DataCenter
#
 interface GigabitEthernet0/0/1
  port link-type trunk
  port trunk allow-pass vlan 1 100 200
#
 interface GigabitEthernet0/0/2
  port link-type access
  port default vlan 100
  stp edged-port enable
#
 interface Vlanif1
  ip address 192.168.2.1 255.255.255.0
#
 user-interface vty 0 4
  authentication-mode aaa
  protocol inbound ssh
#
 ntp-service unicast-server 192.168.1.100
#
 info-center loghost 192.168.1.50
#
return"#
            .to_string()
    } else {
        format!("(simulated huawei output for: {})", command)
    }
}

fn simulate_juniper_output(command: &str) -> String {
    if command.contains("show configuration") || command.contains("show run") {
        r#"## Juniper JunOS Configuration
##
system {
    host-name juniper-switch;
    root-authentication {
        encrypted-password "$1$ABC123$...";
    }
    login {
        user admin {
            uid 2000;
            class super-user;
            authentication {
                encrypted-password "$1$XYZ789$...";
            }
        }
    }
    services {
        ssh {
            protocol-version v2;
        }
        netconf {
            ssh;
        }
    }
    ntp {
        server 192.168.1.100;
    }
    syslog {
        host 192.168.1.50 {
            any info;
        }
    }
}
interfaces {
    ge-0/0/1 {
        unit 0 {
            family ethernet-switching {
                port-mode trunk;
                vlan {
                    members [ 1 100 200 ];
                }
            }
        }
    }
    ge-0/0/2 {
        unit 0 {
            family ethernet-switching {
                port-mode access;
                vlan {
                    members 100;
                }
            }
        }
    }
    vlan {
        unit 1 {
            family inet {
                address 192.168.3.1/24;
            }
        }
    }
}"#
            .to_string()
    } else {
        format!("(simulated juniper output for: {})", command)
    }
}

fn simulate_paloalto_output(host: &str, command: &str) -> String {
    if command.contains("show running") || command.contains("show config") {
        format!(
            r#"# Palo Alto Networks PAN-OS Configuration
#
hostname {}
#
mgmt-config {{
  users {{
    admin {{
      phash *;
      permissions role-based superuser yes;
    }}
  }}
}}
#
deviceconfig {{
  system {{
    type static;
    ip-address {};
    netmask 255.255.255.0;
    default-gateway 192.168.100.254;
    dns-setting servers primary 8.8.8.8;
    ntp-servers primary-ntp-server ntp1 192.168.1.100;
    update-schedule threats recurring every-30-min action download-and-install;
  }}
  setting {{
    management {{
      enable-ssh yes;
      ssh-version v2;
    }}
  }}
}}
#
# (simulated)"#,
            host, host
        )
    } else {
        format!("(simulated paloalto output for: {})", command)
    }
}

fn simulate_fortinet_output(host: &str, command: &str) -> String {
    if command.contains("show full-configuration") || command.contains("show config") {
        format!(
            r#"# Fortinet FortiOS Configuration
#
config system global
    set hostname "{}"
    set timezone 04
end
config system admin
    edit "admin"
        set accprofile "super_admin"
        set password ENC ABC123...
    next
end
config system interface
    edit "port1"
        set ip {} 255.255.255.0
        set allowaccess ping https ssh
    next
end
config system ntp
    set type custom
    config ntpserver
        edit 1
            set server "192.168.1.100"
        next
    end
end
#
# (simulated)"#,
            host, host
        )
    } else {
        format!("(simulated fortinet output for: {})", command)
    }
}

fn simulate_generic_output(host: &str, command: &str) -> String {
    format!(
        "# Generic device configuration for {}\n# Command: {}\n# (simulated output)\n",
        host, command
    )
}
