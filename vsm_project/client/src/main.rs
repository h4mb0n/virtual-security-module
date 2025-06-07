use serde::{Deserialize, Serialize};
use reqwest::Error;

// Réutiliser ou redéfinir les structures de réponse du serveur
#[derive(Deserialize, Debug)]
struct StatusResponse {
    initialized: bool,
    status: String,
}

#[derive(Serialize)]
struct SignWebAuthnRequest<'a> {
    user_jwt: &'a str,
    credential_id: &'a str,
    service_hash: &'a str,
    challenge: &'a str,
}

#[derive(Deserialize, Debug)]
struct SignWebAuthnResponse {
    signature: String,
}

#[derive(Serialize)]
struct CreateGroupRequest<'a> {
     user_jwt: &'a str,
     group_name: &'a str,
}

#[derive(Deserialize, Debug)]
struct GroupResponse {
    group_id: String,
    group_name: String,
    managers: Vec<String>,
    members: Vec<String>,
    keys: Vec<String>,
    vsm_signature: String,
}


#[tokio::main]
async fn main() -> Result<(), Error> {
    // TODO: Configurer reqwest pour utiliser mTLS avec les certificats clients appropriés
    let client = reqwest::Client::builder()
         // .use_rustls_tls() // S'assurer que reqwest utilise rustls si le serveur utilise rustls
         // .identity(...) // Charger l'identité client (cert + clé privée) pour mTLS
         // .add_root_certificate(...) // Ajouter le certificat CA du serveur si auto-signé/privé
         .build()?;

    let base_url = "http://127.0.0.1:8080"; // Devrait être HTTPS avec mTLS en prod

    // --- Test 1: Get Status ---
    println!("--- Test GET /status ---");
    let status_resp = client.get(format!("{}/status", base_url))
        .send()
        .await?
        .json::<StatusResponse>()
        .await?;
    println!("Status Response: {:?}", status_resp);
    println!("------------------------\n");



    println!("--- Test GET /initialize ---");
    let status_resp = client.get(format!("{}/initialize", base_url))
        .send()
        .await?
        .json::<StatusResponse>()
        .await?;
    println!("Status Response: {:?}", status_resp);
    println!("------------------------\n");







    // --- Test 2: Sign WebAuthn (simulé) ---
    /*println!("--- Test POST /sign/webauthn ---");
    let sign_req = SignWebAuthnRequest {
        user_jwt: "fake.jwt.token", // JWT obtenu de Keycloak
        credential_id: "cred_12345",
        service_hash: "hash_of_google.com",
        challenge: "random_challenge_string",
    };
    match client.post(format!("{}/sign/webauthn", base_url))
        .json(&sign_req)
        .send()
        .await {
            Ok(resp) => {
                if resp.status().is_success() {
                     let sign_resp = resp.json::<SignWebAuthnResponse>().await?;
                     println!("Sign WebAuthn Response: {:?}", sign_resp);
                } else {
                    println!("Sign WebAuthn Error: Status {}", resp.status());
                    println!("Body: {}", resp.text().await?);
                }
            },
            Err(e) => println!("Sign WebAuthn Request Error: {}", e),
        }

    println!("------------------------\n");

     // --- Test 3: Create Group (simulé) ---
     println!("--- Test POST /groups ---");
     let group_req = CreateGroupRequest {
         user_jwt: "fake.jwt.token",
         group_name: "MonEquipeTest",
     };
     match client.post(format!("{}/groups", base_url))
         .json(&group_req)
         .send()
         .await {
             Ok(resp) => {
                 if resp.status().is_success() {
                     let group_resp = resp.json::<GroupResponse>().await?;
                     println!("Create Group Response: {:?}", group_resp);
                 } else {
                     println!("Create Group Error: Status {}", resp.status());
                     println!("Body: {}", resp.text().await?);
                 }
             },
             Err(e) => println!("Create Group Request Error: {}", e),
         }
     println!("------------------------\n");
*/

    // Ajouter d'autres tests ici (initialize, add_member, etc.)
    // Attention: /initialize ne devrait être appelé qu'une fois ou avec la bonne logique de récupération

    Ok(())
}