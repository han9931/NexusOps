use crate::database::Database;
use crate::models::user::*;
use sha2::{Sha256, Digest};
use uuid::Uuid;

#[derive(Clone)]
pub struct AuthEngine {
    db: Database,
}

impl AuthEngine {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    pub async fn login(&self, req: LoginRequest) -> Result<LoginResponse, String> {
        let conn = self.db.lock();
        let password_hash = Self::hash_password(&req.password);

        let user_result = conn.query_row(
            "SELECT id, username, email, display_name, role, enabled, created_at, last_login, password_hash FROM users WHERE username = ?1",
            [&req.username],
            |row| {
                let stored_hash: String = row.get(8)?;
                let enabled: bool = row.get(5)?;
                Ok((User {
                    id: row.get(0)?,
                    username: row.get(1)?,
                    email: row.get(2)?,
                    display_name: row.get(3)?,
                    role: row.get(4)?,
                    enabled,
                    created_at: row.get(6)?,
                    last_login: row.get(7)?,
                }, stored_hash, enabled))
            },
        );

        match user_result {
            Ok((user, stored_hash, enabled)) => {
                if !enabled {
                    return Err("User account is disabled".into());
                }
                if stored_hash != password_hash {
                    return Err("Invalid password".into());
                }

                // Generate token (simulated JWT)
                let token = self.generate_token(&user);
                let expires_at = (chrono::Utc::now() + chrono::Duration::hours(24)).to_rfc3339();

                // Update last login
                drop(conn);
                let conn2 = self.db.lock();
                let now = chrono::Utc::now().to_rfc3339();
                conn2.execute(
                    "UPDATE users SET last_login = ?1 WHERE id = ?2",
                    rusqlite::params![now, user.id],
                )
                .ok();

                Ok(LoginResponse {
                    token,
                    user,
                    expires_at,
                })
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                Err("User not found".into())
            }
            Err(e) => Err(format!("Database error: {}", e)),
        }
    }

    pub async fn create_user(&self, req: UserCreateRequest) -> Result<User, String> {
        let id = Uuid::new_v4().to_string();
        let now = chrono::Utc::now().to_rfc3339();
        let password_hash = Self::hash_password(&req.password);
        let display_name = req.display_name.unwrap_or_else(|| req.username.clone());
        let role = req.role.unwrap_or_else(|| "viewer".into());

        let conn = self.db.lock();
        // Check if username exists
        let exists: bool = conn
            .query_row(
                "SELECT COUNT(*) FROM users WHERE username = ?1",
                [&req.username],
                |row| row.get::<_, i64>(0),
            )
            .map(|c| c > 0)
            .unwrap_or(false);

        if exists {
            return Err("Username already exists".into());
        }

        conn.execute(
            "INSERT INTO users (id, username, email, password_hash, display_name, role, enabled) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1)",
            rusqlite::params![id, req.username, req.email, password_hash, display_name, role],
        )
        .map_err(|e| e.to_string())?;

        Ok(User {
            id,
            username: req.username,
            email: req.email,
            display_name,
            role,
            enabled: true,
            created_at: now,
            last_login: None,
        })
    }

    pub async fn list_users(&self) -> UserList {
        let conn = self.db.lock();
        let mut stmt = conn
            .prepare("SELECT id, username, email, display_name, role, enabled, created_at, last_login FROM users ORDER BY created_at DESC")
            .unwrap();
        let users: Vec<User> = stmt
            .query_map([], |row| {
                Ok(User {
                    id: row.get(0)?,
                    username: row.get(1)?,
                    email: row.get(2)?,
                    display_name: row.get(3)?,
                    role: row.get(4)?,
                    enabled: row.get(5)?,
                    created_at: row.get(6)?,
                    last_login: row.get(7)?,
                })
            })
            .unwrap()
            .filter_map(|r| r.ok())
            .collect();

        let total = users.len();
        UserList { users, total }
    }

    pub async fn get_user(&self, id: &str) -> Result<User, String> {
        let conn = self.db.lock();
        conn.query_row(
            "SELECT id, username, email, display_name, role, enabled, created_at, last_login FROM users WHERE id = ?1",
            [id],
            |row| {
                Ok(User {
                    id: row.get(0)?,
                    username: row.get(1)?,
                    email: row.get(2)?,
                    display_name: row.get(3)?,
                    role: row.get(4)?,
                    enabled: row.get(5)?,
                    created_at: row.get(6)?,
                    last_login: row.get(7)?,
                })
            },
        )
        .map_err(|e| format!("User not found: {}", e))
    }

    pub async fn update_user(&self, id: &str, req: UserUpdateRequest) -> Result<User, String> {
        let mut user = self.get_user(id).await?;
        let conn = self.db.lock();

        if let Some(email) = &req.email {
            user.email = email.clone();
            conn.execute("UPDATE users SET email=?1 WHERE id=?2", rusqlite::params![email, id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(name) = &req.display_name {
            user.display_name = name.clone();
            conn.execute("UPDATE users SET display_name=?1 WHERE id=?2", rusqlite::params![name, id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(role) = &req.role {
            user.role = role.clone();
            conn.execute("UPDATE users SET role=?1 WHERE id=?2", rusqlite::params![role, id])
                .map_err(|e| e.to_string())?;
        }
        if let Some(enabled) = req.enabled {
            user.enabled = enabled;
            conn.execute("UPDATE users SET enabled=?1 WHERE id=?2", rusqlite::params![enabled as i32, id])
                .map_err(|e| e.to_string())?;
        }

        Ok(user)
    }

    pub async fn delete_user(&self, id: &str) -> Result<bool, String> {
        let conn = self.db.lock();
        let affected = conn
            .execute("DELETE FROM users WHERE id = ?1", [id])
            .map_err(|e| e.to_string())?;
        Ok(affected > 0)
    }

    pub async fn change_password(&self, user_id: &str, current_password: &str, new_password: &str) -> Result<(), String> {
        let conn = self.db.lock();
        let stored_hash: String = conn
            .query_row(
                "SELECT password_hash FROM users WHERE id = ?1",
                [user_id],
                |row| row.get(0),
            )
            .map_err(|e| format!("User not found: {}", e))?;

        if stored_hash != Self::hash_password(current_password) {
            return Err("Current password is incorrect".into());
        }

        let new_hash = Self::hash_password(new_password);
        conn.execute(
            "UPDATE users SET password_hash = ?1 WHERE id = ?2",
            rusqlite::params![new_hash, user_id],
        )
        .map_err(|e| e.to_string())?;

        Ok(())
    }

    pub async fn verify_token(&self, token: &str) -> Result<User, String> {
        // Simulated token verification
        // In production, this would decode a JWT
        let parts: Vec<&str> = token.split('.').collect();
        if parts.len() != 3 {
            return Err("Invalid token format".into());
        }

        let username = parts.get(1).unwrap_or(&"unknown");
        let conn = self.db.lock();
        conn.query_row(
            "SELECT id, username, email, display_name, role, enabled, created_at, last_login FROM users WHERE username = ?1 AND enabled = 1",
            [username],
            |row| {
                Ok(User {
                    id: row.get(0)?,
                    username: row.get(1)?,
                    email: row.get(2)?,
                    display_name: row.get(3)?,
                    role: row.get(4)?,
                    enabled: row.get(5)?,
                    created_at: row.get(6)?,
                    last_login: row.get(7)?,
                })
            },
        )
        .map_err(|_| "Invalid or expired token".into())
    }

    // Role-based access control
    pub async fn get_roles(&self) -> RoleList {
        let roles = vec![
            Role {
                name: "admin".into(),
                description: "Full system access".into(),
                permissions: vec![
                    "users:read".into(), "users:write".into(), "users:delete".into(),
                    "plugins:read".into(), "plugins:write".into(), "plugins:delete".into(),
                    "pipelines:read".into(), "pipelines:write".into(), "pipelines:execute".into(),
                    "notifications:read".into(), "notifications:send".into(),
                    "dashboard:read".into(), "audit:read".into(),
                ],
            },
            Role {
                name: "operator".into(),
                description: "Operational access for day-to-day tasks".into(),
                permissions: vec![
                    "users:read".into(),
                    "plugins:read".into(), "plugins:write".into(),
                    "pipelines:read".into(), "pipelines:execute".into(),
                    "notifications:read".into(), "notifications:send".into(),
                    "dashboard:read".into(), "audit:read".into(),
                ],
            },
            Role {
                name: "viewer".into(),
                description: "Read-only access".into(),
                permissions: vec![
                    "users:read".into(),
                    "plugins:read".into(),
                    "pipelines:read".into(),
                    "notifications:read".into(),
                    "dashboard:read".into(),
                    "audit:read".into(),
                ],
            },
        ];

        RoleList { roles }
    }

    pub async fn create_role(&self, req: RoleCreateRequest) -> Result<Role, String> {
        // Simulated role creation (in-memory)
        Ok(Role {
            name: req.name,
            description: req.description,
            permissions: req.permissions,
        })
    }

    pub async fn has_permission(&self, user_id: &str, permission: &str) -> bool {
        match self.get_user(user_id).await {
            Ok(user) => {
                match user.role.as_str() {
                    "admin" => true,
                    "operator" => !permission.contains(":delete"),
                    "viewer" => permission.ends_with(":read"),
                    _ => false,
                }
            }
            Err(_) => false,
        }
    }

    pub async fn count_users(&self) -> usize {
        let conn = self.db.lock();
        conn.query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0))
            .unwrap_or(0)
    }

    fn generate_token(&self, user: &User) -> String {
        let header = base64_encode("{\"alg\":\"HS256\",\"typ\":\"JWT\"}");
        let payload = base64_encode(&format!("{{\"sub\":\"{}\",\"username\":\"{}\",\"role\":\"{}\",\"iat\":{}}}",
            user.id, user.username, user.role,
            chrono::Utc::now().timestamp()
        ));
        let signature = base64_encode("nexusops_signature_simulated");
        format!("{}.{}.{}", header, payload, signature)
    }

    fn hash_password(password: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(password.as_bytes());
        hasher.update(b"nexusops_salt_v1");
        hex::encode(hasher.finalize())
    }
}

fn base64_encode(input: &str) -> String {
    // Simple base64-like encoding for simulation
    let bytes = input.as_bytes();
    let mut result = String::new();
    for (i, &b) in bytes.iter().enumerate() {
        let ch = ((b as u32 + i as u32 + 13) % 62) as u8;
        result.push(match ch {
            0..=9 => (b'0' + ch) as char,
            10..=35 => (b'a' + ch - 10) as char,
            _ => (b'A' + ch - 36) as char,
        });
    }
    result
}
