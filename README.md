# openarchrust

Client Rust pour l'API [HAL](https://hal.science/) (Hyper Articles en Ligne) - Archives Ouvertes.

## Description

`openarchrust` est une bibliothèque Rust permettant d'interroger l'API de HAL, la plateforme française d'archives ouvertes pour les publications scientifiques.

## Installation

Ajoutez cette dépendance à votre `Cargo.toml` :

```toml
[dependencies]
openarchrust = "0.1.0"
```

## Utilisation

### Recherche basique

```rust
use openarchrust::HALClient;

fn main() {
    let client = HALClient::new();

    match client.basic_search("programmation") {
        Ok(results) => {
            println!("Nombre de résultats : {}", results.num_found());

            for doc in results.haldocs() {
                println!("ID: {} - Titre: {:?}",
                    doc.get_docid(),
                    doc.get_label_s()
                );
            }
        },
        Err(e) => eprintln!("Erreur: {}", e),
    }
}
```

## Structures principales

### `HALClient`

Client HTTP pour interroger l'API HAL.

- `new()` - Crée un nouveau client
- `basic_search(query: &str)` - Effectue une recherche simple

### `HALDocs`

Conteneur pour les résultats de recherche.

- `haldocs()` - Retourne la liste des documents
- `num_found()` - Nombre total de résultats
- `start()` - Index de départ

### `HALDoc`

Représente un document HAL.

- `get_docid()` - Identifiant du document
- `get_label_s()` - Titre/label du document
- `get_uri_s()` - URI du document

### `HALError`

Énumération des erreurs possibles :
- `GenericError` - Erreur générique
- `RequestError` - Erreur de requête HTTP
- `JsonError` - Erreur de parsing JSON

## Dépendances

- `reqwest` - Client HTTP
- `serde` / `serde_json` - Sérialisation/désérialisation JSON

## Licence

MIT
