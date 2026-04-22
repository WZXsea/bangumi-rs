use actix_web::{post, web, Result, FromRequest, dev::Payload, http::header};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use jsonwebtoken::{encode, decode, EncodingKey, DecodingKey, Header, Validation};
use model::users;
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
    future::{ready, Ready},
};
use tracing::info;

use crate::{server::AppState, error::ServerError, model::Resp};

fn get_jwt_secret() -> Vec<u8> {
    std::env::var("BANGUMI_JWT_SECRET")
        .unwrap_or_else(|_| "bangumi-rs-super-secret-key-change-me".to_string())
        .into_bytes()
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: i32,     // user_id
    pub exp: usize,   // expiration time
}

#[derive(Deserialize)]
pub struct AuthRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub user_id: i32,
    pub username: String,
}

#[derive(Debug, Clone)]
pub struct AuthedUser {
    pub id: i32,
}

impl FromRequest for AuthedUser {
    type Error = ServerError;
    type Future = Ready<Result<Self, Self::Error>>;

    fn from_request(req: &actix_web::HttpRequest, _payload: &mut Payload) -> Self::Future {
        // 1. 尝试从 Authorization Header 获取
        let token = if let Some(h) = req.headers().get(header::AUTHORIZATION) {
            let auth_str = h.to_str().unwrap_or("");
            if auth_str.starts_with("Bearer ") {
                Some(auth_str[7..].to_string())
            } else {
                None
            }
        } else {
            // 2. 尝试从 Query String 获取 (用于播放器等外部调用场景)
            req.query_string()
                .split('&')
                .find(|s| s.starts_with("token="))
                .and_then(|s| s.get(6..))
                .map(|t| {
                    percent_encoding::percent_decode_str(t)
                        .decode_utf8_lossy()
                        .into_owned()
                })
        };

        let token = match token {
            Some(t) => t,
            None => return ready(Err(ServerError::Internal(anyhow::anyhow!("未提供认证Token")))),
        };

        let token_data = match decode::<Claims>(
            &token,
            &DecodingKey::from_secret(&get_jwt_secret()),
            &Validation::default(),
        ) {
            Ok(c) => c,
            Err(_) => return ready(Err(ServerError::Internal(anyhow::anyhow!("Token无效或已过期")))),
        };

        ready(Ok(AuthedUser { id: token_data.claims.sub }))
    }
}

#[post("/api/auth/register")]
pub async fn register(
    state: web::Data<Arc<AppState>>,
    req: web::Json<AuthRequest>,
) -> Result<web::Json<Resp<AuthResponse>>, ServerError> {
    // Check if user already exists
    let existing_user = users::Entity::find()
        .filter(users::Column::Username.eq(&req.username))
        .one(state.db.conn())
        .await?;

    if existing_user.is_some() {
        return Ok(web::Json(Resp::err(400, "用户名已被注册".to_string())));
    }

    // Hash password
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2
        .hash_password(req.password.as_bytes(), &salt)
        .map_err(|e| ServerError::Internal(anyhow::anyhow!("密码加密失败: {}", e)))?
        .to_string();

    // Create user
    let new_user = users::ActiveModel {
        username: Set(req.username.clone()),
        password_hash: Set(password_hash),
        ..Default::default()
    };

    let inserted_user = new_user.insert(state.db.conn()).await?;

    // Create token
    let expiration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize
        + 30 * 24 * 3600; // 30 days expiration

    let claims = Claims {
        sub: inserted_user.id,
        exp: expiration,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(&get_jwt_secret()),
    )
    .map_err(|e| ServerError::Internal(anyhow::anyhow!("Token生成失败: {}", e)))?;

    info!("新用户注册成功: {}", inserted_user.username);

    Ok(web::Json(Resp::ok(AuthResponse {
        token,
        user_id: inserted_user.id,
        username: inserted_user.username,
    })))
}

#[post("/api/auth/login")]
pub async fn login(
    state: web::Data<Arc<AppState>>,
    req: web::Json<AuthRequest>,
) -> Result<web::Json<Resp<AuthResponse>>, ServerError> {
    // Find user
    let user = users::Entity::find()
        .filter(users::Column::Username.eq(&req.username))
        .one(state.db.conn())
        .await?;

    let user = match user {
        Some(u) => u,
        None => return Ok(web::Json(Resp::err(401, "用户名或密码错误".to_string()))),
    };

    // Verify password
    let parsed_hash = PasswordHash::new(&user.password_hash)
        .map_err(|e| ServerError::Internal(anyhow::anyhow!("密码解析失败: {}", e)))?;

    if Argon2::default()
        .verify_password(req.password.as_bytes(), &parsed_hash)
        .is_err()
    {
        return Ok(web::Json(Resp::err(401, "用户名或密码错误".to_string())));
    }

    // Create token
    let expiration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as usize
        + 30 * 24 * 3600;

    let claims = Claims {
        sub: user.id,
        exp: expiration,
    };

    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(&get_jwt_secret()),
    )
    .map_err(|e| ServerError::Internal(anyhow::anyhow!("Token生成失败: {}", e)))?;

    info!("用户登录成功: {}", user.username);

    Ok(web::Json(Resp::ok(AuthResponse {
        token,
        user_id: user.id,
        username: user.username,
    })))
}
