# Virtual Security Module over Confidential Container

Src : WIP  
Docs : ok  
PPT : ok VSM + Retex draft  


## 1- Projet Rust implémentant les fonctionnalités 

vsm_project/  
├── Cargo.toml         # Dépendances du projet (serde, crypto libs, web framework, etc.)  
├── src/  
│   ├── main.rs        # Point d'entrée : initialisation, lancement du serveur API  
│   ├── lib.rs         # Optionnel : si le cœur est aussi une bibliothèque  
│   ├── error.rs       # Définition des erreurs personnalisées pour l'application  
│   ├── config.rs      # Chargement et gestion de la configuration (seuils SSS, algos, etc.)  
│   │  
│   ├── api/           # Gestion des requêtes externes (ex: via mTLS)  
│   │   ├── mod.rs  
│   │   ├── handlers.rs  # Fonctions répondant aux endpoints (init, sign, manage_user...)  
│   │   ├── middleware.rs# Gestion de l'authentification (mTLS, validation JWT Keycloak)  
│   │   └── schemas.rs   # Structures de données pour les requêtes/réponses (sérialisation/désérialisation)  
│   │  
│   ├── core/          # Logique centrale et état du VSM  
│   │   ├── mod.rs  
│   │   ├── vsm.rs       # Structure principale du VSM, gestion de l'état global  
│   │   ├── state.rs     # Chargement/Sauvegarde de l'état chiffré du VSM  
│   │   └── init.rs      # Logique d'initialisation (/initialize), gestion seed/SSS  
│   │  
│   ├── crypto/        # Opérations et primitives cryptographiques  
│   │   ├── mod.rs  
│   │   ├── algorithms.rs# Constantes/Enums pour les algorithmes supportés (RSA, Ed25519...)  
│   │   ├── bip39.rs     # Génération/validation de seed phrases  
│   │   ├── hd_wallet.rs # Dérivation de clés HD (pour droits, passkeys)  
│   │   ├── pki.rs       # Gestion de la PKI : CA Racine, Sous-CAs, génération/signature certificats  
│   │   ├── shamir.rs    # Implémentation du Partage de Secret de Shamir (SSS)  
│   │   ├── signing.rs   # Logique de signature (WebAuthn, autorisations)  
│   │   └── storage.rs   # Chiffrement/Déchiffrement sécurisé des clés stockées (clés PKI)  
│   │  
│   ├── models/        # Modèles de données internes du domaine  
│   │   ├── mod.rs  
│   │   ├── user.rs      # Représentation d'un utilisateur  
│   │   ├── group.rs     # Représentation d'un groupe  
│   │   ├── credential.rs# Représentation d'une passkey/credential  
│   │   ├── role.rs      # Représentation des rôles (Fondateur, Admin, User, RA Agent)  
│   │   └── authorization.rs # Représentation des autorisations signées  
│   │  
│   ├── services/      # Logique métier de haut niveau (workflows)  
│   │   ├── mod.rs  
│   │   ├── user_service.rs # Création/Révocation utilisateurs, gestion certificats  
│   │   ├── group_service.rs# Création/Gestion groupes, membres, clés  
│   │   ├── auth_service.rs # Logique liée aux flux d'authentification mTLS/JWT  
│   │   └── webauthn_service.rs # Traitement spécifique aux flux WebAuthn (signature challenge)  
│   │  
│   ├── storage/       # Abstraction pour la persistance (si nécessaire au-delà de core::state)  
│   │   ├── mod.rs  
│   │   ├── interface.rs # Traits définissant l'interface de stockage  
│   │   └── encrypted_file.rs # Implémentation (ex: fichier chiffré)  
│   │  
│   └── utils/         # Fonctions utilitaires diverses (logging, conversions...)  
│       ├── mod.rs  
│       └── logger.rs    # Configuration du logging sécurisé  
│  
└── tests/             # Tests unitaires et d'intégration  
    ├── core_tests.rs  
    ├── crypto_tests.rs  
    └── ...  


**Explication :**

* **`api`**: Gère toute l'interaction avec l'extérieur. Valide les entrées et délègue le travail aux `services`.
* **`core`**: Contient l'état central du VSM (`vsm.rs`) et la logique fondamentale de gestion de cet état (`state.rs`, `init.rs`). 
* **`crypto`**: Regroupe toutes les opérations cryptographiques complexes : dérivation HD, gestion PKI, SSS, signatures, chiffrement des clés stockées.
* **`models`**: Définit les entités utilisateurs, groupes, etc.
* **`services`**: Implémente les fonctionnalités (gestion des utilisateurs, des groupes, des passkeys).
* **`config.rs`**: Centralise la lecture de la configuration externe.
* **`error.rs`**: Gestion des erreurs

## 2- Endpoints

## Liste des Endpoints Potentiels

**Initialisation et Statut**

* `POST /initialize`: Initialise le VSM (génère une nouvelle seed ou utilise des parts SSS/seed fournie). Endpoint à usage unique ou nécessitant une autorisation spéciale (Fondateurs).
* `GET /status`: Vérifie l'état de santé et l'initialisation du VSM.

**Gestion des Utilisateurs et Rôles**

* `POST /users/preauthorize`: Pré-autorise un nouvel utilisateur (requiert signature de 2 Admins).
* `POST /users/enroll`: Finalise l'enrôlement d'un utilisateur avec sa clé publique (requiert mTLS d'un RA Agent + autorisation pré-signée). Génère et retourne le certificat utilisateur.
* `DELETE /users/{user_id}`: Révoque un utilisateur et ses certificats/accès (requiert autorisation Admin).
* `POST /admins`: Crée un nouvel administrateur (requiert seuil de Fondateurs).
* `POST /users/{user_id}/recover`: Transfère/récupère les accès d'un utilisateur (requiert seuil d'Admins).

**Gestion de la PKI**

* `POST /pki/sub-ca/regenerate`: Régénère la sous-CA des utilisateurs (requiert autorisation spéciale, ex: Fondateurs).
* `GET /pki/crl`: Récupère la liste de révocation de certificats (CRL).

**Opérations de Signature**

* `POST /sign/webauthn`: Signe un challenge d'authentification WebAuthn pour un utilisateur/service donné (requiert mTLS de l'utilisateur + JWT valide).
* `POST /sign/authorization`: Signe une autorisation de partage de clé ou de gestion de groupe (requiert mTLS de l'utilisateur + JWT valide).

**Gestion des Groupes**

* `POST /groups`: Crée un nouveau groupe (requiert mTLS de l'utilisateur + JWT valide).
* `GET /groups`: Liste les groupes auxquels l'utilisateur (identifié par mTLS/JWT) a accès.
* `GET /groups/{group_id}`: Récupère les détails d'un groupe spécifique.
* `POST /groups/{group_id}/members`: Ajoute un membre/manager à un groupe (requiert mTLS d'un manager du groupe + JWT valide).
* `DELETE /groups/{group_id}/members/{user_id}`: Retire un membre/manager d'un groupe (requiert mTLS d'un manager du groupe + JWT valide).
* `POST /groups/{group_id}/keys`: Ajoute une clé (credential) à un groupe (requiert mTLS du *propriétaire* de la clé + JWT valide).
* `DELETE /groups/{group_id}/keys/{credential_id}`: Retire une clé d'un groupe (requiert mTLS d'un manager ou du propriétaire de la clé).




## 3- Run

**Pour exécuter :**

1.  Lancez le serveur : `cargo run --bin vsm_project` (depuis la racine `vsm_project/`).
2.  Dans un autre terminal, lancez le client : `cargo run --manifest-path client/Cargo.toml --bin vsm_client` (depuis la racine `vsm_project/`).
