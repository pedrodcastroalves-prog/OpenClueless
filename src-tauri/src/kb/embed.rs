//! Optional local embeddings via Ollama (`/api/embed`).
//!
//! Keeps the KB offline-first: BM25 works with zero setup; embeddings add
//! semantic recall when a local Ollama is running. No cloud keys required.

use std::time::Duration;

/// Embed a batch of texts with a local Ollama model (e.g. `nomic-embed-text`).
pub async fn ollama_embed(
    base_url: &str,
    model: &str,
    inputs: &[String],
) -> Result<Vec<Vec<f32>>, String> {
    if inputs.is_empty() {
        return Ok(Vec::new());
    }
    let url = format!("{}/api/embed", base_url.trim_end_matches('/'));
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;
    let body = serde_json::json!({ "model": model, "input": inputs });
    let resp =
        client.post(&url).json(&body).send().await.map_err(|e| {
            format!("O Ollama não responde em {url}. Confirma que está aberto: {e}")
        })?;
    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        let snippet: String = text.chars().take(200).collect();
        return Err(format!(
            "O Ollama não processou os documentos ({status}): {snippet}"
        ));
    }
    let json: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Resposta inválida do Ollama: {e}"))?;
    let arr = json
        .get("embeddings")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "A resposta do Ollama não traz resultados. Confirma que o modelo serve para pesquisa por significado".to_string())?;
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let vec = item.as_array().ok_or("embedding is not an array")?;
        out.push(
            vec.iter()
                .map(|x| x.as_f64().unwrap_or(0.0) as f32)
                .collect(),
        );
    }
    Ok(out)
}

/// Embed a single query string.
pub async fn embed_query(base_url: &str, model: &str, query: &str) -> Result<Vec<f32>, String> {
    let mut v = ollama_embed(base_url, model, &[query.to_string()]).await?;
    v.pop()
        .ok_or_else(|| "empty embedding returned".to_string())
}
