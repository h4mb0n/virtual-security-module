use actix_web::{get, post, web, App, HttpResponse, HttpServer, middleware::Logger};
use std::sync::{Arc, Mutex};
use ed25519_dalek::Signer;
// use actix_web::http::uri::Scheme; // Unused

// Importer les modules locaux
mod error;
mod models;
mod crypto; // Le module crypto principal qui ré-exporte les autres
use crate::models::{InitializeRequest, InitializeResponse, StatusResponse, SignWebAuthnRequest, SignWebAuthnResponse, InitMode}; // Keep specific imports now that models.rs exists

// Utiliser les types définis localement
use error::{VsmError, VsmResult};




#[derive(Default)] // Permet VsmState::default()
pub struct VsmState {
    initialized: bool,
    // !! EN PROD: Remplacer par un stockage sécurisé et persistant !!
    // Ces champs sont juste pour la démonstration de la logique crypto.
    master_seed: Option<Vec<u8>>,
    // Clés PKI (KeyPair contient la clé privée, Certificate contient la publique)
    // Elles devraient être chiffrées au repos.
    root_ca_key: Option<rcgen::KeyPair>,
    root_ca_cert: Option<rcgen::Certificate>,
    sub_ca_key: Option<rcgen::KeyPair>,
    sub_ca_cert: Option<rcgen::Certificate>,
    // Ajouter ici d'autres éléments d'état: map des utilisateurs, groupes, etc.
    // users: HashMap<String, UserInfo>,
    // groups: HashMap<String, GroupInfo>,
}

// Type alias pour l'état partagé thread-safe
pub type SharedVsmState = web::Data<Arc<Mutex<VsmState>>>;

// --- Handlers ---


#[post("/initialize")]
async fn initialize(
    req: web::Json<InitializeRequest>,
    state_arc: SharedVsmState, 
) -> VsmResult<HttpResponse> { 
    log::info!("Requête reçue pour /initialize: mode={:?}", req.mode);
    let mut state = state_arc.lock()
        .map_err(|e| VsmError::MutexLockError(format!("Verrouillage état échoué: {}", e)))?; // Gestion erreur Mutex

    // Vérifier si déjà initialisé (sauf si Recover)
    if state.initialized && req.mode == InitMode::Generate {
         log::warn!("Tentative d'initialisation (Generate) sur VSM déjà initialisé.");
        return Err(VsmError::AlreadyInitialized);
    }

    let mut response = InitializeResponse {
        status: "Initialisation échouée".to_string(),
        seed_phrase: None,
        shares: None,
        root_ca_info: None,
    };

    match req.mode {
        InitMode::Generate => {
            log::info!("Mode Generate sélectionné.");
            let (mnemonic, seed) = crypto::bip39::generate_seed_phrase()?;
            log::info!("Nouvelle seed phrase générée.");

            // Optionnel: Générer et diviser avec Shamir (ex: 3 sur 5)
             // TODO: Rendre configurable via `req` ou fichier de config
/*            let threshold: u8 = req.threshold.unwrap_or(3);
            let total_shares: u8 = req.total_shares.unwrap_or(5); // Ensure total_shares is used if provided

            if total_shares > 0 && threshold > 0 {
                 let shares_bytes = crypto::shamir::split_secret(&seed, total_shares, threshold)?; // Utiliser &seed
                 let shares_hex = crypto::shamir::shares_to_hex(&shares_bytes);
                 log::info!("Seed divisée en {} parts Shamir (seuil {}).", total_shares, threshold);
                 response.shares = Some(shares_hex); // Renvoyer les parts hexadécimales
            }
*/

            // !! IMPORTANT: La seed phrase ne doit être retournée qu'UNE SEULE fois.
            // Une implémentation robuste nécessiterait un mécanisme pour s'assurer
            // que cette réponse n'est envoyée qu'à l'initiateur de la cérémonie.
   //         response.seed_phrase = Some(mnemonic.to_phrase().to_string()); // Use to_phrase()

            // Stocker la seed
            state.master_seed = Some(seed); // seed est déjà Vec<u8>
/*
            // Générer la PKI
            // TODO: Utiliser des noms/organisations configurables
            let (root_key, root_cert) = crypto::pki::generate_root_ca("VSM Root CA Example")?;
            let root_dn = format!("{:?}", root_cert.params().distinguished_name); // Utiliser format! avec Debug
            log::info!("CA Racine générée: {}", root_dn);
            response.root_ca_info = Some(root_dn);
             state.root_ca_key = Some(root_key); // Stocker sécurisé !
             state.root_ca_cert = Some(root_cert); // Stocker

            // Générer la Sous-CA utilisateurs
            let (sub_key, sub_cert) = crypto::pki::generate_sub_ca(
                "VSM Users Sub CA Example",
                state.root_ca_key.as_ref().ok_or(VsmError::InternalError("Clé CA Racine manquante après génération".to_string()))?,
                state.root_ca_cert.as_ref().ok_or(VsmError::InternalError("Cert CA Racine manquant après génération".to_string()))?
            )?;
             log::info!("Sous-CA Utilisateurs générée: {:?}", sub_cert.params().distinguished_name); // Utiliser {:?} pour log
             state.sub_ca_key = Some(sub_key); // Stocker sécurisé !
             state.sub_ca_cert = Some(sub_cert); // Stocker

            response.status = "VSM Initialisé avec succès (Generate)".to_string();
            state.initialized = true;
            log::info!("État VSM marqué comme initialisé.");
        }
        InitMode::RecoverFromSeed => {
             log::info!("Mode RecoverFromSeed sélectionné.");
            let phrase = req.data.as_ref()
                .and_then(|d| d.get(0)) // Prend la première string comme seed phrase
                .ok_or_else(|| {
                    log::error!("Seed phrase manquante pour RecoverFromSeed");
                    VsmError::InvalidInitializationData
                 })?;
            let seed = crypto::bip39::recover_seed_from_phrase(phrase)?;
             state.master_seed = Some(seed); // seed est déjà Vec<u8>

             // TODO: Re-générer la PKI de manière déterministe si elle était dérivée
             // OU la recharger depuis un stockage sécurisé chiffré avec une clé dérivée de la seed.
             // C'est une partie CRUCIALE et complexe manquante ici.
             log::warn!("Logique de rechargement/regénération PKI/état non implémentée pour RecoverFromSeed.");

             response.status = "VSM Récupéré depuis Seed (rechargement état à implémenter)".to_string();
             state.initialized = true; // Marquer comme initialisé (même si l'état complet n'est pas là)
             log::info!("État VSM marqué comme initialisé après récupération de seed.");
        }
        InitMode::RecoverFromShares => {
            log::info!("Mode RecoverFromShares sélectionné.");
            let shares_hex = req.data.as_ref().ok_or(VsmError::InvalidInitializationData)?;
            let shares_bytes = crypto::shamir::hex_to_shares(shares_hex)?;
             // Lire threshold/total depuis la requête ou utiliser des valeurs par défaut/config
             let threshold = req.threshold.unwrap_or(3); // TODO: Lire depuis config sécurisée
             let total_shares = req.total_shares.unwrap_or(5); // TODO: Lire depuis config sécurisée

            let secret_bytes = crypto::shamir::combine_secrets(&shares_bytes, total_shares, threshold)?;
            state.master_seed = Some(secret_bytes);

            // TODO: Logique de rechargement PKI/état comme pour RecoverFromSeed.
            log::warn!("Logique de rechargement PKI/état non implémentée pour RecoverFromShares.");

            response.status = "VSM Récupéré depuis Shares (rechargement état à implémenter)".to_string();
            state.initialized = true; // Marquer comme initialisé
            log::info!("État VSM marqué comme initialisé après récupération de shares.");
*/
        }
    }

    // Renvoyer la réponse (qui peut contenir des infos sensibles comme seed/shares !)
    // Une API de production devrait avoir un flux plus sécurisé pour ces éléments.
    Ok(HttpResponse::Ok().json(response))
}


#[get("/status")]
async fn status(state_arc: SharedVsmState) -> VsmResult<HttpResponse> {
    log::debug!("Requête reçue pour /status");
     let state = state_arc.lock()
         .map_err(|e| VsmError::MutexLockError(format!("Verrouillage état échoué: {}", e)))?;

    let sub_ca_info = state.sub_ca_cert.as_ref().map(|c| format!("{:?}", c.params().distinguished_name)); // Utiliser format! avec Debug

     Ok(HttpResponse::Ok().json(StatusResponse {
        initialized: state.initialized,
        status: if state.initialized { "OK" } else { "Not Initialized" }.to_string(),
        active_sub_ca_info: sub_ca_info,
    }))
}

#[cfg(feature = "exclude")]
#[post("/sign/webauthn")]
async fn sign_webauthn(
    req: web::Json<SignWebAuthnRequest>,
    state_arc: SharedVsmState,
    // Injecté par middleware: user_id_from_token: String,
) -> VsmResult<HttpResponse> {
     log::info!("Requête reçue pour /sign/webauthn pour service: {} / credential: {}", req.service_id, req.credential_id);
     let state = state_arc.lock().map_err(|e| VsmError::MutexLockError(format!("Verrouillage état échoué: {}", e)))?;

     if !state.initialized {
         log::warn!("Tentative de signature WebAuthn sur VSM non initialisé.");
        return Err(VsmError::NotInitialized);
    }

    let master_seed_bytes = state.master_seed.as_ref().ok_or_else(|| {
        log::error!("/sign/webauthn: Bytes de seed maître non disponibles dans l'état.");
        VsmError::InternalError("Bytes de seed maître non disponibles".to_string())
    })?;

     // --- TODO: Logique d'authentification/autorisation ---
     // 1. Vérifier que l'utilisateur authentifié (user_id_from_token) existe dans le VSM.
     // 2. Obtenir l'index VSM (user_index) de cet utilisateur.
     // 3. Vérifier que l'utilisateur a le droit d'utiliser `req.credential_id` pour `req.service_id`.
     //    Ceci peut impliquer de vérifier une table `user_credentials` ou les permissions de groupe.
     let user_index: u32 = 42; // <<<<< PLACEHOLDER - DOIT ÊTRE RÉCUPÉRÉ
     log::debug!("Utilisation de l'index utilisateur placeholder: {}", user_index);


     // Calculer l'index de ressource pour le service
     let resource_index = crypto::hd_wallet::hash_service_id_to_index(&req.service_id);

     // Dériver la clé de signature Ed25519 spécifique
     let signing_key = crypto::hd_wallet::derive_ed25519_key(master_seed_bytes, user_index, resource_index)?;
     log::debug!("Clé Ed25519 dérivée pour user_idx {} et resource_idx {}", user_index, resource_index);

     // --- TODO: Implémentation correcte de la signature WebAuthn ---
     // Le processus réel est plus complexe:
     // 1. Décoder `req.client_data_json_b64url` pour obtenir le `clientDataJSON`.
     // 2. Vérifier le `challenge` et `origin` dans `clientDataJSON`.
     // 3. Construire `authenticatorData` (RP ID hash, flags, sign count, AAGUID, credential ID, clé publique si enregistrement).
     // 4. Calculer `signedData = authenticatorData || sha256(clientDataJSON)`.
     // 5. Signer `signedData` avec `signing_key`.
     // 6. Encoder la signature en Base64URL.
     // 7. Encoder `authenticatorData` en Base64URL.

     // Placeholder TRES simplifié : on signe juste le challenge brut
     let message_to_sign = req.challenge.as_bytes(); // Incorrect, devrait être le hash des données concaténées
     let signature = signing_key.sign(message_to_sign);
     let signature_hex = hex::encode(signature.to_bytes()); // Exemple Hex, WebAuthn utilise Base64URL
     log::info!("Challenge WebAuthn signé (placeholder) avec succès pour service {}", req.service_id);


     // Retourner les données au format attendu (Base64URL souvent) - ici placeholder
     // Les valeurs authenticator_data et client_data_json sont juste des placeholders.
     Ok(HttpResponse::Ok().json(SignWebAuthnResponse {
         credential_id: req.credential_id.clone(), // Rappeler l'ID utilisé
         authenticator_data: "authDataPlaceholder_Base64URL".to_string(),
         client_data_json: req.client_data_json_b64url.clone(), // Rappeler l'input
         signature: signature_hex, // Devrait être Base64URL
         user_handle: Some("userHandlePlaceholder_Base64URL".to_string()), // Optionnel
     }))
}

// --- TODO: Implémenter les autres handlers ---
// #[post("/groups")]
// async fn create_group(...) -> VsmResult<HttpResponse> { ... }

// #[post("/groups/{group_id}/members")]
// async fn add_member(...) -> VsmResult<HttpResponse> { ... }

// ... et ainsi de suite ...

// --- Main ---
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Configuration du logger via la variable d'environnement RUST_LOG
    // Ex: RUST_LOG=info,vsm_project=debug actix-web=warn cargo run
    env_logger::init_from_env(env_logger::Env::default().default_filter_or("info"));
    log::info!("Logger initialisé.");

    // Créer l'état partagé (en mémoire pour l'instant)
    let vsm_state_data = web::Data::new(Arc::new(Mutex::new(VsmState::default())));
    log::info!("État VSM en mémoire initialisé.");

    log::info!("Lancement du serveur VSM sur http://127.0.0.1:8080");

    HttpServer::new(move || {
        App::new()
            // Logger Actix: logue les requêtes entrantes et sortantes
            .wrap(Logger::default())
             .wrap(Logger::new("%a %{User-Agent}i")) // Format de log customisé
            .app_data(vsm_state_data.clone()) // Partager l'état VSM
            // TODO: Ajouter ici le middleware pour l'authentification mTLS
            // TODO: Ajouter ici le middleware pour la validation JWT (après mTLS)
            // TODO: Ajouter ici le middleware pour extraire l'identité client (cert/user_id)
            .service(initialize)
            .service(status)
            //.service(sign_webauthn)
            // .service(create_group) // Décommenter quand implémenté
            // .service(add_member)   // Décommenter quand implémenté
            // ... enregistrer les autres services/handlers ici ...
    })
    // TODO: Configurer bind() pour écouter sur 0.0.0.0 si besoin d'accès externe
    // TODO: Configurer TLS (idéalement mTLS) ici avec .bind_rustls() ou .bind_openssl()
    .bind(("127.0.0.1", 8080))? // Bind HTTP simple pour le moment
    .run()
    .await
}