use serde::{Deserialize, Serialize};

// --- Structures JSON pour les requêtes et réponses ---

// --- /initialize ---
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub enum InitMode {
    Generate, // Génère une nouvelle seed
    RecoverFromSeed, // Utilise une seed fournie
    RecoverFromShares, // Utilise des parts Shamir fournies
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InitializeRequest {
    pub mode: InitMode,
    // Requis pour RecoverFromSeed (la seed phrase)
    // Requis pour RecoverFromShares (les parts hexadécimales)
    #[serde(default)] // Permet à data d'être absent si non nécessaire (ex: Generate)
    pub data: Option<Vec<String>>,
    // Pour RecoverFromShares, seuil et nombre total (optionnel si encodé dans les parts)
    #[serde(default)]
    pub threshold: Option<u8>,
    #[serde(default)]
    pub total_shares: Option<u8>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct InitializeResponse {
    pub status: String,
    // Seulement pour Generate: la seed phrase générée
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed_phrase: Option<String>,
    // Seulement pour Generate: les parts Shamir générées (hex) si applicable
    #[serde(skip_serializing_if = "Option::is_none")]
    pub shares: Option<Vec<String>>,
    // Informations sur la CA racine créée (ex: ID, sujet)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub root_ca_info: Option<String>,
}

// --- /status ---
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct StatusResponse {
    pub initialized: bool,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_sub_ca_info: Option<String>, // Info sur la sous-CA utilisateurs active
    // Ajouter d'autres infos pertinentes (version, etc.)
}

// --- /sign/webauthn ---
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SignWebAuthnRequest {
    // user_jwt est vérifié par middleware, on a besoin de l'user_id associé
    // Cet ID serait injecté dans le handler par le middleware.
    // pub user_id: String, // Provenant du JWT validé
    pub credential_id: String, // Identifiant de la clé à utiliser (souvent b64url)
    pub service_id: String,   // Identifiant du service (ex: "google.com", "amazon.com")
    pub challenge: String,    // Challenge fourni par le RP (souvent Base64URL)
    pub client_data_json_b64url: String, // clientDataJSON déjà encodé b64url par le client/extension
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SignWebAuthnResponse {
    pub credential_id: String,       // Rappel de l'ID utilisé
    pub authenticator_data: String, // Données d'authentification (Base64URL)
    pub client_data_json: String,   // Données client JSON (Base64URL) - Rappel de l'input
    pub signature: String,          // Signature (Base64URL)
    pub user_handle: Option<String>, // User handle (optionnel, Base64URL)
}

// --- /sign/authorization ---
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SignAuthorizationRequest {
    // user_id extrait du JWT par middleware
    pub resource_type: String, // "credential", "group_membership", "group_management"
    pub resource_id: String,   // credential_id ou group_id
    pub principal_id: String,  // ID de l'utilisateur/groupe à qui on donne l'autorisation
    pub permission: String,    // Ex: "read", "sign", "manage", "add_member"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<u64>, // Timestamp d'expiration (optionnel)
    #[serde(default)]
    pub context: Option<serde_json::Value>, // Contexte additionnel (optionnel)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SignAuthorizationResponse {
    pub authorization_blob: String, // L'autorisation signée (ex: JWS ou format custom b64)
}

// --- /groups ---
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CreateGroupRequest {
    // user_id extrait du JWT par middleware
    pub group_name: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct GroupResponse {
    pub group_id: String,
    pub group_name: String,
    pub managers: Vec<String>, // IDs utilisateurs
    pub members: Vec<String>,  // IDs utilisateurs
    pub keys: Vec<String>,     // credential_ids
    pub vsm_group_signature: String, // Signature du VSM sur cet état du groupe
}

// --- /groups/{group_id}/members ---
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AddMemberRequest {
    // manager_id extrait du JWT par middleware
    pub user_id_to_add: String,
    pub role: String, // "member" ou "manager"
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AddMemberResponse {
    pub status: String,
    pub updated_group: GroupResponse, // Retourne l'état mis à jour du groupe
}

// --- /groups/{group_id}/keys ---
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AddKeyToGroupRequest {
     // owner_id extrait du JWT par middleware (propriétaire de la clé)
     pub credential_id: String, // Clé à ajouter
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AddKeyToGroupResponse {
    pub status: String,
    pub updated_group: GroupResponse, // Retourne l'état mis à jour du groupe
}

// --- Types pour les opérations PKI (exemple) ---
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EnrollUserRequest {
    // ra_agent_id extrait du JWT par middleware
    pub pre_auth_blob: String, // L'autorisation signée par 2 admins
    pub user_public_key_pem: String, // Clé publique RSA/ECC de l'utilisateur
    pub user_identifier: String, // Identifiant unique de l'utilisateur (ex: email, uuid)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EnrollUserResponse {
    pub status: String,
    pub user_certificate_pem: String, // Certificat X.509 signé
    pub user_id: String, // ID interne généré ou confirmé
    pub issuer_info: String, // Nom de la sous-CA émettrice
}

// --- Structure d'Erreur Standard (déplacée dans error.rs) ---
// Voir src/error.rs pour ErrorResponseJson