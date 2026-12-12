use production_kv_store::KvStore;

fn main() {
    let store = KvStore::new();
    store.set("status".to_string(), "ready".to_string());
    println!("KV Store starter initialized. status={:?}", store.get("status"));
    println!("Follow projects/03-production-kv-store/README.md to complete Milestones 1-4.");
}
