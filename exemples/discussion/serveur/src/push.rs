//! Notifications « push » du web : chiffrées ici, lisibles seulement par l'appareil de destination.
//! RFC 8291 (chiffrement) et RFC 8292 (VAPID, qui prouve l'identité du serveur).
use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes128Gcm, Nonce};
use base64::engine::general_purpose::URL_SAFE_NO_PAD as B64;
use base64::Engine;
use hkdf::Hkdf;
use p256::ecdsa::{signature::Signer, Signature, SigningKey};
use p256::elliptic_curve::sec1::ToEncodedPoint;
use p256::{PublicKey, SecretKey};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::Sha256;

/// Ce que le navigateur donne quand la personne accepte les notifications.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Abonnement {
    pub endpoint: String,
    pub keys: Cles,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Cles {
    pub p256dh: String,
    pub auth: String,
}

pub enum Echec {
    /// L'appareil a retiré son accord ou n'existe plus.
    Parti,
    Autre(String),
}

/// Les services de notifications des navigateurs. Le serveur n'écrit à aucune autre adresse :
/// sinon, un abonnement inventé pourrait lui faire visiter n'importe quel site.
fn service_connu(url: &reqwest::Url) -> bool {
    let hote = url.host_str().unwrap_or_default();
    let connus = ["fcm.googleapis.com", "jmt17.google.com", "updates.push.services.mozilla.com"];
    let familles = [".push.apple.com", ".notify.windows.com", ".push.services.mozilla.com"];
    url.scheme() == "https"
        && url.port().is_none()
        && (connus.contains(&hote) || familles.iter().any(|f| hote.ends_with(f)))
}

impl Abonnement {
    pub fn valide(&self) -> bool {
        self.endpoint.len() < 1024
            && reqwest::Url::parse(&self.endpoint).is_ok_and(|u| service_connu(&u))
            && self.secrets().is_some()
    }

    fn secrets(&self) -> Option<(PublicKey, Vec<u8>)> {
        let lire = |t: &str| B64.decode(t.trim_end_matches('=')).ok();
        let auth = lire(&self.keys.auth).filter(|a| a.len() == 16)?;
        Some((PublicKey::from_sec1_bytes(&lire(&self.keys.p256dh)?).ok()?, auth))
    }
}

/// La clé qui identifie ce serveur auprès des navigateurs.
#[derive(Clone)]
pub struct Cle(SecretKey);

impl Cle {
    pub fn nouvelle() -> Self {
        Cle(SecretKey::random(&mut rand::rngs::OsRng))
    }

    pub fn lire(texte: &str) -> Option<Self> {
        SecretKey::from_slice(&B64.decode(texte).ok()?).ok().map(Cle)
    }

    pub fn ecrire(&self) -> String {
        B64.encode(self.0.to_bytes())
    }

    pub fn publique(&self) -> String {
        B64.encode(self.0.public_key().to_encoded_point(false).as_bytes())
    }

    /// Un laissez-passer signé, valable douze heures pour un seul service.
    fn passe(&self, service: &str, maintenant: i64) -> String {
        let entete = B64.encode(r#"{"typ":"JWT","alg":"ES256"}"#);
        let contenu = serde_json::json!({
            "aud": service,
            "exp": maintenant + 12 * 3600,
            "sub": "https://github.com/Yagiz243/framework-rust",
        });
        let texte = format!("{entete}.{}", B64.encode(contenu.to_string()));
        let signature: Signature = SigningKey::from(&self.0).sign(texte.as_bytes());
        format!("vapid t={texte}.{}, k={}", B64.encode(signature.to_bytes()), self.publique())
    }
}

fn chiffrer(texte: &[u8], pour: &PublicKey, auth: &[u8], ephemere: &SecretKey, sel: &[u8; 16]) -> Option<Vec<u8>> {
    let publique = ephemere.public_key().to_encoded_point(false);
    let commun = p256::ecdh::diffie_hellman(ephemere.to_nonzero_scalar(), pour.as_affine());
    let mut info = b"WebPush: info\0".to_vec();
    info.extend(pour.to_encoded_point(false).as_bytes());
    info.extend(publique.as_bytes());
    let (mut ikm, mut cle, mut nonce) = ([0u8; 32], [0u8; 16], [0u8; 12]);
    Hkdf::<Sha256>::new(Some(auth), commun.raw_secret_bytes()).expand(&info, &mut ikm).ok()?;
    let derive = Hkdf::<Sha256>::new(Some(sel), &ikm);
    derive.expand(b"Content-Encoding: aes128gcm\0", &mut cle).ok()?;
    derive.expand(b"Content-Encoding: nonce\0", &mut nonce).ok()?;
    let mut clair = texte.to_vec();
    clair.push(2); // fin du seul morceau
    let scelle = Aes128Gcm::new(&cle.into()).encrypt(Nonce::from_slice(&nonce), clair.as_slice()).ok()?;
    let mut corps = sel.to_vec();
    corps.extend(4096u32.to_be_bytes());
    corps.push(65);
    corps.extend(publique.as_bytes());
    corps.extend(scelle);
    Some(corps)
}

pub async fn envoyer(http: &reqwest::Client, cle: &Cle, vers: &Abonnement, texte: &str, maintenant: i64) -> Result<(), Echec> {
    let autre = |t: &str| Echec::Autre(t.into());
    let (pour, auth) = vers.secrets().ok_or(Echec::Parti)?;
    let url = reqwest::Url::parse(&vers.endpoint).map_err(|_| Echec::Parti)?;
    let mut sel = [0u8; 16];
    rand::rngs::OsRng.fill_bytes(&mut sel);
    let ephemere = SecretKey::random(&mut rand::rngs::OsRng);
    let corps = chiffrer(texte.as_bytes(), &pour, &auth, &ephemere, &sel).ok_or_else(|| autre("chiffrement"))?;
    let reponse = http
        .post(url.clone())
        .header("Authorization", cle.passe(&url.origin().ascii_serialization(), maintenant))
        .header("Content-Encoding", "aes128gcm")
        .header("Content-Type", "application/octet-stream")
        .header("TTL", "86400")
        .header("Urgency", "high")
        .body(corps)
        .send()
        .await
        .map_err(|e| Echec::Autre(e.to_string()))?;
    match reponse.status().as_u16() {
        200..=299 => Ok(()),
        404 | 410 => Err(Echec::Parti),
        code => Err(Echec::Autre(format!("{code} {}", reponse.text().await.unwrap_or_default()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// L'exemple officiel de la RFC 8291, section 5.
    #[test]
    fn chiffre_comme_la_norme() {
        let lire = |t: &str| B64.decode(t).unwrap();
        let pour = "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4";
        let corps = chiffrer(
            b"When I grow up, I want to be a watermelon",
            &PublicKey::from_sec1_bytes(&lire(pour)).unwrap(),
            &lire("BTBZMqHH6r4Tts7J_aSIgg"),
            &SecretKey::from_slice(&lire("yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw")).unwrap(),
            &lire("DGv6ra1nlYgDCS1FRnbzlw").try_into().unwrap(),
        );
        let attendu = "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN";
        assert_eq!(B64.encode(corps.unwrap()), attendu);
    }

    #[test]
    fn refuse_les_adresses_inconnues() {
        let ok = |u: &str| service_connu(&reqwest::Url::parse(u).unwrap());
        assert!(ok("https://fcm.googleapis.com/fcm/send/abc") && ok("https://web.push.apple.com/abc"));
        for faux in ["http://fcm.googleapis.com/x", "https://localhost/x", "https://169.254.169.254/", "https://push.apple.com.pirate.net/", "https://fcm.googleapis.com:22/"] {
            assert!(!ok(faux), "{faux}");
        }
    }
}
