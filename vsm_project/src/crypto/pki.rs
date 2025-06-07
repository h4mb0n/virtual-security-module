use crate::error::{VsmError, VsmResult};
use rcgen::{
    Certificate, CertificateParams, KeyPair, DistinguishedName, BasicConstraints, IsCa, KeyUsagePurpose,
    PKCS_RSA_SHA256, ExtendedKeyUsagePurpose, SignatureAlgorithm, CertifiedKey, generate_simple_self_signed
};

const RSA_KEY_ALG: &SignatureAlgorithm = &PKCS_RSA_SHA256; // Algorithme RSA par défaut pour PKI
const ROOT_CA_VALIDITY_YEARS: u16 = 20;
const SUB_CA_VALIDITY_YEARS: u16 = 10;
const USER_CERT_VALIDITY_YEARS: u16 = 2;


/// Génère une CA Racine auto-signée (RSA 2048).
/// Retourne la paire de clés (privée/publique) et le certificat signé.
pub fn generate_root_ca(subject_common_name: &str) -> VsmResult<(KeyPair, Certificate)> {
    log::info!("Génération de la CA Racine: CN={}", subject_common_name);
    
    // Configurer les paramètres du certificat
    let mut params = CertificateParams::default();
    let mut dn = DistinguishedName::new();
    dn.push(rcgen::DnType::CommonName, subject_common_name);
    // dn.push(rcgen::DnType::OrganizationName, "Mon Organisation VSM");
    params.distinguished_name = dn;
    params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained); // CA racine sans contrainte de chemin
    params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign]; // Peut signer des certs et des CRLs
    
    // Dates de validité
    let now = time::OffsetDateTime::now_utc();
    params.not_before = now;
    params.not_after = now + time::Duration::days((365 * ROOT_CA_VALIDITY_YEARS).into());
    
    // Créer et auto-signer le certificat avec les paramètres personnalisés
    let cert = Certificate::new(params)
        .map_err(|e| {
            log::error!("Erreur création certificat CA Racine: {}", e);
            VsmError::CryptoError(format!("Erreur création certificat CA Racine: {}", e))
        })?;
    
    // Générer la paire de clés RSA
    let key_pair = KeyPair::generate_for(RSA_KEY_ALG)
        .map_err(|e| {
            log::error!("Erreur génération clé CA Racine: {}", e);
            VsmError::CryptoError(format!("Erreur génération clé CA Racine: {}", e))
        })?;
    
    // Auto-signer le certificat
    let cert_signed = cert.self_signed(&key_pair)
        .map_err(|e| {
            log::error!("Erreur auto-signature CA Racine: {}", e);
            VsmError::CryptoError(format!("Erreur auto-signature CA Racine: {}", e))
        })?;
    
    log::info!("CA Racine auto-signée générée avec succès.");
    Ok((key_pair, cert_signed))
}

/// Génère une Sous-CA signée par la CA Racine fournie.
pub fn generate_sub_ca(
    subject_common_name: &str,
    issuer_key: &KeyPair,      // Clé privée de la CA Racine
    issuer_cert: &Certificate, // Certificat de la CA Racine
) -> VsmResult<(KeyPair, Certificate)> {
    log::info!("Génération de la Sous-CA: CN={}, Issuer={:?}",
               subject_common_name, issuer_cert.params().distinguished_name);
    
    // Configurer les paramètres du certificat
    let mut params = CertificateParams::default();
    let mut dn = DistinguishedName::new();
    dn.push(rcgen::DnType::CommonName, subject_common_name);
    params.distinguished_name = dn;
    params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0)); // Contrainte de chemin: 0 signifie qu'elle ne peut signer que des certs finaux
    params.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    
    // Dates de validité
    let now = time::OffsetDateTime::now_utc();
    params.not_before = now;
    params.not_after = now + time::Duration::days((365 * SUB_CA_VALIDITY_YEARS).into());
    
    // Créer un certificat non-signé
    let cert = Certificate::new(params)
        .map_err(|e| {
            log::error!("Erreur création certificat Sous-CA: {}", e);
            VsmError::CryptoError(format!("Erreur création certificat Sous-CA: {}", e))
        })?;
    
    // Générer la paire de clés pour la Sous-CA
    let sub_ca_key_pair = KeyPair::generate_for(RSA_KEY_ALG)
        .map_err(|e| {
            log::error!("Erreur génération clé Sous-CA: {}", e);
            VsmError::CryptoError(format!("Erreur génération clé Sous-CA: {}", e))
        })?;
    
    // Signer le certificat avec la clé de la CA racine
    let cert_signed = cert.signed_by(issuer_key, issuer_cert, &sub_ca_key_pair)
        .map_err(|e| {
            log::error!("Erreur signature Sous-CA par Racine: {}", e);
            VsmError::CryptoError(format!("Erreur signature Sous-CA par Racine: {}", e))
        })?;
    
    log::info!("Sous-CA signée générée avec succès.");
    Ok((sub_ca_key_pair, cert_signed))
}

/// Génère un certificat utilisateur final signé par la Sous-CA.
/// Utilise la clé publique fournie par l'utilisateur (format PEM).
pub fn generate_user_cert(
    user_common_name: &str, // Ex: user_id ou email
    user_public_key_pem: &str, // Clé publique fournie par l'utilisateur
    issuer_key: &KeyPair,      // Clé privée de la Sous-CA
    issuer_cert: &Certificate, // Certificat de la Sous-CA
) -> VsmResult<Certificate> {
    log::info!("Génération certificat utilisateur: CN={}, Issuer={:?}",
               user_common_name, issuer_cert.params().distinguished_name);

    // Analyser la clé publique de l'utilisateur depuis le PEM fourni
    let user_key_pair = KeyPair::from_pem(user_public_key_pem)
        .map_err(|e| {
            log::error!("Clé publique utilisateur PEM invalide: {}", e);
            VsmError::BadRequest(format!("Clé publique utilisateur invalide ou non supportée: {}", e))
        })?;
    log::debug!("Clé publique utilisateur chargée depuis PEM.");

    // Configurer les paramètres du certificat
    let subject_alt_names = vec![user_common_name.to_string()];
    let mut params = CertificateParams::new(subject_alt_names)
        .map_err(|e| {
            log::error!("Erreur création SAN: {}", e);
            VsmError::InternalError(format!("Erreur création SAN: {}", e))
        })?;
    
    params.distinguished_name.push(rcgen::DnType::CommonName, user_common_name);
    params.is_ca = IsCa::NoCa;
    params.key_usages = vec![KeyUsagePurpose::DigitalSignature, KeyUsagePurpose::KeyEncipherment, KeyUsagePurpose::KeyAgreement];
    params.extended_key_usages = vec![ExtendedKeyUsagePurpose::ClientAuth];
    
    // Validité
    let now = time::OffsetDateTime::now_utc();
    params.not_before = now;
    params.not_after = now + time::Duration::days((365 * USER_CERT_VALIDITY_YEARS).into());
    
    // Créer le certificat (non signé)
    let cert = Certificate::new(params)
        .map_err(|e| {
            log::error!("Erreur création certificat utilisateur: {}", e);
            VsmError::CryptoError(format!("Erreur création certificat utilisateur: {}", e))
        })?;
    
    // Signer le certificat avec la clé de la Sous-CA
    let cert_signed = cert.signed_by(issuer_key, issuer_cert, &user_key_pair)
        .map_err(|e| {
            log::error!("Erreur signature certificat utilisateur par Sous-CA: {}", e);
            VsmError::CryptoError(format!("Erreur signature certificat utilisateur par Sous-CA: {}", e))
        })?;
    
    log::info!("Certificat utilisateur signé généré avec succès pour {}.", user_common_name);
    Ok(cert_signed)
}

/// Génère un simple certificat auto-signé (pour des tests ou usages simples)
/// Utilise la nouvelle API simplifiée de rcgen 0.13.2
pub fn generate_simple_cert(common_name: &str, alt_names: Vec<String>) -> VsmResult<CertifiedKey> {
    log::info!("Génération d'un certificat simple auto-signé pour: {}", common_name);
    
    // Combiner le CN avec les noms alternatifs fournis
    let mut names = alt_names;
    names.push(common_name.to_string());
    
    // Utiliser l'API simplifiée pour générer le certificat
    let certified_key = generate_simple_self_signed(names)
        .map_err(|e| {
            log::error!("Erreur génération certificat simple: {}", e);
            VsmError::CryptoError(format!("Erreur génération certificat simple: {}", e))
        })?;
    
    log::info!("Certificat simple auto-signé généré avec succès.");
    Ok(certified_key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcgen::KeyPair;

    // Helper pour générer une clé RSA pour les tests
    fn generate_test_rsa_key() -> KeyPair {
        KeyPair::generate_for(&PKCS_RSA_SHA256).expect("Génération clé test échouée")
    }

    #[test]
    fn test_pki_chain() {
        // 1. Générer Racine
        let (root_key, root_cert) = generate_root_ca("Test Root CA VSM").expect("Root CA gen failed");
        println!("Root CA Subject: {:?}", root_cert.params().distinguished_name);
        assert!(root_cert.is_self_signed());

        // 2. Générer Sous-CA
        let (sub_key, sub_cert) = generate_sub_ca("Test Users Sub CA", &root_key, &root_cert)
            .expect("Sub CA gen failed");
        println!("Sub CA Subject: {:?}", sub_cert.params().distinguished_name);
        // Vérifier la chaîne (basique)
        assert_eq!(sub_cert.params().issued_by_def.as_ref().unwrap().params().distinguished_name,
                   root_cert.params().distinguished_name);

        // 3. Générer Cert Utilisateur
        let user_key = generate_test_rsa_key();
        let user_public_key_pem = user_key.public_key_pem();

        let user_cert = generate_user_cert("test_user@vsm.local", &user_public_key_pem, &sub_key, &sub_cert)
            .expect("User cert gen failed");
        println!("User Cert Subject: {:?}", user_cert.params().distinguished_name);
        // Vérifier la chaîne (basique)
        assert_eq!(user_cert.params().issued_by_def.as_ref().unwrap().params().distinguished_name,
                   sub_cert.params().distinguished_name);

        // Vérifier que la clé publique dans le certificat utilisateur correspond
        let user_cert_public_key = KeyPair::from_pem(&user_cert.serialize_pem_with_signer(&user_key).unwrap())
            .unwrap()
            .public_key_raw();
        assert_eq!(user_key.public_key_raw(), user_cert_public_key);
    }

    #[test]
    fn test_simple_certificate() {
        // Tester la nouvelle fonction qui utilise l'API simplifiée
        let alt_names = vec!["test.vsm.local".to_string(), "localhost".to_string()];
        let CertifiedKey { cert, key_pair } = generate_simple_cert("simple.vsm.local", alt_names)
            .expect("Simple cert gen failed");
        
        println!("Simple Cert Subject: {:?}", cert.params().distinguished_name);
        println!("Simple Cert SANs: {:?}", cert.params().subject_alt_names);
        
        // Vérifier que le certificat est auto-signé
        assert!(cert.is_self_signed());
        
        // Vérifier que tous les noms alternatifs sont présents
        let sans = &cert.params().subject_alt_names;
        assert!(sans.contains(&"test.vsm.local".to_string()));
        assert!(sans.contains(&"localhost".to_string()));
        assert!(sans.contains(&"simple.vsm.local".to_string()));
    }

    #[test]
    fn test_generate_user_cert_invalid_key() {
        let (root_key, root_cert) = generate_root_ca("Test Root CA").unwrap();
        let (sub_key, sub_cert) = generate_sub_ca("Test Sub CA", &root_key, &root_cert).unwrap();

        let invalid_pem = "-----BEGIN PUBLIC KEY-----\ninvalid\n-----END PUBLIC KEY-----";
        let result = generate_user_cert("test_user", invalid_pem, &sub_key, &sub_cert);

        assert!(result.is_err());
        if let Err(VsmError::BadRequest(msg)) = result {
            println!("Erreur attendue (clé user invalide): {}", msg);
            assert!(msg.contains("Clé publique utilisateur invalide"));
        } else {
            panic!("Erreur inattendue: {:?}", result);
        }
    }
}