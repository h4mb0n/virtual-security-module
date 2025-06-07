use crate::error::{VsmError, VsmResult};
use bip39::{Mnemonic, Language};
use rand::{rngs::OsRng, RngCore};
use sha2::Sha256;
use hmac::{Hmac, Mac};

// Définir un alias pour HMAC-SHA256
type HmacSha256 = Hmac<Sha256>;


// Générer une entropie de 256 bits (32 octets) avec HMAC-SHA256
fn generate_entropy_with_hmac(size: usize, key: &[u8]) -> Vec<u8> {
    // Générer de l'entropie brute avec OsRng
    let mut raw_entropy = vec![0u8; size];
    OsRng.fill_bytes(&mut raw_entropy);

    // Créer un HMAC-SHA256 avec une clé
    let mut mac = HmacSha256::new_from_slice(key)
        .expect("Clé HMAC invalide");
    mac.update(&raw_entropy);

    // Calculer le HMAC
    let result = mac.finalize();
    let hmac_output = result.into_bytes();

    // Retourner les 32 octets
    hmac_output[..size].to_vec()
}

/// Génère une nouvelle seed phrase BIP39 de 24 mots.
pub fn generate_seed_phrase() -> VsmResult<(Mnemonic, Vec<u8>)> {
    
    let key = b"ma_cle_secrete_123"; // Clé arbitraire pour HMAC, a générée dynamiquement !!!!!!!!!!

    let entropy_size = 256 / 8;
    let entropy = generate_entropy_with_hmac(entropy_size, key);
    println!("Entropie jetable (256 bits, {} octets) : {:?}", entropy.len(), entropy);

    // Créer une phrase mnémonique BIP-39 à partir de l'entropie
    let mnemonic = Mnemonic::from_entropy_in(Language::English, &entropy)
        .expect("Entropie invalide");

    // Utiliser une chaîne vide comme passphrase par défaut pour la Seed BIP39 standard
    let seed_bytes = mnemonic.to_seed(""); 

    log::debug!("Seed BIP39 générée depuis mnemonic.");

    Ok((mnemonic, seed_bytes.to_vec()))
}

/// Récupère la Seed depuis une Mnemonic phrase.
pub fn recover_seed_from_phrase(phrase: &str) -> VsmResult<Vec<u8>> {
    log::debug!("Tentative de récupération de Seed depuis une phrase.");
    // Valider et créer l'objet Mnemonic
    let mnemonic = Mnemonic::parse(phrase)
         .map_err(|e| {
             log::error!("Phrase Mnemonic invalide ou erreur: {}", e);
             VsmError::BadRequest(format!("Phrase mnemonic invalide ou mal formée: {}", e))
         })?;

    // Générer la Seed depuis la Mnemonic (avec passphrase vide par défaut)
    let seed_bytes = mnemonic.to_seed("").to_vec();

    log::info!("Seed BIP39 récupérée avec succès depuis la phrase.");
    Ok(seed_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_and_recover() {
        let (mnemonic, seed1) = generate_seed_phrase().expect("Génération échouée");
        let phrase = mnemonic.phrase();
        println!("Generated phrase: {}", phrase); // Afficher pour info de test
        assert_eq!(phrase.split_whitespace().count(), MNEMONIC_TYPE.word_count());

        let seed2 = recover_seed_from_phrase(phrase).expect("Récupération échouée");

        assert_eq!(seed1, seed2, "Les seeds générée et récupérée doivent être identiques");
    }

    #[test]
    fn test_recover_invalid_phrase() {
        let result = recover_seed_from_phrase("invalid phrase not twenty four words long like this one is");
        assert!(result.is_err());
        if let Err(VsmError::BadRequest(msg)) = result {
             println!("Erreur attendue: {}", msg); // Vérifier le message d'erreur
             assert!(msg.contains("mnemonic"));
        } else {
            panic!("Erreur inattendue: {:?}", result);
        }
    }
}