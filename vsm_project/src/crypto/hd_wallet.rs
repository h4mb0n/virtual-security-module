use crate::error::{VsmError, VsmResult};
use slip10::{derive_key_from_path, Curve, BIP32Path};
use ed25519_dalek::SigningKey;
use std::convert::TryInto;
use std::hash::{Hash, Hasher};
use std::collections::hash_map::DefaultHasher;

use std::str::FromStr;

// Structure pour le chemin de dérivation (exemple SLIP-10)
// m / purpose' / coin_type' / account' / change / index
// Nous allons utiliser: m / 42' / 0' / user_index' / resource_index'
// 42' est un purpose non enregistré, spécifique à ce VSM.
// 0' est le "coin type" interne au VSM.
const PURPOSE: u32 = 42;
const VSM_COIN_TYPE: u32 = 0;
const HARDENED_OFFSET: u32 = 0x80000000;

/// Dérive une clé Ed25519 pour une signature WebAuthn ou droits en utilisant SLIP-10.
/// Path: "m/PURPOSE'/VSM_COIN_TYPE'/<user_index>'/<resource_index>'"
/// Le dernier niveau (resource_index) n'est PAS hardened pour permettre potentiellement
/// la dérivation de clés publiques sans la clé privée parente (si nécessaire un jour).
/// Mais ici, on dérive toujours la clé privée.
/// Pour la clé de droits, resource_index = RIGHTS_KEY_INDEX (0).
pub fn derive_ed25519_key(master_seed_bytes: &[u8], user_index: u32, resource_index: u32) -> VsmResult<SigningKey> {
    log::debug!("Dérivation clé Ed25519: user_idx={}, resource_idx={}", user_index, resource_index);

    // Construire le chemin de dérivation SLIP-10
    // Indices "hardened" (avec ') sont >= HARDENED_OFFSET
    let path = [
        HARDENED_OFFSET | PURPOSE,         // purpose' (42')
        HARDENED_OFFSET | VSM_COIN_TYPE,   // coin_type' (0')
        HARDENED_OFFSET | user_index,      // account' (user_index')
        //HARDENED_OFFSET | 0,             // change' (si on suivait BIP44 strict)
        resource_index,                    // index (resource_index, non-hardened)
                                           // Note: Si resource_index > 0x7FFFFFFF, il devient hardened implicitement
                                           // mais SLIP-10 pourrait le rejeter. Gardons <= 0x7FFFFFFF.
    ];
    log::trace!("Chemin de dérivation: {:?}", path);

    // Construct BIP32Path from components
    let path_string = format!("m/{}'/{}'/{}'/{}", 
        PURPOSE, VSM_COIN_TYPE, user_index, resource_index);
    let bip32_path = BIP32Path::from_str(&path_string)
        .map_err(|e| VsmError::InternalError(format!("Erreur création BIP32Path: {:?}", e)))?;
    log::trace!("Chemin BIP32: {:?}", bip32_path);


    let derived_node = derive_key_from_path(master_seed_bytes, Curve::Ed25519, &bip32_path)
        .map_err(|e| {
            log::error!("Erreur dérivation SLIP-10 pour le chemin {:?}: {:?}", path, e);
            VsmError::CryptoError(format!("Erreur dérivation SLIP-10: {:?}", e))
        })?;
    log::debug!("Node dérivé obtenu.");

    // Extraire la clé privée Ed25519 (32 bytes)
    let key_bytes = derived_node.private_key();
    if key_bytes.len() != 32 {
         log::error!("Taille de clé dérivée incorrecte: {} bytes (attendu 32)", key_bytes.len());
        return Err(VsmError::CryptoError(format!(
            "Taille de clé dérivée incorrecte: {}", key_bytes.len()
        )));
    }

    // Copier dans un array [u8; 32]
    let key_bytes_array: [u8; 32] = key_bytes.try_into()
         .expect("Slice length already checked to be 32"); // Doit réussir

    let signing_key = SigningKey::from_bytes(&key_bytes_array);
    log::info!("Clé de signature Ed25519 dérivée avec succès.");
    Ok(signing_key)
}

/// Fonction pour "hasher" un service_id en un index u32 pour la dérivation.
/// Utilise DefaultHasher pour la simplicité, mais une fonction de hachage
/// cryptographique (ex: SHA256 puis troncature) serait plus robuste contre
/// les collisions intentionnelles.
/// Limite la sortie à 31 bits pour éviter le bit "hardened".
pub fn hash_service_id_to_index(service_id: &str) -> u32 {
    let mut hasher = DefaultHasher::new();
    service_id.hash(&mut hasher);
    let hash_value = hasher.finish();
    // On prend les 31 bits de poids faible (masque 0x7FFFFFFF)
    let index = (hash_value & 0x7FFFFFFF) as u32;
    log::trace!("Hash de '{}' -> index {}", service_id, index);
    index
}

// Index fixe pour la clé de droits (Niveau 2 : m/42'/0'/user'/0)
pub const RIGHTS_KEY_INDEX: u32 = 0;


#[cfg(test)]
mod tests {
    use super::*;
    use crate::crypto::bip39; // Assurez-vous que bip39 est accessible

    #[test]
    fn test_derivation_consistency() {
        // Utiliser une seed connue pour la reproductibilité du test
        let phrase = "legal winner thank year wave sausage worth useful legal winner thank yellow"; // 12 mots = 128 bits d'entropie
        let seed = bip39::recover_seed_from_phrase(phrase).expect("Seed recovery failed");

        let user_idx = 1u32;
        let resource_idx = hash_service_id_to_index("google.com");
        let rights_idx = RIGHTS_KEY_INDEX;

        let key1 = derive_ed25519_key(&seed, user_idx, resource_idx).expect("Derivation 1 failed");
        let key2 = derive_ed25519_key(&seed, user_idx, resource_idx).expect("Derivation 2 failed");
        let key_rights = derive_ed25519_key(&seed, user_idx, rights_idx).expect("Rights key derivation failed");
        let key_other_user = derive_ed25519_key(&seed, user_idx + 1, resource_idx).expect("Other user derivation failed");
        let key_other_resource = derive_ed25519_key(&seed, user_idx, resource_idx + 1).expect("Other resource derivation failed");


        assert_eq!(key1.to_bytes(), key2.to_bytes(), "Les dérivations identiques doivent produire la même clé");
        assert_ne!(key1.to_bytes(), key_rights.to_bytes(), "La clé de ressource doit être différente de la clé de droits");
        assert_ne!(key1.to_bytes(), key_other_user.to_bytes(), "Les clés pour différents utilisateurs doivent être différentes");
        assert_ne!(key1.to_bytes(), key_other_resource.to_bytes(), "Les clés pour différentes ressources doivent être différentes");

        // Afficher la clé publique pour info (hex)
        let public_key_hex = hex::encode(key1.verifying_key().as_bytes());
        println!("Clé publique dérivée (user={}, resource={}) hex: {}", user_idx, resource_idx, public_key_hex);
        let public_key_rights_hex = hex::encode(key_rights.verifying_key().as_bytes());
        println!("Clé publique droits (user={}, resource={}) hex: {}", user_idx, rights_idx, public_key_rights_hex);
    }

    #[test]
    fn test_hash_to_index() {
        let index1 = hash_service_id_to_index("google.com");
        let index2 = hash_service_id_to_index("google.com");
        let index3 = hash_service_id_to_index("amazon.com");

        assert_eq!(index1, index2, "Le hash doit être déterministe");
        assert_ne!(index1, index3, "Différents inputs doivent (probablement) donner différents outputs");
        // Vérifier que le bit hardened n'est pas activé
        assert!(index1 < HARDENED_OFFSET, "L'index ne doit pas dépasser 0x7FFFFFFF");
        assert!(index3 < HARDENED_OFFSET, "L'index ne doit pas dépasser 0x7FFFFFFF");
        println!("Index pour google.com: {}", index1);
        println!("Index pour amazon.com: {}", index3);
    }
}