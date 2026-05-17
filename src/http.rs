use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
};
use crate::store::SpanStore;

async fn list_traces(State(store): State<SpanStore>) -> Json<serde_json::Value> {
    let traces = store.all_traces();
    let result: Vec<serde_json::Value> = traces
        .iter()
        .map(|(id, spans)| {
            serde_json::json!({
                "trace_id": id,
                "span_count": spans.len(),
                "total_duration_ms": spans.iter().map(|s| s.duration_ms).sum::<u64>(),
                "services": spans.iter().map(|s| s.service.clone()).collect::<Vec<_>>(),
            })
        })
        .collect();

    Json(serde_json::json!({ "traces": result }))
}

async fn get_trace(
    Path(trace_id): Path<String>,
    State(store): State<SpanStore>,
) -> Json<serde_json::Value> {
    match store.get_trace(&trace_id) {
        Some(spans) => Json(serde_json::json!({ "trace_id": trace_id, "spans": spans })),
        None => Json(serde_json::json!({ "error": "trace not found" })),
    }
}

async fn get_stats(State(store): State<SpanStore>) -> Json<serde_json::Value> {
    let traces = store.all_traces();
    let total_spans: usize = traces.iter().map(|(_, spans)| spans.len()).sum();

    Json(serde_json::json!({
        "total_traces": traces.len(),
        "total_spans": total_spans,
    }))
}

pub async fn serve(store: SpanStore, port: u16) {
    let app = Router::new()
        .route("/traces", get(list_traces))
        .route("/traces/:id", get(get_trace))
        .route("/stats", get(get_stats))
        .with_state(store);

    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("HTTP listening on {}", addr);

    axum::serve(listener, app).await.unwrap();
}