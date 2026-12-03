use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use hmac::{Hmac, KeyInit, Mac};
use serde_json::json;
use sha2::{Digest, Sha256};

const RELAY_TOKEN_TTL_MS: u64 = 90_000;
pub(crate) const ANONYMOUS_KEY_FINGERPRINT: &str = "anonymous";
type HmacSha256 = Hmac<Sha256>;

pub(crate) fn api_key_fingerprint(key: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(key.as_bytes()))
}

/// Stateless, short-lived authorization for browser relay upgrades.
///
/// Browser WebSockets cannot send `Authorization`, so `/v1/connect` issues this
/// HMAC-signed token instead of requiring the long-lived API key in a URL. The
/// token is bound to the customer bucket and canonical creator handle, and expires
/// after 90 seconds. It is stateless so every broker process using the same API-key
/// configuration validates it consistently.
#[derive(Debug, Clone)]
pub(crate) struct RelayTokenIssuer {
    key: Vec<u8>,
    customers_by_fingerprint: HashMap<String, String>,
    fingerprints_by_customer: HashMap<String, String>,
}

impl RelayTokenIssuer {
    pub(crate) fn new(api_keys: &HashMap<String, String>) -> Self {
        let mut entries: Vec<_> = api_keys.iter().collect();
        entries.sort_by(|(left, _), (right, _)| left.cmp(right));
        let mut material = String::from("ttl-live-relay-v1");
        for (key, customer) in entries {
            material.push_str(&format!(
                "\n{}:{key}\n{}:{customer}",
                key.len(),
                customer.len()
            ));
        }
        let mut customers_by_fingerprint = HashMap::new();
        let mut fingerprints_by_customer: HashMap<String, String> = HashMap::new();
        for (key, customer) in api_keys {
            let fingerprint = api_key_fingerprint(key);
            customers_by_fingerprint.insert(fingerprint.clone(), customer.clone());
            fingerprints_by_customer
                .entry(customer.clone())
                .or_insert(fingerprint);
        }
        if api_keys.is_empty() {
            customers_by_fingerprint
                .insert(ANONYMOUS_KEY_FINGERPRINT.to_owned(), "anonymous".to_owned());
            fingerprints_by_customer
                .insert("anonymous".to_owned(), ANONYMOUS_KEY_FINGERPRINT.to_owned());
        }
        Self {
            key: Sha256::digest(material.as_bytes()).to_vec(),
            customers_by_fingerprint,
            fingerprints_by_customer,
        }
    }

    pub(crate) fn issue(&self, customer_id: &str, unique_id: &str) -> String {
        let key_fingerprint = self
            .fingerprints_by_customer
            .get(customer_id)
            .map(String::as_str)
            .unwrap_or(ANONYMOUS_KEY_FINGERPRINT);
        let expires = now_unix_ms().saturating_add(RELAY_TOKEN_TTL_MS);
        let payload = serde_json::to_vec(&json!({
            "v": 1,
            "e": expires,
            "c": customer_id,
            "u": unique_id,
            "k": key_fingerprint,
        }))
        .expect("relay token payload serialization is infallible");
        let signature = hmac_sha256(&self.key, &payload);
        format!(
            "rt1.{}.{}",
            URL_SAFE_NO_PAD.encode(payload),
            URL_SAFE_NO_PAD.encode(signature)
        )
    }

    pub(crate) fn verify(&self, token: &str, unique_id: &str) -> Option<String> {
        let mut parts = token.split('.');
        if parts.next() != Some("rt1") {
            return None;
        }
        let payload = parts
            .next()
            .and_then(|part| URL_SAFE_NO_PAD.decode(part).ok())?;
        let signature = parts
            .next()
            .and_then(|part| URL_SAFE_NO_PAD.decode(part).ok())?;
        if parts.next().is_some() || !verify_hmac_sha256(&self.key, &payload, &signature) {
            return None;
        }
        let payload: serde_json::Value = serde_json::from_slice(&payload).ok()?;
        if payload.get("v").and_then(|value| value.as_u64()) != Some(1)
            || payload.get("u").and_then(|value| value.as_str()) != Some(unique_id)
        {
            return None;
        }
        let expires = payload.get("e").and_then(|value| value.as_u64())?;
        if expires <= now_unix_ms() {
            return None;
        }
        let customer_id = payload.get("c").and_then(|value| value.as_str())?;
        let key_fingerprint = payload.get("k").and_then(|value| value.as_str())?;
        if customer_id.is_empty()
            || self.customers_by_fingerprint.get(key_fingerprint)? != customer_id
        {
            return None;
        }
        Some(customer_id.to_owned())
    }
}

fn now_unix_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(u128::from(u64::MAX)) as u64
}

fn hmac_sha256(key: &[u8], message: &[u8]) -> Vec<u8> {
    let mut mac =
        <HmacSha256 as KeyInit>::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(message);
    mac.finalize().into_bytes().to_vec()
}

fn verify_hmac_sha256(key: &[u8], message: &[u8], signature: &[u8]) -> bool {
    let mut mac =
        <HmacSha256 as KeyInit>::new_from_slice(key).expect("HMAC accepts any key length");
    mac.update(message);
    mac.verify_slice(signature).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issuer() -> RelayTokenIssuer {
        RelayTokenIssuer::new(&HashMap::from([(
            "secret".to_owned(),
            "customer".to_owned(),
        )]))
    }

    #[test]
    fn tokens_verify_for_the_same_customer_and_creator() {
        let issuer = issuer();
        let token = issuer.issue("customer", "creator");
        assert_eq!(
            issuer.verify(&token, "creator").as_deref(),
            Some("customer")
        );
    }

    #[test]
    fn tampered_or_wrong_creator_tokens_do_not_verify() {
        let issuer = issuer();
        let token = issuer.issue("customer", "creator");
        assert_eq!(issuer.verify(&token, "other"), None);
        let mut parts: Vec<_> = token.split('.').map(str::to_owned).collect();
        let replacement = if parts[2].starts_with('A') { "B" } else { "A" };
        parts[2].replace_range(0..1, replacement);
        assert_eq!(issuer.verify(&parts.join("."), "creator"), None);
    }

    #[test]
    fn a_different_api_key_configuration_does_not_verify_tokens() {
        let first = issuer();
        let second = RelayTokenIssuer::new(&HashMap::from([(
            "other-secret".to_owned(),
            "customer".to_owned(),
        )]));
        let token = first.issue("customer", "creator");
        assert_eq!(second.verify(&token, "creator"), None);
    }

    #[test]
    fn a_valid_signature_with_an_unbound_customer_does_not_verify() {
        let issuer = issuer();
        let token = issuer.issue("customer", "creator");
        let mut parts: Vec<_> = token.split('.').map(str::to_owned).collect();
        let mut payload: serde_json::Value =
            serde_json::from_slice(&URL_SAFE_NO_PAD.decode(&parts[1]).expect("payload"))
                .expect("json");
        payload["c"] = serde_json::json!("forged-customer");
        parts[1] = URL_SAFE_NO_PAD.encode(serde_json::to_vec(&payload).expect("json"));
        let signature = hmac_sha256(
            &issuer.key,
            &URL_SAFE_NO_PAD.decode(&parts[1]).expect("payload"),
        );
        parts[2] = URL_SAFE_NO_PAD.encode(signature);
        assert_eq!(issuer.verify(&parts.join("."), "creator"), None);
    }
}
