mod span;
mod store;
mod udp;
mod http;
mod tui;

#[tokio::main]
async fn main() {
    let store = store::SpanStore::new();

    let udp_store = store.clone();
    let http_store = store.clone();

    tokio::spawn(async move {
        udp::listen(udp_store, 4317).await;
    });

    tokio::spawn(async move {
        http::serve(http_store, 8080).await;
    });

    tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;

    tui::run(store).unwrap();
}
