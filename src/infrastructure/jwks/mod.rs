use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use rsa::{
    pkcs1::{EncodeRsaPrivateKey, EncodeRsaPublicKey},
    traits::PublicKeyParts,
    RsaPrivateKey, RsaPublicKey,
};
use base64::{Engine as _, engine::general_purpose};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{application::AppError, domain::UserId};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: Uuid, // user_id
    pub exp: i64,
    pub iat: i64,
    pub aud: String,
}

pub struct JwksProvider {
    private_key: RsaPrivateKey,
    public_key: RsaPublicKey,
    kid: String,
}

impl JwksProvider {
    pub fn new() -> Result<Self, AppError> {
        let mut rng = rand::thread_rng();
        let private_key = RsaPrivateKey::new(&mut rng, 2048)
            .map_err(|e| AppError::Internal(format!("Failed to generate RSA key: {}", e)))?;
        let public_key = RsaPublicKey::from(&private_key);
        let kid = Uuid::new_v4().to_string();

        Ok(Self {
            private_key,
            public_key,
            kid,
        })
    }

    pub fn sign_token(&self, user_id: &UserId) -> Result<String, AppError> {
        let now = Utc::now();
        let exp = now + Duration::hours(24);

        let claims = Claims {
            sub: user_id.0,
            exp: exp.timestamp(),
            iat: now.timestamp(),
            aud: "chat-app".to_string(),
        };

        let mut header = Header::new(Algorithm::RS256);
        header.kid = Some(self.kid.clone());

        // Use PKCS#1 DER format
        let private_key_der = self
            .private_key
            .to_pkcs1_der()
            .map_err(|e| AppError::Internal(format!("Failed to encode private key: {}", e)))?;

        let encoding_key = EncodingKey::from_rsa_der(private_key_der.as_bytes());

        encode(&header, &claims, &encoding_key)
            .map_err(|e| AppError::Internal(format!("Failed to sign token: {}", e)))
    }

    pub fn verify_token(&self, token: &str) -> Result<Claims, AppError> {
        // Use PKCS#1 DER format
        let public_key_der = self
            .public_key
            .to_pkcs1_der()
            .map_err(|e| AppError::Internal(format!("Failed to encode public key: {}", e)))?;

        let decoding_key = DecodingKey::from_rsa_der(public_key_der.as_bytes());

        let mut validation = Validation::new(Algorithm::RS256);
        validation.set_audience(&["chat-app"]);

        decode::<Claims>(token, &decoding_key, &validation)
            .map(|data| data.claims)
            .map_err(|e| AppError::AuthenticationFailed(format!("Invalid token: {}", e)))
    }

    pub fn to_jwks_json(&self) -> Result<serde_json::Value, AppError> {
        // Encode modulus and exponent in base64url
        let n = general_purpose::URL_SAFE_NO_PAD.encode(self.public_key.n().to_bytes_be());
        let e = general_purpose::URL_SAFE_NO_PAD.encode(self.public_key.e().to_bytes_be());

        Ok(serde_json::json!({
            "keys": [{
                "kty": "RSA",
                "use": "sig",
                "alg": "RS256",
                "kid": self.kid,
                "n": n,
                "e": e,
            }]
        }))
    }
}

impl Default for JwksProvider {
    fn default() -> Self {
        Self::new().expect("Failed to create JwksProvider")
    }
}
