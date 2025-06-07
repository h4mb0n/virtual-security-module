# IDEES

## VSM vs. Key Ceremony

1. Emettre les N certifs à destination des membres VIP (Gestionaire de ma Security Authority)
2. Chaque membres VIP :
    * Se présenter au VSM
    * Obtenir sa Seed Phrase
3. Si tous les VIP on recupéré leur Seed Phrase => Mode production




Securiser la partie de gestion des droits (en direct) comme la signature des webauthn




## Presentation : 

Pourquoi passkey tente de resoudre la problematique mot de passe.

**why :** problematique passwd, solution passkey mais elle pose problematique entreprise

**what :** maitre en oeuvre passkey en utilisant des coco (expliquer coco)

**how :** coco dans un contexte entreprise  # Virtual Security Module over Confidential Container
---

## 1 - Contexte

### Stockage des clés
Les clés cryptographiques sont stockées de manière sécurisée dans le Virtual Security Module. Le VSM dispose d'une mémoire protégée qui est résistante aux attaques physiques et logicielles. Les clés sont générées à l'intérieur et ne quittent jamais l'élément sécurisé. Cela garantit qu'elles ne sont jamais exposées à l'environnement externe, ce qui réduit les risques de fuite ou de vol.

### Gestion des clés avec une politique Zero Trust
Les clés ne quittent jamais l’enclave.
Lorsqu'une opération cryptographique est nécessaire, on utilise les clés stockées en interne pour effectuer l'opération. Les clés ne sont jamais exportées. Au lieu de cela, les données à traiter sont envoyées au VSM, qui effectue l'opération et renvoie le résultat.
Seules des opérations cryptographiques sont exposées (ex. chiffrement, déchiffrement, signature).
L’administrateur ne peut pas extraire la clé privée, même s'il a un accès root.

### Génération des clés
Le VSM doit générer des clés cryptographiques de manière aléatoire et sécurisée en utilisant des générateurs de nombres aléatoires.

### Attestation et intégrité
L’enclave génère une preuve cryptographique (attestation) que seul un code validé peut exécuter.
Si quelqu’un modifie le code ou le déploie ailleurs, l’enclave refuse d’accéder aux clés.

### Contrôle d’accès basé sur des politiques strictes
L’accès aux données est dynamique et basé sur des politiques (OPA, attestation).

### Exemples existant : 
* Puce secure element 
* Wallet Hardware crypto
* HSM

## 2 - Fonctionalités : 

### 1- Initialisation 

Une seed phrase (phrase de récupération secrète) est une liste unique de 24 mots qui est générée par le VSM la première fois que vous le configurez. Cette phrase sert de sauvegarde pour les clés privées d'accès aux services des utilisateurs, elle permet de restaurer en toute sécurité l’accès au  VSM.

L'idée est de fournir un endpoint qui ne fonctionnera qu'une fois, soit on **initialise** et cela nous fournit une seed prhrase soit on lui transmet une seed phrase et il se **reinistialise** à l'identique de la dernière fois. A l'issue de cette procédure le endpoint n'est plus disponible.

##### 1 - Endpoint d'initialisation : Un endpoint unique (/initialize) qui ne fonctionne qu'une seule fois.
Deux modes :
    - Mode 1 : Génération d'une nouvelle seed phrase.
    - Mode 2 : Réinitialisation avec une seed phrase existante.

##### 2 - Génération de la seed phrase :
Utiliser un algorithme standard comme BIP39 pour générer une seed phrase de 24 mots.
La seed phrase est dérivée en une clé maîtresse (master key) utilisée pour chiffrer toutes les données du VSM.

##### 3 - Réinitialisation avec une seed phrase :

Le VSM dérive la clé maîtresse à partir de la seed phrase fournie. Restaure l'état précédent du VSM (utilisateurs, passkeys, etc. ou permet de le faire).

##### 4 - Sécurité de l'endpoint :

L'endpoint est désactivé après la première utilisation. Un mécanisme de verrouillage (par exemple, un flag en base de données ou dans le fichier de configuration) empêche toute réutilisation.

### 2 - Sécurité et confidentialité

#### Confidential Container : 
Le VSM fonctionne dans un environnement isolé pour protéger les données en mémoire. Les données sont chiffrées au repos et en transit.

#### Protection de la seed phrase : 
La seed phrase n'est jamais stockée en clair dans le VSM. Elle est utilisée uniquement pour dériver la clé maîtresse lors de l'initialisation ou de la restauration. La seed phrase est générée et affichée une seule fois à l'utilisateur lors de l'initialisation. Elle doit être stockée hors ligne par l'utilisateur (par exemple, sur papier ou dans un gestionnaire de mots de passe).

#### Journalisation et audit : 
Toutes les actions critiques (initialisation, réinitialisation, accès aux passkeys) sont journalisées de manière sécurisée. Les journaux sont chiffrés pour éviter toute fuite d'informations sensibles.

### 3 - Architecture technique

#### Backend :

Un serveur API exposant les endpoints suivants :
    - POST /initialize : Pour initialiser ou réinitialiser le VSM.
    - POST /register : Pour enregistrer un nouvel utilisateur.
    - QQC : Pour effectuer la signature en une opération atomique.

### 2 - Ajout d'un utilisateur

#### Un mécanisme d'authentification forte pour permettre à un utilisateur de se réidentifier ultérieurement.
Pour permettre à un utilisateur de se réidentifier de manière sécurisée, on peut utiliser une signature cryptographique basée sur une clé privée unique à chaque utilisateur. 

- Etape 1 : Enregistrement initial de l'utilisateur

Lors de l'ajout d'un utilisateur, le VSM génère une paire de clés asymétriques (clé publique + clé privée) pour cet utilisateur. La clé privée est stockée de manière sécurisée dans le VSM (chiffrée avec la clé maîtresse dérivée de la seed phrase).

La clé publique est stockée en clair et associée à l'utilisateur.

L'utilisateur reçoit un identifiant unique (par exemple, un UUID) et une preuve d'enregistrement (par exemple, un certificat signé par le VSM).

- Etape 2 : Réidentification de l'utilisateur

Pour se réidentifier, l'utilisateur doit signer un challenge (un message aléatoire généré par le VSM) avec sa clé privée. Le VSM vérifie la signature en utilisant la clé publique de l'utilisateur.

Si la signature est valide, l'utilisateur est authentifié.

Avantages :
- Authentification forte : Seul l'utilisateur possédant la clé privée peut se réidentifier.
- Non-répudiation : La signature prouve que l'utilisateur a bien effectué l'action.

Implémentation technique :
Utiliser un algorithme de signature comme ECDSA (Elliptic Curve Digital Signature Algorithm) ou Ed25519.

Le challenge peut être un nonce (nombre aléatoire à usage unique) pour éviter les attaques par rejeu.

####    Un mécanisme de réajout automatique des utilisateurs après une réinitialisation du VSM avec la seed phrase.
Lorsque le VSM est réinitialisé avec la seed phrase, il doit être capable de récupérer l'état précédent, y compris les utilisateurs et leurs clés. Voici comment cela peut être implémenté :

- Etape 1 : Sauvegarde des utilisateurs

Lors de l'ajout d'un utilisateur, le VSM stocke les informations suivantes :
    - L'identifiant de l'utilisateur.
    - La clé publique de l'utilisateur.
    - La clé privée de l'utilisateur (chiffrée avec la clé maîtresse).
    - Les passkeys associées à l'utilisateur (chiffrées avec la clé maîtresse).
Ces données sont stockées dans une base de données ou un fichier de configuration.

- Etape 2 : Réinitialisation avec la seed phrase

Lorsque le VSM est réinitialisé avec la seed phrase, il dérive à nouveau la clé maîtresse. Il utilise cette clé pour déchiffrer la base de données ou le fichier de configuration. Les utilisateurs et leurs clés sont automatiquement réajoutés au VSM.

- Etape 3 : Vérification de l'intégrité

Le VSM vérifie l'intégrité des données déchiffrées (par exemple, en utilisant un HMAC).
Si les données sont valides, le VSM est restauré à l'identique.

- Avantages : Transparence pour l'utilisateur : Les utilisateurs n'ont pas besoin de se réenregistrer manuellement.
- Cohérence : L'état du VSM est restauré exactement comme avant la réinitialisation.

Implémentation technique :
Utiliser un algorithme de chiffrement symétrique comme AES-256 pour chiffrer les données.
Utiliser un HMAC pour vérifier l'intégrité des données.

---

_**Remarques / questions :**_

* L'utilisation d'AES-256 permet d'imaginer l'utilisation d'un volume chiffré en confidential container ?
* Exigez que le client présente un certificat client valide pour communiquer avec le VSM.
* Limiter la durée de vie des tokens JWT : Utilisez des tokens à courte durée de vie.

_**Réponses :**_

# TEE + Zero Trust + Attestation, un administrateur ne peut pas accéder aux données

# Analyse fonctionelle : Confidential Data Hub vs. VSM

Le Confidential Data Hub est souvent envisagé comme une solution complète pour le stockage et la gestion de divers types de données sensibles, alors que le VSM se focalise sur la cryptographie et la gestion des clés.
Le VSM garantit que les clés ne quittent jamais l’enclave sécurisée et que toutes les opérations sont effectuées à l’intérieur de celle-ci. Cela correspond à un besoin très précis en termes de sécurité cryptographique. Le VSM est une approche spécialisée qui peut être implémentée dans un environnement de type Confidential Data Hub. Le VSM pourrait être vu comme un module spécialisé à l’intérieur d’un Confidential Data Hub.

# Scale up

Clonage d’une instance sécurisée déjà initialisée : 
Image d’instance avec état chiffré : créer une image ou un snapshot du VSM initialisé. Cette image contiendra l’état sécurisé, incluant les clés chiffrées, sans exposer la seed. Lors du scale-up, la nouvelle instance démarre à partir de cette image et utilise la clé dérivée (déjà en place) pour déchiffrer son état. Vérification d’intégrité à l’amorçage : La nouvelle instance doit vérifier l’intégrité de l’état restauré (par exemple via un HMAC) pour s’assurer qu’aucune modification n’a eu lieu pendant le clonage.

# Workflow

Workflow pour garantir que c'est bien l'utilisateur autorisé qui fait une demande au VSM :

## 1 - Authentification auprès de Keycloak :

L'utilisateur s'authentifie auprès de Keycloak qui émet un JWT signé.

## 2 - Demande au VSM :

L'utilisateur ou l'application envoie une demande au VSM, incluant :
    - Le JWT
    - Les données à traiter

## 3 - Vérification du JWT par le VSM :

Le VSM vérifie la signature du JWT en utilisant la clé publique de Keycloak. Le VSM vérifie les claims du JWT. Si le JWT est valide et que l'utilisateur est autorisé, le VSM effectue l'opération.

## 4 - Réponse du VSM :

Le VSM renvoie le résultat de l'opération.

x               # Résumé des clés gérées par le VSM (avec niveaux SA)

Dans notre VSM, toutes les clés sont générées ou dérivées à partir de la seed principale, avec une hiérarchie claire pour les certificats. Voici le résumé mis à jour avec les dépendances correctes.



## Hypothèses générales
- **Seed principale** : Disponible en entrée (pas de coût de récupération initial).
- **HMAC-Sha512** : Utilisé pour la dérivation déterministe, coût constant O(1) pour une taille de données fixe (seed + sel).
- **RSA 2048** : Génération classique ou déterministe implique des calculs exponentiels, mais optimisés dans `rcgen`.
- **Ed25519** : Génération rapide basée sur la courbe Edwards25519.



---

## 1. Clé de la CA Racine (SA Niveau 0)
- **Type** : RSA 2048 bits
- **Génération** : Non déterministe
- **Rôle** : Racine de confiance, signe le certificat de la sous-CA.
- **Complexité** : O(k^3) (~10^6 opérations pour RSA 2048).
- **Coût** : ~1-5 ms.
- **Mémoire** : ~10 Ko (clé + certificat PEM).

## 2. Clé de la Sous-CA (SA Niveau 1)
- **Type** : RSA 2048 bits
- **Génération** : Non déterministe
- **Rôle** : Signe les certificats des utilisateurs pour mTLS.
- **Complexité** : O(k^3) (génération + signature RSA).
- **Coût** : ~2-10 ms (inclut la récupération de la CA racine).
- **Mémoire** : ~10 Ko.

## 3. Clé des utilisateurs (SA Niveau 2 - Authentification)
- **Type** : RSA 2048 bits
- **Génération** : Non déterministe
- **Rôle** : Authentification mTLS avec Keycloak.
- **Complexité** : O(k^3) (génération + signature RSA).
- **Coût** : ~2-10 ms (inclut la récupération de la sous-CA).
- **Mémoire** : ~10 Ko.

## 4. Clé pour les droits (SA Niveau 2 - Autorisations)
- **Type** : Ed25519
- **Génération** : Déterministe
  - **Méthode** : Dérivée via HMAC-Sha512 avec le sel `"rights"`, basée sur un index utilisateur (ex. : `m/<index>/0`).
  - **Implémentation** : `SigningKey::from_bytes`.
- **Rôle** : Signe les autorisations (`shared_with`).
- **Complexité** : O(1).
- **Coût** : <1 ms.
- **Mémoire** : ~64 octets.

## 5. Clé des passkeys (SA Niveau 3 - WebAuthn)
- **Type** : Ed25519
- **Génération** : Déterministe
  - **Méthode** : Dérivée via HMAC-Sha512 avec un hash du service (ex. : `m/<index>/<hash(service)>`).
  - **Implémentation** : `SigningKey::from_bytes`.
- **Rôle** : Signe les challenges WebAuthn.
- **Complexité** : O(1).
- **Coût** : <1 ms.
- **Mémoire** : ~64 octets.

## Tableau récapitulatif

| Clé                    | Type       | Génération      | Complexité | Coût CPU       | Mémoire     |
|------------------------|------------|-----------------|------------|----------------|-------------|
| CA Racine              | RSA 2048   | Non Déterministe| O(k^3)     | ~1-5 ms        | ~10 Ko      |
| Sous-CA                | RSA 2048   | Non Déterministe| O(k^3)     | ~2-10 ms       | ~10 Ko      |
| Certificat User        | RSA 2048   | Non Déterministe| O(k^3)     | ~2-10 ms       | ~10 Ko      |
| Droits (m/42/0)        | Ed25519    | Déterministe    | O(1)       | <1 ms          | ~64 octets  |
| Passkeys (m/42/<hash>) | Ed25519    | Déterministe    | O(1)       | <1 ms          | ~64 octets  |
| AES (optionnel)        | AES-256    | Déterministe    | O(1)       | <0.1 ms        | 32 octets   |

- **k** : Taille de la clé RSA (2048 bits).
- **Coût CPU** : Estimé sur un CPU moderne (ex. : Intel i7, ~3 GHz).
- **Mémoire** : Taille approximative en mémoire vive.

## Observations
- **RSA (CA et Users)** : Le coût le plus élevé (O(k^3)) vient de la génération et signature RSA, mais reste acceptable (<10 ms par récupération).
- **Ed25519 (Droits et Passkeys)** : Très rapide (O(1), <1 ms), idéal pour les opérations fréquentes comme les signatures WebAuthn.
- **Déterministe vs Classique** : Les clés déterministes (CA, droits, passkeys) sont recalculables sans stockage, tandis que les clés RSA utilisateurs classiques nécessitent une génération à chaque fois (mais cela n’impacte pas la sécurité grâce à la signature par la sous-CA).


## Conclusion
La récupération des clés est efficace :
- Les clés RSA (CA et utilisateurs) ont un coût modéré (~10 ms max), acceptable pour des opérations d’authentification peu fréquentes.
- Les clés Ed25519 (droits et passkeys) sont quasi instantanées (<1 ms), parfaites pour les passkeys WebAuthn.
- La seed comme source unique élimine le besoin de stockage, réduisant les risques d’exposition.

---

## Schéma avec niveaux SA

```mermaid
graph TD
    A[**Seed Principale**] --> B[**SA Niveau 0**<br>CA Racine RSA 2048 Déterministe<br>**Méthode**: HMAC-Sha512_root_ca<br>**Rôle**: Racine de confiance]
    B --> C[**SA Niveau 1**<br>Sous-CA RSA 2048 Déterministe<br>**Méthode**: HMAC-Sha512_sub_ca<br>**Rôle**: Signe certificats utilisateurs]

    C --> D1[**SA Niveau 2**<br>Certificat User m/42<br>**Rôle**: Authentification mTLS]
    C --> D2[**SA Niveau 2**<br>Certificat User m/43<br>**Rôle**: Authentification mTLS]

    A --> Z1[User m/42<br>**Rôle**: Dérivation par utilisateur]
    A --> Z2[User m/43<br>**Rôle**: Dérivation par utilisateur]

    Z1 --> E1[**SA Niveau 2**<br>Droits m/42/0<br>Ed25519 Déterministe<br>**Méthode**: HMAC-Sha512_rights<br>**Rôle**: Signatures shared_with]
    Z2 --> E2[**SA Niveau 2**<br>Droits m/43/0<br>Ed25519 Déterministe<br>**Méthode**: HMAC-Sha512_rights<br>**Rôle**: Signatures shared_with]

    Z1 --> F1[**SA Niveau 3**<br>Passkey m/42<br>Ed25519 Déterministe<br>**Méthode**: HMAC-Sha512_hash_google<br>**Rôle**: Challenges WebAuthn]
  
    Z2 --> F3[**SA Niveau 3**<br>Passkey m/43<br>Ed25519 Déterministe<br>**Méthode**: HMAC-Sha512_hash_google<br>**Rôle**: Challenges WebAuthn]

    D1 --> G1[mTLS Keycloak m/42]
    D2 --> G2[mTLS Keycloak m/43]
    E1 --> H1[Signatures shared_with m/42]
    E2 --> H2[Signatures shared_with m/43]
    F1 --> I1[Challenges WebAuthn m/42/google]
    F1 --> I2[Challenges WebAuthn m/42/amazon]
    F3 --> I3[Challenges WebAuthn m/43/google]
    F3 --> I4[Challenges WebAuthn m/43/...]
```
## 1. Structure des rôles

### 1.1 Fondateurs
- **Configuration** : 
  - Nombre total (N) : 6.
  - Seuil pour actions critiques (K) : 4 (via schéma de Shamir).
  - Seeds : Générées selon BIP-39/44, stockées physiquement par les fondateur.
  - Certificats émis par Sous-CA-Fondateurs à l'initialisation.
- **Rôle** : 
  - Initialisent le système et contrôlent les opérations sensibles (réinitialisation, création d'adminsitrateurs).
- **Pourquoi ces choix** :
  - **6 fondateurs** : Nombre suffisant pour une équipe, tolérant la perte de membres.
  - **Seuil 4/6** : Majorité stricte (>50 %), sécurisée mais praticable.
  - **BIP-39/44** : Standard sécurisé (phrases mnémoniques), portable et hors ligne.

### 1.2 Administrateurs
- **Configuration** : 
  - Création : 2 fondateurs signent une demande, générée par Sous-CA-Admin via le VSM.
  - Rôle spécial : 2 administrateurs peuvent récupérer des clés en cas d’absence définitive d’un utilisateur.
- **Pourquoi ces choix** :
  - **2 dondateurs** : Contrôle multi-parties simple et efficace.
  - **Récupération par 2 adminstrateurs** : Double validation pour une action rare mais essentielle (départ de l'organisation, ...).

### 1.3 Utilisateurs
- **Configuration** : 
  - Certificats émis par Sous-CA-User.
  - Enrôlement via pré-autorisation (2 administrateurs) et MTLS.
  - Estimation : ~1000 utilisateurs.
- **Enrôlement d’un utilisateur** :
  1. **Pré-autorisation** : 
     - Deux administrateurs signent une autorisation préalable avec leurs certificats (Sous-CA-Admin).
     - Contenu : Identifiant unique de l’utilisateur, données  pré remplis pour un utilisateur (suite à une demande de ce dernier, process de demande fonctionnel lié à l'organisation non géré par notre solution, seul l'auth prealable est a faire), durée courte (ex. 48h), champ pour la clé publique, personne autorisée a enroler l'utilisateur.
  2. **Déplacement** : 
     - La personne autorisé à enroler l'utilisateur (agent d'enrolement) se déplace chez l’utilisateur avec l’autorisation.
     - L’utilisateur génère une paire de clés (publique/privée) sur son dispositif.
  3. **Connexion sécurisée** : 
     - L'agent d'enrolement utilise son certificat pour se connecter en MTLS au VSM.
     - Soumet l’autorisation complétée avec la clé publique, elle est resigné par l'agent.
  4. **Certification** : 
     - Le VSM vérifie les 2 signatures d'admin et celle de l'agent d'enrollement (RA Agent, Registration Authority Agent), signe le certificat, et le renvoie.
- **Pourquoi ces choix** :
  - **Sous-CA-User** : Séparation des privilèges.
  - **Pré-autorisation + MTLS** : Sécurité (2 administrateurs) et praticité (un déplacement d'un user désigné).
  - **1000 utilisateurs** : Échelle adaptée à une gestion centralisée.
  - **Enrôlement** : Double validation et présence physique garantissent l’identité, MTLS sécurise la transmission.

---

## 2. Hiérarchie des certificats

### 2.1 ROOT CA
- **Nature** : Clé asymétrique.
- **Stockage** : Chiffrée par une clé symétrique dérivée des seeds (Shamir 4/6).
- **Rôle** : Signe les sous-CA.
- **Pourquoi ces choix** :
  - **Asymétrique** : Norme pour une CA racine.
  - **Chiffrée avec Shamir** : Protection multi-parties (4/6).
  - **Signe les sous-CA** : Base d’une hiérarchie sécurisée.

### 2.2 Sous-CA
- **Structure** :
  - **Sous-CA-Fondateur** : Certificats des fondateurs.
  - **Sous-CA-Admin** : Certificats des adminsitrateurs.
  - **Sous-CA-User** : Certificats des utilisateurs.
- **Chiffrement** : Toutes chiffrées par une dérivation des seeds (Shamir 4/6).
- **Pourquoi ces choix** :
  - **Trois sous-CA** : Séparation des rôles pour limiter les risques.
  - **Chiffrement Shamir** : Cohérence et sécurité.

---

## 3. Fonctionnalités critiques

### 3.1 Signature WebAuthn
- **Mécanisme** :
  - Extension Chrome intercepte les challenges WebAuthn.
  - Utilisateur se connecte en MTLS au VSM, qui signe avec sa clé privée.
- **Pourquoi ce choix** :
  - **WebAuthn** : Standard moderne, compatible avec les services tiers.
  - **MTLS via VSM** : Centralisation sécurisée des signatures.

### 3.2 Partage et gestion des groupes
- **Création d’un groupe** :
  - Un utilisateur (ex. Alice) crée un groupe via MTLS avec le VSM.
  - **Règle** : Le créateur devient automatiquement manager du groupe.
  - **Contenu** :
    - Nom : "Équipe Amazon".
    - Managers : Alice (par défaut), autres managers ajoutés par la suite.
    - Clés : Ajoutées volontairement par leurs possesseurs.
    - Membres : Users ou managers ajoutés par les managers.
  - **Signature** : Alice + VSM.
- **Droits des managers** :
  - Tous les managers (initial ou ajoutés) ont les mêmes droits :
    - Ajouter des membres (users ou managers).
    - Supprimer des membres.
  - Processus : Demande signée par un manager, validée et signée par le VSM.
- **Ajout de clés** :
  - **Règle** : Seul le possesseur d’un credential (ex. Alice, Bob) peut l’ajouter à un groupe, membre ou non du groupe.
  - Processus : Connexion MTLS, demande signée, validée par le VSM.
- **Pourquoi ces choix** :
  - **Créateur = Manager** : Contrôle intuitif pour l’utilisateur.
  - **Managers égaux** : Collaboration simplifiée.
  - **Ajout volontaire des clés** : Respecte la propriété des credentials.
  - **Signature VSM** : Garantit l’intégrité et empêche les abus.

### 3.3 Récupération des clés
- **Mécanisme** :
  - 2 administrateurs signent une demande en MTLS pour transférer les clés d’un utilisateur absent (départ, décès).
  - VSM valide, signe, et met à jour le groupe (ex. transfère à un manager).
- **Pourquoi ce choix** :
  - **2 adminsitrateurs** : Sécurité (double validation) pour une action exceptionnelle.
  - **VSM** : Contrôle centralisé et traçable.

---

## 4. Architecture technique

### 4.1 Extension Chrome
- **Langages** :
  - **JavaScript** : Logique principale (WebAuthn, communication front/back).
  - **Rust (hôte natif)** : MTLS et signatures via Native Messaging.
- **Fonctionnement** :
  - Reçoit un jeton du back-end.
  - Signe via l’hôte natif et relaie au VSM en MTLS.
  - Renvoie l’autorisation signée au back-end.
- **Pourquoi ces choix** :
  - **JavaScript** : Natif pour Chrome.
  - **Rust + Native Messaging  ou WASM** : MTLS non natif dans Chrome.
  - **Hôte natif** : Solution robuste pour la crypto. 

### 4.2 Front/Back
- **Front-end** : Interface pour gérer groupes/partages.
- **Back-end** : API REST + base pour métadonnées et stockage des autorisations user/groupe signé par VSM.
- **Keycloak** : SSO et gestion des rôles.
- **Pourquoi ces choix** :
  - **Front/Back** : Sépare la gestion administrative du VSM.
  - **Keycloak** : Scalable pour 1000+ utilisateurs.

### 4.3 VSM
- **Rôle** : Signatures, validations des autorisations/groupes.
- **Tables** : Certificats, groupes (avec managers, clés, membres), autorisations.
- **Accès** : MTLS uniquement via l’extension.
- **Pourquoi ce choix** :
  - **Centralisation** : Sécurité et cohérence.
  - **MTLS** : Authentification forte.

---

## 5. Flux d’exemple

### 5.1 Enrôlement d’un utilisateur
- **Scénario** : Enrôlement de Bob.
- **Processus** :
  1. **Pré-autorisation** :
     - 2 administrateurs signent une autorisation (ex. "Bob123", valide 48h).
     - Contenu : Identifiant "Bob123", champ pour clé publique.
  2. **Déplacement** :
     - Un agent d'enrollement (RA Agent) rencontre Bob, qui génère une paire de clés.
  3. **Connexion** :
     - Le RA Agent se connecte en MTLS au VSM, soumet l’autorisation + clé publique de Bob.
  4. **Certification** :
     - VSM vérifie les signatures, signe le certificat avec Sous-CA-User, renvoie à Bob.
- **Résultat** : Bob reçoit son certificat.

### 5.2 Ajout d’un partage
1. **Front-end** : Alice crée "Équipe Amazon".
2. **Back-end** : Jeton → Extension.
 
```
{"request_id": "12345", "group": "Équipe Amazon"}
```

3. **Extension (JS)** :

```javascript
chrome.runtime.sendNativeMessage("com.vsm.nativehost", { action: "sign", token: jeton });
```

4. Hôte natif (Rust) : Signe, MTLS au VSM.

VSM : Signe l’autorisation (Alice comme manager), renvoie.

```
{
  "group": "Équipe Amazon",
  "managers": ["Alice_cert"],
  "keys": [],
  "members": [],
  "signature_alice": "...",
  "signature_vsm": "..."
}
```

5. Back-end : Stocke et confirme.

### 5.3 Ajout d’une clé par Bob

* Bob via front-end : "Ajouter passkey AWS à Équipe Amazon".
* Extension → VSM : Demande signée, VSM met à jour le groupe.

### 5.4 Ajout d’un membre par Alice

* Alice via front-end : "Ajouter Charlie".
* Extension → VSM : Demande signée, VSM ajoute Charlie comme membre.



# WebAuthn/CTAP2 : VSM, je veux du déterministe et pourquoi c'est possible !

## Exception

La PKI est exclue de ce document, elles seront générées puis sauvegardé es chiffrées au sein du VSM. Elles seront exportables dans un coffre dont seul le VSM détiendra la clé.

## WebAuthn/CTAP2 : Algorithmes couramment utilisés

1. Ed25519 (ECDSA sur Edwards25519)

Signature numérique basée sur courbe elliptique (ECC).

* Clé publique : 32 octets.
* Signature : 64 octets.
* Sécurité : 128 bits (équivalent à RSA 3072 bits).
* Avantages : Rapide, compact, sécurisé, et nativement pris en charge par CTAP2.
* Identifiant COSE : -8 (dans le registre COSE - Cryptographic Object Signing and Encryption).

2. ECDSA (Elliptic Curve Digital Signature Algorithm)

Signature numérique la plus courante dans WebAuthn, basée sur courbes elliptiques NIST.

* Courbes utilisées : P-256 (secp256r1) Son utilisation est très répandu dans WebAuthn pour les signatures d’attestation et d’assertion.
* Clé publique : 65 octets (non compressée) ou 33 octets (compressée).
* Sécurité : 128 bits.
* Identifiant COSE : -7.

Autres courbes utilisées : P-384 (secp384r1) et P-521 (secp521r1), moins fréquentes, mais supportées. L'utilisation est standard dans WebAuthn/CTAP2, particulièrement pour la compatibilité avec les anciens systèmes.

3. RSA (avec PKCS#1 v1.5 ou PSS)

Signature numérique basée sur factorisation. Supporté dans WebAuthn/CTAP2 pour les systèmes legacy ou les infrastructures PKI traditionnelles.



## Compatibilité WebAuthn sans RSA

WebAuthn supporte plusieurs algorithmes de signature (via le registre COSE), et **RSA n’est pas obligatoire**. 

Les algorithmes basés sur les courbes elliptiques (ECC), comme Ed25519 et ECDSA (P-256), sont nativement pris en charge et largement acceptés par les services WebAuthn modernes (navigateurs, authentificateurs, serveurs FIDO). En évitant RSA, on va se  concentrer sur ces algorithmes ECC, qui sont aussi plus adaptés au **déterminisme**.

Algorithme retenu :
* Ed25519 : Identifiant COSE : -8.
* ECDSA P-256 (ES256) : Identifiant COSE : -7.

## Déterminisme avec Ed25519 ou ECDSA

Pour être déterministe (générer les mêmes clés à partir d’une seed pour chaque utilisateur), on va utiliser une dérivation hiérarchique comme BIP-32, qui est conçue pour les algorithmes ECC (comme Ed25519 et ECDSA). 

Avec BIP-32, on dérive une clé privée Ed25519 (32 octets) à partir d’une seed via un chemin comme m/42'/0'/0'/i. La clé publique (32 octets) est calculée à partir de la clé privée de manière déterministe. Chaque utilisateur a une paire de clés unique et reproductible, compatible avec WebAuthn (COSE -8).

Sinon pour ECDSA P-256 également compatible avec BIP-32. On dérive une clé privée P-256 (32 octets) à partir de la seed, et la clé publique (33 ou 65 octets) suit. C'est compatible WebAuthn (COSE -7), avec une adoption universelle.


Dans les deux cas, l’entropie de la seed (256 bits avec BIP-39 24 mots) est suffisante pour des millions d’utilisateurs sans collision, et la dérivation reste déterministe. **Notre seed depend de shamir 6/4, je dois verifier mais en principe on aura encore plus d'entropie.**

**Pré-requis :** Éviter RSA et rester compatible

RSA peut être évité car :
* Il n’est pas requis par WebAuthn (optionnel, COSE -257, -37, etc.).
* Les services WebAuthn modernes préfèrent ECC pour sa rapidité et sa légèreté.
* Les authentificateurs FIDO2/CTAP2 supportent tous Ed25519 ou ECDSA P-256, même les plus anciens.


**Stratégie pour VSM**
Pour être déterministe et compatible avec tous les services WebAuthn sans RSA :
Choix de l’algorithme :
* Ed25519 (recommandé), 
* ECDSA P-256 (compatibilité avec les anciens systèmes, option de secours).




## Dérivation

### Calcul de la capacité

Nombre total de clés nécessaires :
1000 utilisateurs × 100 clés par utilisateur = 100 000 clés au minimum.

Si on prend "1000+" comme 10 000 utilisateurs (pour être large), ça fait 1 000 000 de clés.

Capacité de BIP-32 avec un index 32 bits :
Chaque niveau de dérivation (ex. : i dans m/42'/0'/0'/i) peut générer 2³¹-1 clés (2 147 483 647 clés).

Avec 1 seul chemin de base (m/42'/0'/0'/i), on a donc 2,14 milliards de clés possibles, bien plus que les 1 million nécessaires pour 10 000 utilisateurs avec 100 clés chacun.

Entropie initiale :
Les 256 bits de la seed offrent 2²⁵⁶ combinaisons possibles pour la master key.

Chaque clé dérivée via BIP-32 (avec HMAC-SHA512) **hérite de cette entropie initial**e**, mais l’unicité dépend de l’index i. Tant que les index sont uniques, pas de collision.

### Structurer la dérivation

Pour gérer 100 clés par utilisateur de manière claire et déterministe, on utilise une hiérarchie BIP-32 adaptée :

Chemin proposé : **m/42'/0'/u'/k'**

- m : Master key.

- 42' : Purpose (WebAuthn/VSM).

- 0' : Instance ou compte VSM.

- u' : Index de l’utilisateur (0 à 2³¹-1, soit 2,14 milliards d’utilisateurs).

- k' : Index de la clé pour cet utilisateur (0 à 99 pour 100 clés, ou plus si besoin).



A FAIRE : 

Préciser Shamir 6/4 : Je pense qu’il augmente l’entropie (ex. : 384 bits au lieu de 256).

# Virtual Security Module (VSM) : Gestion sécurisée des clés et passkeys WebAuthn

## Partie 1 : Idée générale

Le **Virtual Security Module (VSM)** est une solution sécurisée conçue pour la gestion des clés cryptographiques et l’intégration avec **WebAuthn** dans un environnement de **confidential computing**. Son objectif est de garantir que les clés sensibles ne quittent jamais un espace sécurisé, tout en offrant une authentification forte et une gestion flexible des **passkeys** pour les utilisateurs et les services tiers (ex. : Google, Amazon). Le VSM s’appuie sur une architecture hiérarchique déterministe (HD) pour dériver des clés adaptées à différents usages : authentification, gestion des droits, et signatures WebAuthn.

### Fonctionnalités principales

- **Génération sécurisée** : Une seed phrase unique initialise une **Signing Authority (SA) principale**, à partir de laquelle toutes les clés sont dérivées.
- **Authentification** : Intégration avec **Keycloak** via **mTLS** pour valider les utilisateurs.
- **Passkeys WebAuthn** : Support d’**ECDSA P-256** et **Ed25519** pour les authentifications avec des services tiers.
- **Partage sécurisé** : Les utilisateurs peuvent partager leurs passkeys avec d’autres utilisateurs ou groupes via des autorisations signées.
- **Confidentialité** : Exécution dans un **Confidential Container** pour protéger les secrets contre les attaques physiques ou logicielles.

### Principes fondamentaux

- Les clés privées ne quittent jamais le VSM.
- Toutes les opérations cryptographiques (signatures, génération de clés) sont effectuées à l’intérieur du module.
- Une politique **Zero Trust** est appliquée : même un administrateur root ne peut pas extraire les clés.

---

## Partie 2 : Description technique

Le VSM repose sur une architecture hiérarchique basée sur une **seed phrase initiale** et une dérivation déterministe utilisant **HMAC-Sha512**. Voici une vue d’ensemble technique :

### Composants

1. **SA Principale** : Générée lors de l’initialisation avec une seed phrase **BIP-39 (24 mots)**. Sert de racine pour toutes les dérivations et agit comme autorité de certification (CA).
2. **Sous-SA Niveau 1 (Authentification)** : Clés **RSA** dérivées pour chaque utilisateur (ex. : `m/42` pour "user42"), utilisées pour **mTLS** avec Keycloak et la génération d’un certificat **X.509**.
3. **Sous-SA Niveau 2 (Droits)** : Clés **Ed25519** (ex. : `m/42/0`) pour signer les autorisations d’usage personnel ou de partage.
4. **Sous-SA Niveau 3 (Passkeys)** : Clés **Ed25519** ou **ECDSA P-256** dérivées pour chaque service (ex. : `m/42/<hash("google")>`), utilisées pour les passkeys WebAuthn.

### Flux de base

1. **Initialisation** :
   - Une seed phrase est générée ou fournie via un endpoint unique `/initialize`.
   - La SA principale est créée, suivie des sous-SA pour chaque utilisateur.
2. **Authentification** :
   - L’extension navigateur utilise la sous-SA niveau 1 (RSA) pour mTLS avec Keycloak, qui émet un **JWT**.
3. **Passkeys** :
   - L’extension relaie les challenges WebAuthn au VSM, qui dérive et signe avec la clé appropriée (niveau 3).
   - Les données publiques (`credential_id`, `service`) sont stockées en clair dans une base frontend.
4. **Partage** :
   - Le propriétaire signe une autorisation `{ credential_id, shared_with, service }` avec la sous-SA niveau 2.
   - Le VSM vérifie la signature et l’identité du demandeur avant de signer un challenge.

### Technologies

- **Rust** : Langage principal avec les crates `bip39`, `ed25519-dalek`, `rsa`, `p256`, `sha2`, `hmac`, `rcgen`.
- **Confidential Container** : Exécution dans un environnement sécurisé (ex. : **SGX**, **Nitro Enclaves**).
- **WebAuthn** : Compatible **ECDSA P-256** et **Ed25519**.

---

## Partie 3 : Document technique détaillé

### Étape 1 : Concept initial (Génération de clés)

- **Objectif** : Créer un module sécurisé pour générer et stocker des clés cryptographiques.
- **Mécanisme** :
  - Génération d’une seed phrase **BIP-39 (24 mots)** via un endpoint unique `/initialize`.
  - Dérivation initiale avec **BIP-44** pour des clés **Ed25519** et **AES-256**.
  - Stockage sécurisé dans une enclave avec mémoire protégée.
- **Résultat** :
  - Une seed phrase unique initialise le VSM.
  - Les clés ne quittent jamais l’enclave ; les opérations cryptographiques sont internes.

### Étape 2 : Signing Authority (SA) et sous-SA

- **Évolution** :
  - Transformation du VSM en une **SA principale** avec une seed phrase racine.
  - Introduction des **sous-SA** pour chaque utilisateur (ex. : `m/42` pour "user42").
- **Détails** :
  - SA principale : Certificat **X.509 auto-signé**, clés **Ed25519** ou **RSA**.
  - Sous-SA : Certificats signés par la SA principale, dérivés via **HMAC-Sha512**.
- **Intégration Keycloak** :
  - Initialement, une seule sous-SA (`m/0`) pour tous les utilisateurs → Point critique.
  - Nouvelle approche : Une sous-SA par utilisateur, validée par Keycloak via le certificat racine.

### Étape 3 : Ajout des passkeys WebAuthn

- **Contexte** :
  - Besoin de supporter des passkeys spécifiques à chaque service (ex. : Google, Amazon).
  - Extension navigateur comme proxy pour WebAuthn.
- **Première proposition** :
  - Clés WebAuthn stockées dans l’extension → Sécurité réduite.
- **Ajustement** :
  - Clés privées centralisées dans le VSM. (possible mais pas retenu)
  - Dérivation HD : `m/42/<hash("google")>` pour chaque passkey.
  - Données publiques (`credential_id`, `service`) stockées en clair dans une base frontend.

### Étape 4 : Partage sécurisé

- **Demande** : Permettre à "user42" de partager `passkey-google` avec "user43" ou un groupe.
- **Solution initiale** :
  - Table `shared_webauthn` dans le frontend : `{ owner_unique_id, credential_id, shared_with, service }`.
  - VSM fait confiance au frontend → Risque si base compromise.
- **Amélioration** :
  - "User42" signe `{ credential_id, shared_with, service }` avec sa clé privée **Ed25519** via le VSM.
  - VSM vérifie la signature avant de signer un challenge.

### Étape 5 : Structure hiérarchique à trois niveaux

- **Structure finale** :
  - **Niveau 1 (Auth)** : RSA, chemin `m/42`, certificat pour mTLS avec Keycloak.
  - **Niveau 2 (Rights)** : Ed25519, chemin `m/42/0`, signature des droits (`shared_with` perso ou partagé).
  - **Niveau 3 (Passkeys)** : Ed25519/ECDSA P-256, chemin `m/42/<hash(service)>`, clés WebAuthn.
- **Détails** :
  - RSA pour compatibilité mTLS (2048 bits).
  - Ed25519 pour signatures rapides des droits.
  - Ed25519 ou ECDSA P-256 pour WebAuthn, selon les exigences du service.

### Étape 6 : Sécurité et Confidential Container

- **Analyse de sécurité** :
  - Dérivation HD : **HMAC-Sha512** garantit que les clés privées ne sont pas déductibles des clés publiques sans la seed principale.
  - Risque : Fuite de la seed principale → Tout est compromis, mais elle reste dans le VSM.
- **Confidential Container** :
  - Exécution dans un environnement sécurisé (ex. : **Intel SGX**, **AWS Nitro**).
  - Protection contre les attaques mémoire ou les administrateurs malveillants.

### Étape 7 : Gestion des droits et optimisation

- **Signature systématique** :
  - "User42" signe toutes les entrées `shared_webauthn`, même pour usage personnel (`shared_with: "a1b2c3d4e5f6..."`).
  - Si certificat `m/42` change → Resigner tout avec `m/42'`.
- **Optimisation proposée** :
  - Jeton d’accès signé unique par sous-SA : `{ unique_id, valid_until }`.
  - Vérification croisée : `shared_with` doit correspondre au JWT du demandeur.
  - Réduit les resignatures en cas de changement de certificat.

### Flux finalisé

1. **Initialisation** :
   - `/initialize` → Seed phrase → SA principale.
   - Dérivation `m/42` (RSA), `m/42/0` (Ed25519), `m/42/<hash(service)>` (passkeys).
2. **Authentification** :
   - Extension → mTLS avec `m/42` → Keycloak → JWT.
3. **Passkey** :
   - Challenge WebAuthn → Extension → VSM signe avec `m/42/<hash(service)>`.
4. **Partage** :
   - "User42" signe via `m/42/0` : `{ credential_id, shared_with, service }`.
   - "User43" envoie JWT + signature → VSM vérifie et signe.

### Exemple

- **"User42"** :
  - Niveau 1 : `m/42` → RSA, `unique_id: "a1b2c3d4e5f6..."`.
  - Niveau 2 : `m/42/0` → Ed25519, signe `{ "credential_id": "550e8400...", "shared_with": "a1b2c3d4e5f6...", "service": "google" }`.
  - Niveau 3 : `m/42/<hash("google")>` → ECDSA P-256, signe challenge.
- **Partage avec "user43"** :
  - Signe `{ "shared_with": "b5c6d7e8f9..." }`.
  - "User43" (JWT `m/43`) → VSM vérifie signature et identité.

---

## Conclusion

Le VSM offre une solution robuste et sécurisée pour la gestion des clés et des passkeys WebAuthn, avec :

- Une hiérarchie claire : Authentification (RSA), Droits (Ed25519), Passkeys (Ed25519/ECDSA).
- Une sécurité maximale : Clés privées dans le VSM, protégées par un **Confidential Container**.
- Une flexibilité : Partage sécurisé et régénération partielle des certificats.
# Gestion des certificats dans le cadre du **Virtual Security Module (VSM)

Gestion des certificats dans le cadre du **Virtual Security Module (VSM)**, avec une **Signing Authority (SA) principale auto-signée**, une **sous-CA pour le VSM**, et des **certificats utilisateurs finaux**. 

## Contexte et besoins


- La signature d’un partage de clé (même uniquement pour soi, comme `m/42/0`) est effectuée dans le VSM, donc cette clé reste valable et ne nécessite pas de resignature, car elle ne change pas. Cependant, un mécanisme de régénération doit être prévu.
- La SA principale dispose d’un certificat auto-signé qu’il faut conserver.
- Une sous-CA pour le VSM doit être créée, signée par la SA principale, et transmise à Keycloak via un certificat.
- Les utilisateurs doivent avoir des certificats finaux signés par cette sous-CA.
- En cas de compromission de la sous-CA, il doit être possible de la régénérer sans perdre la SA principale (et donc le VSM).
- De même, il faut pouvoir régénérer un certificat utilisateur si nécessaire.

L’objectif est donc de proposer une structure de certification sécurisée et flexible, permettant de gérer les compromissions sans affecter la racine de confiance.

## Structure de certification proposée

### 1. SA Principale (CA Racine)

- **Type** : Certificat auto-signé.
- **Clé** : RSA (standard pour une CA racine).
- **Rôle** : Sert de racine de confiance pour tout le système. Elle signe la sous-CA du VSM.
- **Conservation** : La clé privée de la SA principale doit être stockée de manière ultra-sécurisée dans le VSM et ne jamais être exposée.
- **Avantage** : En cas de compromission de la sous-CA, la SA principale reste intacte, ce qui protège le VSM dans son ensemble.

### 2. Sous-CA pour le VSM

- **Type** : Certificat signé par la SA principale.
- **Clé** : RSA (compatible avec Keycloak et mTLS).
- **Rôle** : Sert à signer les certificats des utilisateurs finaux.
- **Transmission** : Le certificat de la sous-CA est transmis à Keycloak, qui l’utilise pour valider les certificats utilisateurs.
- **Régénération** : Si la sous-CA est compromise, une nouvelle sous-CA peut être générée et signée par la SA principale. Tous les certificats utilisateurs devront alors être régénérés et resignés par cette nouvelle sous-CA.

### 3. Certificats des utilisateurs

- **Type** : Certificats signés par la sous-CA du VSM.
- **Clé** : RSA (pour l’authentification mTLS avec Keycloak).
- **Rôle** : Permet aux utilisateurs de s’authentifier auprès de Keycloak via mTLS.
- **Régénération** : En cas de compromission d’un certificat utilisateur, il peut être régénéré individuellement par la sous-CA actuelle, sans affecter les autres utilisateurs ni la sous-CA.

## Flux de fonctionnement

### Initialisation :

1. Génération de la SA principale avec un certificat auto-signé dans le VSM.
2. Génération de la sous-CA pour le VSM, signée par la SA principale.
3. Transmission du certificat de la sous-CA à Keycloak.

### Ajout d’un utilisateur :

1. Génération d’un certificat utilisateur (RSA) dans le VSM.
2. Signature de ce certificat par la sous-CA du VSM.
3. Transmission du certificat signé à l’utilisateur (par exemple, via une extension).

### Authentification :

1. L’utilisateur utilise son certificat pour s’authentifier auprès de Keycloak via mTLS.
2. Keycloak valide le certificat en vérifiant la chaîne de confiance jusqu’à la sous-CA (qu’il connaît).

## Gestion des compromissions

### Compromission de la sous-CA

**Actions :**

1. Générer une nouvelle sous-CA dans le VSM, signée par la SA principale.
2. Régénérer tous les certificats utilisateurs avec la nouvelle sous-CA.
3. Mettre à jour Keycloak avec le nouveau certificat de la sous-CA.

**Impact :** Tous les utilisateurs doivent recevoir de nouveaux certificats, mais la SA principale reste intacte, préservant ainsi le VSM.

### Compromission d’un certificat utilisateur

**Actions :**

1. Régénérer un nouveau certificat pour l’utilisateur concerné, signé par la sous-CA actuelle.
2. Révoquer l’ancien certificat (via CRL ou OCSP si implémenté).

**Impact :** Seul l’utilisateur compromis est affecté, les autres certificats et la sous-CA restent valides.

## Lien avec `m/42/0`

La dérivation `m/42/0` (liée à une seed principale via HMAC-Sha512) reste valable pour les signatures effectuées dans le VSM, car elle ne dépend pas directement de la chaîne de certification X.509.

Cependant, la structure proposée (SA principale → sous-CA → certificats utilisateurs) s’intègre bien avec cette logique, car elle permet de gérer les certificats mTLS indépendamment des clés dérivées pour d’autres usages (comme les autorisations ou passkeys).

## Avantages de cette approche

- **Sécurité** : La SA principale est isolée et rarement utilisée, réduisant les risques de compromission.
- **Flexibilité** : La régénération de la sous-CA ou d’un certificat utilisateur est possible sans affecter l’ensemble du système.
- **Compatibilité** : La sous-CA est transmise à Keycloak, qui peut valider les certificats utilisateurs via mTLS.

## Conclusion

Cette structure à trois niveaux répond à :

- La SA principale auto-signée est conservée comme racine de confiance.
- Une sous-CA pour le VSM est créée et transmise à Keycloak.
- Les certificats utilisateurs sont signés par la sous-CA, avec des mécanismes de régénération prévus pour la sous-CA ou les certificats individuels en cas de compromission.

Cela garantit que le VSM reste sécurisé même en cas de problème avec la sous-CA, tout en permettant une gestion efficace des certificats utilisateurs.
# Supprimer/Revoquer un utilisateur dans le système

Pour un utilisateur dans le système, il est nécessaire de retirer son accès aux ressources sécurisées en invalidant son certificat d'authentification et en supprimant ses autorisations d'accès aux passkeys. Voici les étapes détaillées pour accomplir cela de manière sécurisée et efficace :

---

## Étapes pour supprimer un utilisateur

### 1. Révocation du certificat utilisateur

- **Objectif** : Empêcher l'utilisateur de s'authentifier via **mTLS** auprès de **Keycloak**.
- **Comment faire** :
  - Invalider le certificat de l'utilisateur en utilisant une **liste de révocation de certificats (CRL)** ou un **protocole de vérification en ligne (OCSP)**.
  - Configurer Keycloak pour vérifier la validité des certificats lors de l'authentification en consultant la CRL ou un répondeur OCSP.
- **Résultat** : L'utilisateur ne pourra plus obtenir de jeton **JWT** valide, bloquant ainsi son accès aux services sécurisés.

---

### 2. Suppression des droits dans la base de données frontend

- **Objectif** : Retirer les autorisations d'accès de l'utilisateur aux passkeys, qu'elles soient personnelles ou partagées.
- **Comment faire** :
  - Supprimer toutes les entrées dans la table `shared_webauthn` où la colonne `shared_with` correspond à l'identifiant unique de l'utilisateur révoqué (par exemple, `shared_with = "unique_id_utilisateur_révoqué"`).
- **Résultat** : L'utilisateur ne pourra plus accéder aux passkeys qui lui ont été partagées.

---

### 3. Mise à jour des autorisations dans le VSM

- **Objectif** : S'assurer que les autorisations gérées par le **VSM (Vault Secrets Manager)** ne permettent plus à l'utilisateur d'agir.
- **Comment faire** :
  - En général, la suppression des entrées dans `shared_webauthn` suffit, car les autorisations sont vérifiées à chaque demande.
  - Si des autorisations spécifiques (comme des jetons signés) sont stockées dans le VSM, elles doivent être invalidées ou supprimées.
- **Résultat** : Toute tentative d'utilisation d'une ancienne autorisation par l'utilisateur échouera.

---

### 4. Notification aux services tiers (si nécessaire)

- **Objectif** : Informer les services externes (par exemple, Google, Amazon) de la révocation de l'utilisateur.
- **Comment faire** :
  - Si des passkeys sont liées à des comptes tiers, révoquer ou dissocier ces passkeys via les API ou les interfaces des services concernés.
- **Résultat** : L'utilisateur ne pourra plus utiliser les passkeys pour s'authentifier auprès de ces services.

---

### 5. Audit et journalisation

- **Objectif** : Garder une trace des actions effectuées pour des raisons de sécurité et de conformité.
- **Comment faire** :
  - Enregistrer toutes les étapes (révocation du certificat, suppression des droits, etc.) dans des journaux sécurisés.
- **Résultat** : Une piste d'audit est disponible pour vérification ou en cas d'incident.

---

## Considérations supplémentaires

- **Passkeys personnelles** : Si l'utilisateur révoqué est le propriétaire de certaines passkeys (par exemple, `owner_unique_id = "unique_id_utilisateur_révoqué"`), décidez si ces passkeys doivent être supprimées ou réassignées selon les règles de votre organisation.
- **Groupes** : Si l'utilisateur appartient à des groupes ayant accès à des passkeys, retirez-le de ces groupes ou supprimez les autorisations associées.

---

## Conclusion

Pour rejeter un utilisateur, il faut :

1. Révoquer son certificat pour empêcher l'authentification.
2. Supprimer ses autorisations d'accès aux passkeys dans la base de données.
3. Informer, si besoin, les services tiers et tenir un journal des actions.

Ces mesures garantissent que l'utilisateur révoqué ne peut plus accéder aux ressources sécurisées ni s'authentifier dans le système.# Garantir qu’un administrateur n’a pas ajouté un utilisateur non autorisé dans `teamA_member`

Dans le contexte de **Shared WebAuthn** avec un groupe comme `teamA`, il est crucial de s’assurer qu’un administrateur ne puisse pas ajouter un utilisateur non autorisé à la table `teamA_member`. Voici une solution complète avec plusieurs mécanismes de sécurité pour résoudre ce problème :

---

## 1. Signature des autorisations
Pour empêcher des ajouts frauduleux, chaque ajout d’un utilisateur à `teamA_member` doit être sécurisé par une **signature cryptographique** provenant d’une autorité de confiance, comme un **Vault Secrets Manager (VSM)**.

- **Comment ça marche ?**
  - Quand un utilisateur est ajouté à `teamA`, le VSM génère une signature avec une clé privée sécurisée. Cette signature inclut l’identifiant du groupe (`teamA`) et de l’utilisateur.
  - La signature est stockée dans la table `teamA_member` avec les données de l’utilisateur.

- **Pourquoi c’est efficace ?**
  - Un administrateur ne peut pas créer une signature valide sans accès à la clé privée du VSM. Tout ajout non signé ou mal signé sera détecté.

---

## 2. Vérification des signatures à l’accès
Chaque fois qu’un utilisateur demande un accès à une ressource partagée avec `teamA` (comme une passkey WebAuthn), le système vérifie la validité de la signature.

- **Comment ça marche ?**
  - Le système récupère la signature associée à l’utilisateur dans `teamA_member`.
  - Cette signature est validée avec la clé publique du VSM pour confirmer qu’elle est authentique.

- **Pourquoi c’est efficace ?**
  - Même si un administrateur ajoute un utilisateur manuellement à la table, l’absence d’une signature valide bloquera l’accès.

---

## 3. Journalisation et audit
Pour détecter toute tentative d’ajout non autorisé, toutes les modifications dans `teamA_member` doivent être enregistrées et surveillées.

- **Comment ça marche ?**
  - Un journal (log) enregistre chaque ajout, suppression ou modification dans la table, avec l’identité de l’auteur et un horodatage.
  - Des audits réguliers vérifient que seules des modifications légitimes ont eu lieu.

- **Pourquoi c’est efficace ?**
  - Cela permet de repérer rapidement une action suspecte et d’y répondre (par exemple, en révoquant un ajout non autorisé).

---

## 4. Contrôle d’accès basé sur les rôles (RBAC)
Limiter qui peut modifier la table `teamA_member` est une autre couche de protection.

- **Comment ça marche ?**
  - Seuls certains rôles spécifiques (comme le VSM ou des administrateurs approuvés) ont le droit d’écrire dans `teamA_member`.
  - Ces droits sont définis par des politiques strictes dans le système.

- **Pourquoi c’est efficace ?**
  - Un administrateur malveillant sans le rôle requis ne pourra pas modifier la table directement.

---

## 5. Validation des membres à l’utilisation
Avant d’accorder un accès, le système peut vérifier auprès d’une source sécurisée (comme le VSM) que l’utilisateur appartient bien à `teamA`.

- **Comment ça marche ?**
  - Lors d’une demande d’accès, le système consulte le VSM pour confirmer l’appartenance de l’utilisateur à `teamA`.
  - Le VSM peut soit maintenir une liste sécurisée des membres, soit valider les signatures existantes.

- **Pourquoi c’est efficace ?**
  - Si la table `teamA_member` est compromise, le VSM reste la source de vérité et peut refuser les accès non autorisés.

---

## Conclusion
Pour garantir qu’un administrateur n’ajoute pas un utilisateur non autorisé dans `teamA_member`, il faut combiner plusieurs mesures :
- **Signer chaque ajout** avec une clé privée sécurisée (via le VSM).
- **Vérifier les signatures** avant tout accès.
- **Journaliser et auditer** les modifications pour tracer les anomalies.
- **Restreindre les droits d’écriture** avec un RBAC.
- **Valider les membres** auprès d’une source de vérité lors de l’utilisation.

Avec ces mécanismes, même si un administrateur tente de contourner les règles, l’ajout sera soit impossible, soit détecté et invalidé. Cela protège l’intégrité de `teamA` et des ressources partagées comme les passkeys WebAuthn.dSeuils acceptables proposés
1. Génération des certificats utilisateur
Seuil : 2 administrateurs (CLU).

Justification : Vous avez explicitement indiqué que "2 admin pour un user est suffisant". Cela introduit un contrôle partagé, réduisant les risques d'abus tout en restant pratique.

2. Réinitialisation du VSM
Seuil suggéré : K concepteurs sur N, avec K > N/2.
Par exemple, si vous avez 5 concepteurs (N = 5), un seuil de K = 3 signifie qu'il faut au moins 3 concepteurs pour réinitialiser le VSM. Un seuil de K = 4 serait plus strict.

Justification : En utilisant un schéma de partage de secret (comme celui de Shamir, qui semble implicite dans votre système), un seuil supérieur à la moitié garantit qu'une majorité doit collaborer pour réinitialiser le VSM, équilibrant sécurité et accessibilité. Le choix exact dépend du nombre total de concepteurs (N) et du niveau de sécurité souhaité.

3. Création d'un nouvel administrateur
Seuil suggéré : M concepteurs sur N, avec M ≥ 2.
Idéalement, aligner M sur le seuil K de la réinitialisation (par exemple, M = K = 3 si N = 5) pour maintenir une cohérence dans la sécurité.

Justification : Créer un nouvel administrateur est une action sensible. Vous n’avez pas précisé de seuil exact, mais un minimum de 2 concepteurs semble raisonnable. Un seuil plus élevé (comme K) pourrait renforcer la sécurité.

# Shamir's Secret Sharing, SSS

"Key ceremony" où plusieurs seed phrases sont générées et combinées pour créer une seed initiale, avec un mécanisme de seuil (threshold) qui nécessite qu'un certain nombre de participants (par exemple 3 sur 4) soient présents pour reconstruire la seed initiale. Ce concept s'appuie sur des techniques cryptographiques bien établies, comme le **partage de secret de Shamir**.

### Fonctionnement général du système :

1. **Génération des seed phrases** :
   - Lors de la cérémonie, un système génère une seed initiale (la clé maîtresse). Cette seed est ensuite divisée en plusieurs parts (seed phrases) en utilisant un schéma de partage de secret comme celui de Shamir.
   - Par exemple, si vous voulez que 3 personnes sur 4 soient nécessaires pour reconstruire la seed, le système génère 4 seed phrases dérivées de la seed initiale, mais aucune d'entre elles ne contient la seed complète.

2. **Distribution des seed phrases** :
   - Chaque participant reçoit une seed phrase unique. Ces seed phrases sont sécurisées et distribuées de manière confidentielle.

3. **Reconstruction de la seed initiale** :
   - Pour reconstruire la seed initiale, un nombre prédéfini de participants (le seuil, par exemple 3) doivent fournir leurs seed phrases.
   - Le système utilise alors le schéma de partage de secret pour combiner les seed phrases et reconstruire la seed initiale. Si moins de 3 seed phrases sont fournies, la seed initiale ne peut pas être reconstruite.

4. **Sécurité** :
   - Le système garantit que la seed initiale ne peut pas être reconstruite sans le nombre requis de seed phrases.

### Exemple avec Shamir's Secret Sharing :

- Supposons que la seed initiale soit un nombre secret `S`.
- Le système génère un polynôme de degré `k-1` (où `k` est le seuil, par exemple 3) : `P(x) = S + a₁x + a₂x²`.
- Le système évalue ce polynôme en plusieurs points (par exemple 4 points) pour générer 4 parts : `(x₁, P(x₁))`, `(x₂, P(x₂))`, etc.
- Chaque participant reçoit une part `(xᵢ, P(xᵢ))`.
- Pour reconstruire `S`, il suffit de connaître `k` parts (par exemple 3) et d'utiliser l'interpolation polynomiale pour retrouver `S`.

### Avantages :

- **Sécurité renforcée** : La seed initiale n'est jamais stockée en un seul endroit.
- **Résilience** : La perte d'une ou plusieurs seed phrases (en dessous du seuil) ne compromet pas la seed initiale.
- **Collaboration nécessaire** : Plusieurs parties doivent collaborer pour avoir la seed initiale.

