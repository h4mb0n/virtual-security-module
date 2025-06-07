use serde::{Deserialize, Serialize};

/// Modes d'initialisation du VSM.
#[derive(Serialize, Deserialize, Debug, PartialEq, Eq, Clone)]
#[serde(rename_all = "snake_case")] // Ex: generate, recover_from_seed
pub enum InitMode {
    Generate,
    //RecoverFromSeed,
    //RecoverFromShares,
}

/// Requête pour initialiser le VSM.
#[derive(Serialize, Deserialize, Debug)]
pub struct InitializeRequest {
    pub mode: InitMode,
    /// Données nécessaires selon le mode:
    /// - Generate: None (ou options comme threshold/total)
    /// - RecoverFromSeed: Some(vec!["seed phrase words ...".to_string()])
    /// - RecoverFromShares: Some(vec!["share1_hex", "share2_hex", ...])
    pub data: Option<Vec<String>>,
    /// Seuil Shamir (optionnel, utilisé seulement si mode=Generate et data=None)
    pub threshold: Option<u8>,
    /// Nombre total de parts Shamir (optionnel, utilisé seulement si mode=Generate et data=None)
    pub total_shares: Option<u8>,
}

/// Réponse après initialisation.
#[derive(Serialize, Deserialize, Debug)]
pub struct InitializeResponse {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed_phrase: Option<String>, // Renvoyé seulement en mode Generate
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares: Option<Vec<String>>, // Renvoyé seulement si Shamir est utilisé en mode Generate
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_ca_info: Option<String>, // Info sur la CA racine créée/rechargée
}

/// Réponse du endpoint /status.
#[derive(Serialize, Deserialize, Debug)]
pub struct StatusResponse {
    pub initialized: bool,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_sub_ca_info: Option<String>, // Info sur la sous-CA active
}

/// Requête pour signer une assertion WebAuthn.
#[derive(Serialize, Deserialize, Debug)]
pub struct SignWebAuthnRequest {
    pub credential_id: String, // ID de la clé à utiliser (souvent en Base64URL)
    pub service_id: String,    // Identifiant du service (RP ID / domaine)
    pub challenge: String,     // Challenge fourni par le RP (souvent en Base64URL)
    pub client_data_json_b64url: String, // clientDataJSON encodé en Base64URL
    // Potentiellement d'autres options: user_handle, etc.
}

/// Réponse contenant la signature WebAuthn.
#[derive(Serialize, Deserialize, Debug)]
pub struct SignWebAuthnResponse {
    pub credential_id: String,
    pub authenticator_data: String, // authenticatorData encodé (Base64URL)
    pub client_data_json: String,   // clientDataJSON rappelé (Base64URL)
    pub signature: String,          // Signature encodée (Base64URL)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_handle: Option<String>, // User Handle si disponible (Base64URL)
}