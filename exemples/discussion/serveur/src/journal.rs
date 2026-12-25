//! Où les données sont gardées. Chaque changement est une ligne de JSON ajoutée à la fin d'un journal :
//! au démarrage, le serveur relit le journal et retrouve tout.
//! Sans réglage, le journal est un fichier. Avec `DATABASE_URL`, c'est une table PostgreSQL.
use std::path::PathBuf;
use std::time::Duration;
use tokio::io::AsyncWriteExt;
use tokio::time::timeout;
use tokio_postgres::{Client, NoTls};

pub type Resultat<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

pub enum Journal {
    Dossier(PathBuf),
    Postgres { adresse: String, client: tokio::sync::Mutex<Client> },
    #[cfg(test)]
    Memoire(std::sync::Mutex<std::collections::HashMap<String, Vec<u8>>>),
}

async fn joindre(adresse: &str) -> Resultat<Client> {
    let (client, lien) = timeout(Duration::from_secs(8), tokio_postgres::connect(adresse, NoTls)).await??;
    tokio::spawn(async move {
        if let Err(e) = lien.await {
            eprintln!("base de données : {e}");
        }
    });
    Ok(client)
}

impl Journal {
    pub async fn postgres(adresse: &str) -> Resultat<Self> {
        let client = joindre(adresse).await?;
        client
            .batch_execute(
                "CREATE TABLE IF NOT EXISTS journal (id BIGSERIAL PRIMARY KEY, ligne TEXT NOT NULL);
                 CREATE TABLE IF NOT EXISTS media (nom TEXT PRIMARY KEY, contenu BYTEA NOT NULL);",
            )
            .await?;
        Ok(Journal::Postgres { adresse: adresse.to_string(), client: tokio::sync::Mutex::new(client) })
    }

    pub async fn dossier(chemin: &str) -> Resultat<Self> {
        tokio::fs::create_dir_all(PathBuf::from(chemin).join("media")).await?;
        Ok(Journal::Dossier(chemin.into()))
    }

    pub async fn lire(&self) -> Resultat<Vec<String>> {
        match self {
            Journal::Dossier(d) => match tokio::fs::read_to_string(d.join("journal.jsonl")).await {
                Ok(texte) => Ok(texte.lines().map(String::from).collect()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
                Err(e) => Err(e.into()),
            },
            Journal::Postgres { client, .. } => {
                let lignes = client.lock().await.query("SELECT ligne FROM journal ORDER BY id", &[]).await?;
                Ok(lignes.iter().map(|l| l.get(0)).collect())
            }
            #[cfg(test)]
            Journal::Memoire(_) => Ok(Vec::new()),
        }
    }

    /// Reprend la connexion si elle est coupée. Une coupure peut être silencieuse : sans cette
    /// question, une écriture attendrait plusieurs minutes, et l'application dirait « injoignable ».
    async fn reprendre(adresse: &str, client: &mut Client) -> Resultat<()> {
        let vivante = !client.is_closed()
            && matches!(timeout(Duration::from_secs(2), client.simple_query("SELECT 1")).await, Ok(Ok(_)));
        if !vivante {
            eprintln!("base de données : nouvelle connexion");
            *client = joindre(adresse).await?;
        }
        Ok(())
    }

    pub async fn ajouter(&self, ligne: String) -> Resultat<()> {
        match self {
            Journal::Dossier(d) => {
                let mut fichier =
                    tokio::fs::OpenOptions::new().create(true).append(true).open(d.join("journal.jsonl")).await?;
                fichier.write_all((ligne + "\n").as_bytes()).await?;
                fichier.sync_data().await?;
            }
            Journal::Postgres { adresse, client } => {
                let mut client = client.lock().await;
                Self::reprendre(adresse, &mut client).await?;
                client.execute("INSERT INTO journal (ligne) VALUES ($1)", &[&ligne]).await?;
            }
            #[cfg(test)]
            Journal::Memoire(_) => {}
        }
        Ok(())
    }

    /// `nom` est toujours fabriqué ou vérifié par le serveur : voir `nom_valide`.
    pub async fn deposer(&self, nom: &str, contenu: &[u8]) -> Resultat<()> {
        match self {
            Journal::Dossier(d) => tokio::fs::write(d.join("media").join(nom), contenu).await?,
            Journal::Postgres { adresse, client } => {
                let mut client = client.lock().await;
                Self::reprendre(adresse, &mut client).await?;
                client.execute("INSERT INTO media (nom, contenu) VALUES ($1, $2)", &[&nom, &contenu]).await?;
            }
            #[cfg(test)]
            Journal::Memoire(m) => drop(m.lock().unwrap().insert(nom.into(), contenu.into())),
        }
        Ok(())
    }

    pub async fn reprendre_media(&self, nom: &str) -> Resultat<Option<Vec<u8>>> {
        match self {
            Journal::Dossier(d) => match tokio::fs::read(d.join("media").join(nom)).await {
                Ok(contenu) => Ok(Some(contenu)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e.into()),
            },
            Journal::Postgres { adresse, client } => {
                let mut client = client.lock().await;
                Self::reprendre(adresse, &mut client).await?;
                Ok(client.query_opt("SELECT contenu FROM media WHERE nom = $1", &[&nom]).await?.map(|l| l.get(0)))
            }
            #[cfg(test)]
            Journal::Memoire(m) => Ok(m.lock().unwrap().get(nom).cloned()),
        }
    }
}
