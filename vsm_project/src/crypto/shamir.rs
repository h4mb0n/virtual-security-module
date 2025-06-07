use crate::error::{VsmError, VsmResult};
use sharks::{Sharks, Share}; // Using sharks crate
use hex;

/// Divise un secret (ex: seed BIP39) en parts Shamir.
pub fn split_secret(secret: &[u8], total_shares: u8, threshold: u8) -> VsmResult<Vec<Vec<u8>>> {
    log::debug!("Division du secret ({} bytes) en {} parts Shamir (seuil {}).", secret.len(), total_shares, threshold);
    if threshold > total_shares || threshold < 2 {
        log::error!("Configuration Shamir invalide: seuil={}, total={}", threshold, total_shares);
        return Err(VsmError::BadRequest(format!(
            "Configuration Shamir invalide: seuil ({}) doit être >= 2 et <= total ({}).",
            threshold, total_shares
        )));
    }
    if secret.is_empty() {
        log::error!("Tentative de division d'un secret vide.");
        return Err(VsmError::BadRequest("Le secret à diviser ne peut pas être vide.".to_string()));
    }

    // Using the sharks crate
    let sharks = Sharks(threshold);
    let dealer = sharks.dealer(secret);
    let shares: Vec<Share> = dealer.take(total_shares as usize).collect();
    
    // Convert shares to Vec<u8> format - correctly serialize each share
    let shares_bytes: Vec<Vec<u8>> = shares.into_iter()
        .map(|share| {
            // Each share has an x-coordinate (index) and y-coordinate (value)
            let mut bytes = Vec::new();
            bytes.push(share.x()); // The x-coordinate is just a byte
            bytes.extend_from_slice(share.y()); // The y-coordinate is a sequence of bytes
            bytes
        })
        .collect();

    log::info!("Secret divisé avec succès en {} parts.", shares_bytes.len());
    Ok(shares_bytes)
}

/// Recombine des parts Shamir pour retrouver le secret.
pub fn combine_secrets(shares: &[Vec<u8>], total_shares: u8, threshold: u8) -> VsmResult<Vec<u8>> {
    log::debug!("Recombinaison de {} parts Shamir (total={}, seuil={}).", shares.len(), total_shares, threshold);
    if shares.len() < threshold as usize {
        log::error!("Pas assez de parts fournies: {} < seuil {}", shares.len(), threshold);
        return Err(VsmError::BadRequest(format!(
            "Pas assez de parts fournies ({} < seuil {})",
            shares.len(), threshold
        )));
    }
    if threshold > total_shares || threshold < 2 {
        log::error!("Configuration Shamir invalide: seuil={}, total={}", threshold, total_shares);
        return Err(VsmError::BadRequest(format!(
            "Configuration Shamir invalide: seuil ({}) doit être >= 2 et <= total ({}).",
            threshold, total_shares
        )));
    }

    // Ensure all shares have valid format
    if let Some(first_len) = shares.first().map(|s| s.len()) {
        if !shares.iter().all(|s| s.len() == first_len) {
            log::error!("Les parts Shamir fournies n'ont pas toutes la même longueur.");
            return Err(VsmError::BadRequest("Les parts Shamir doivent avoir la même longueur.".to_string()));
        }
    } else {
        return Err(VsmError::BadRequest("Aucune part fournie.".to_string()));
    }

    // Convert to Share format - correctly deserialize each share
    let sharks_shares: Vec<Share> = shares.iter()
        .take(threshold as usize) // Only use the necessary amount of shares
        .map(|bytes| {
            if bytes.is_empty() {
                return Err(VsmError::BadRequest("Part Shamir invalide: vide".to_string()));
            }
            
            // First byte is the x-coordinate (index)
            let x = bytes[0];
            // Remaining bytes form the y-coordinate (value)
            let y = &bytes[1..];
            
            // Create a Share from x and y
            Ok(Share::new(x, y))
        })
        .collect::<Result<Vec<Share>, VsmError>>()?;

    // Recover the secret
    let sharks = Sharks(threshold);
    let secret = sharks.recover(&sharks_shares).map_err(|e| {
        log::error!("Erreur lors de la recombinaison Shamir: {:?}", e);
        VsmError::CryptoError(format!("Erreur lors de la recombinaison Shamir: {:?}", e))
    })?;

    log::info!("Secret Shamir recombiné avec succès ({} bytes).", secret.len());
    Ok(secret)
}

// Helper pour convertir Vec<Vec<u8>> en Vec<String> (hex)
pub fn shares_to_hex(shares: &[Vec<u8>]) -> Vec<String> {
    shares.iter().map(hex::encode).collect()
}

// Helper pour convertir Vec<String> (hex) en Vec<Vec<u8>>
pub fn hex_to_shares(hex_shares: &[String]) -> VsmResult<Vec<Vec<u8>>> {
    hex_shares.iter()
        .map(|s| hex::decode(s).map_err(|e| {
             log::error!("Erreur décodage Hex d'une part: {}", e);
            VsmError::BadRequest(format!("Part hexadécimale invalide: {}", e))
        }))
        .collect() // Collecte les Result<Vec<u8>, VsmError>
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_combine_success() {
        let secret = b"mon secret tres important";
        let total: u8 = 5;
        let threshold: u8 = 3;

        let shares = split_secret(secret, total, threshold).expect("Split failed");
        assert_eq!(shares.len(), total as usize);

        // Convert to hex and back for simulation
        let hex_shares = shares_to_hex(&shares);
        let decoded_shares = hex_to_shares(&hex_shares).expect("Hex decode failed");
        assert_eq!(shares, decoded_shares);

        // Combine using only threshold number of shares
        let combined_secret = combine_secrets(&shares[0..threshold as usize], total, threshold).expect("Combine failed");
        assert_eq!(secret, combined_secret.as_slice());

        // Combine using a different subset of shares
        let combined_secret_2 = combine_secrets(&shares[2..5], total, threshold).expect("Combine failed");
        assert_eq!(secret, combined_secret_2.as_slice());
    }

    #[test]
    fn test_combine_insufficient_shares() {
        let secret = b"mon secret";
        let total: u8 = 5;
        let threshold: u8 = 3;
        let shares = split_secret(secret, total, threshold).expect("Split failed");

        // Try combining with fewer shares than threshold
        let result = combine_secrets(&shares[0..2], total, threshold); // Only 2 shares
        assert!(result.is_err());
        if let Err(VsmError::BadRequest(msg)) = result {
            println!("Erreur attendue (pas assez de parts): {}", msg);
            assert!(msg.contains("Pas assez de parts"));
        } else {
            panic!("Erreur inattendue: {:?}", result);
        }
    }

    #[test]
    fn test_invalid_threshold() {
        let secret = b"test";
        let result = split_secret(secret, 5, 6); // threshold > total
        assert!(result.is_err());
        if let Err(VsmError::BadRequest(msg)) = result { 
            assert!(msg.contains("Configuration Shamir invalide")); 
        } else { 
            panic!("Expected BadRequest error") 
        }

        let result = split_secret(secret, 5, 1); // threshold < 2
        assert!(result.is_err());
        if let Err(VsmError::BadRequest(msg)) = result { 
            assert!(msg.contains("Configuration Shamir invalide")); 
        } else { 
            panic!("Expected BadRequest error") 
        }

        let shares = vec![vec![1], vec![2]];
        let result = combine_secrets(&shares, 5, 6); // threshold > total
        assert!(result.is_err());
        if let Err(VsmError::BadRequest(msg)) = result { 
            assert!(msg.contains("Configuration Shamir invalide")); 
        } else { 
            panic!("Expected BadRequest error") 
        }
    }

    #[test]
    fn test_hex_conversion() {
        let shares = vec![vec![0xDE, 0xAD], vec![0xBE, 0xEF]];
        let hex_expected = vec!["dead".to_string(), "beef".to_string()];
        let hex_actual = shares_to_hex(&shares);
        assert_eq!(hex_expected, hex_actual);

        let decoded_actual = hex_to_shares(&hex_actual).expect("Decode failed");
        assert_eq!(shares, decoded_actual);

        let invalid_hex = vec!["dead".to_string(), "nothex".to_string()];
        let result = hex_to_shares(&invalid_hex);
        assert!(result.is_err());
        if let Err(VsmError::BadRequest(msg)) = result {
            println!("Erreur attendue (hex invalide): {}", msg);
            assert!(msg.contains("Part hexadécimale invalide"));
        } else {
            panic!("Erreur inattendue: {:?}", result);
        }
    }
}